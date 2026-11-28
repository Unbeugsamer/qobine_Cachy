use std::{
    sync::{Arc, Mutex, PoisonError},
    time::Duration,
};

use cli_module::{SharedPlaybackDevice, SharedPlaybackDeviceId};
use controls_module::{
    Status,
    controls::{ControlCommand, Controls},
    tracklist::Tracklist,
};
use disconnect_server_module::DisconnectServerEvent;
use eventsource_stream::Eventsource;
use futures::StreamExt;
use player_module::AppResult;
use reqwest::{Client, Method, RequestBuilder, Response};
use tokio::sync::{mpsc, watch};

#[derive(Debug, Default)]
struct DeviceState {
    available: Vec<String>,
    active: Option<String>,
}

#[derive(Clone)]
pub struct DisconnectClient {
    client: Client,
    device_name: String,
    base_url: String,
    secret: String,
    controls: Controls,
    tracklist_sender: watch::Sender<Tracklist>,
    position_sender: watch::Sender<Duration>,
    volume_sender: watch::Sender<f32>,
    auto_play_sender: watch::Sender<bool>,
    status_sender: watch::Sender<Status>,
    active_sender: watch::Sender<bool>,
    devices_sender: watch::Sender<Vec<SharedPlaybackDevice>>,
    device_state: Arc<Mutex<DeviceState>>,
}

impl DisconnectClient {
    pub fn new(
        base_url: &str,
        password: &str,
        device_name: &str,
        controls: Controls,
        tracklist_sender: watch::Sender<Tracklist>,
        position_sender: watch::Sender<Duration>,
        volume_sender: watch::Sender<f32>,
        auto_play_sender: watch::Sender<bool>,
        status_sender: watch::Sender<Status>,
        active_sender: watch::Sender<bool>,
        devices_sender: watch::Sender<Vec<SharedPlaybackDevice>>,
    ) -> Self {
        Self {
            client: Client::new(),
            base_url: base_url.to_string(),
            secret: password.to_string(),
            controls,
            device_name: device_name.to_string(),
            tracklist_sender,
            position_sender,
            volume_sender,
            auto_play_sender,
            status_sender,
            active_sender,
            devices_sender,
            device_state: Arc::new(Mutex::new(DeviceState::default())),
        }
    }

    pub fn clear_devices(&self) {
        let mut state = self
            .device_state
            .lock()
            .unwrap_or_else(PoisonError::into_inner);

        *state = DeviceState::default();
        self.devices_sender.send_replace(Vec::new());
    }

    fn update_available_devices(&self, available: Vec<String>) {
        let devices = {
            let mut state = self
                .device_state
                .lock()
                .unwrap_or_else(PoisonError::into_inner);

            state.available = available;
            self.shared_devices(&state)
        };

        self.devices_sender.send_replace(devices);
    }

    fn update_active_device(&self, active: String) {
        let devices = {
            let mut state = self
                .device_state
                .lock()
                .unwrap_or_else(PoisonError::into_inner);

            state.active = Some(active);
            self.shared_devices(&state)
        };

        self.devices_sender.send_replace(devices);
    }

    fn shared_devices(&self, state: &DeviceState) -> Vec<SharedPlaybackDevice> {
        state
            .available
            .iter()
            .map(|name| SharedPlaybackDevice {
                id: SharedPlaybackDeviceId::Disconnect(name.clone()),
                name: name.clone(),
                active: state.active.as_deref() == Some(name.as_str()),
                is_self: name == &self.device_name,
            })
            .collect()
    }

    fn request(&self, method: Method, path: &str) -> RequestBuilder {
        self.client
            .request(
                method,
                format!("{}{path}", self.base_url.trim_end_matches('/')),
            )
            .query(&[("secret", self.secret.as_str())])
    }

    fn device_request(&self, method: Method, path: &str) -> RequestBuilder {
        self.request(method, path)
            .query(&[("device_id", self.device_name.as_str())])
    }

    pub async fn get_state(&self) -> AppResult<disconnect_server_module::DisconnectState> {
        Ok(send(self.request(Method::GET, "/state"))
            .await?
            .json()
            .await
            .map_err(reqwest::Error::without_url)?)
    }

    async fn set_active_device(&self, device_id: &str) -> AppResult<()> {
        send(
            self.request(Method::POST, "/active-device")
                .json(&serde_json::json!({ "device_id": device_id })),
        )
        .await?;
        Ok(())
    }

    pub async fn set_tracklist(&self, tracklist: &Tracklist) -> AppResult<()> {
        send(
            self.device_request(Method::POST, "/tracklist")
                .json(tracklist),
        )
        .await?;
        Ok(())
    }

    pub async fn set_playback_status(&self, status: &Status) -> AppResult<()> {
        send(self.device_request(Method::POST, "/status").json(status)).await?;
        Ok(())
    }

    pub async fn set_position(&self, position: &Duration) -> AppResult<()> {
        send(
            self.device_request(Method::POST, "/position")
                .json(position),
        )
        .await?;
        Ok(())
    }

    pub async fn set_volume(&self, volume: &f32) -> AppResult<()> {
        send(self.device_request(Method::POST, "/volume").json(volume)).await?;
        Ok(())
    }

    pub async fn set_auto_play(&self, enable: &bool) -> AppResult<()> {
        send(self.device_request(Method::POST, "/autoplay").json(enable)).await?;
        Ok(())
    }

    pub async fn control(&self, command: &ControlCommand) -> AppResult<()> {
        send(self.device_request(Method::POST, "/control").json(command)).await?;
        Ok(())
    }

    pub async fn connect_and_listen(
        &self,
        set_active_device_receiver: &mut mpsc::UnboundedReceiver<String>,
    ) -> AppResult<()> {
        let resp = send(self.device_request(Method::GET, "/stream")).await?;
        let mut stream = resp
            .bytes_stream()
            .map(|chunk| chunk.map_err(reqwest::Error::without_url))
            .eventsource();

        let initial_state = self.get_state().await?;
        let is_active = initial_state.active_device == self.device_name;

        self.update_active_device(initial_state.active_device);
        _ = self.tracklist_sender.send(initial_state.tracklist);
        _ = self.status_sender.send(initial_state.playback_status);
        _ = self.volume_sender.send(initial_state.volume);
        _ = self.position_sender.send(initial_state.position);
        _ = self.auto_play_sender.send(initial_state.auto_play);

        self.active_sender.send_if_modified(|current| {
            if *current == is_active {
                false
            } else {
                *current = is_active;
                true
            }
        });

        loop {
            tokio::select! {
                changed = set_active_device_receiver.recv() => {
                    if let Some(device) = changed {
                        tracing::debug!("Selecting a Disconnect device");

                        if let Err(err) = self.set_active_device(&device).await {
                            tracing::error!("Failed setting current device: {:?}", err);
                        }
                    } else {
                        tracing::warn!("Active device sender dropped");
                        break;
                    }
                }

                event = stream.next() => {
                    match event {
                        Some(Ok(ev)) => {
                            let parsed: DisconnectServerEvent =
                                match serde_json::from_str(&ev.data) {
                                    Ok(res) => res,
                                    Err(err) => {
                                        tracing::error!(
                                            "Error parsing Disconnect event: {err}"
                                        );
                                        continue;
                                    }
                                };

                            match parsed {
                                DisconnectServerEvent::Status(status) => {
                                    tracing::info!("Status update: {:?}", status);
                                    _ = self.status_sender.send(status);
                                }

                                DisconnectServerEvent::Tracklist(tracklist) => {
                                    _ = self.tracklist_sender.send(tracklist);
                                }

                                DisconnectServerEvent::Position(duration) => {
                                    tracing::info!("Position update: {:?}", duration);
                                    _ = self.position_sender.send(duration);
                                }

                                DisconnectServerEvent::ActiveDevice(device) => {
                                    let is_active = device == self.device_name;

                                    self.active_sender.send_if_modified(|current| {
                                        if *current == is_active {
                                            false
                                        } else {
                                            *current = is_active;
                                            true
                                        }
                                    });

                                    self.update_active_device(device);
                                }

                                DisconnectServerEvent::Volume(volume) => {
                                    tracing::info!("Volume update: {:?}", volume);
                                    _ = self.volume_sender.send(volume);
                                }

                                DisconnectServerEvent::AutoPlay(enable) => {
                                    tracing::info!("Auto play update: {:?}", enable);
                                    _ = self.auto_play_sender.send(enable);
                                }

                                DisconnectServerEvent::Control(control_command) => {
                                    self.controls.send(control_command);
                                }

                                DisconnectServerEvent::AvailableDevices(devices) => {
                                    self.update_available_devices(devices);
                                }
                            }
                        }

                        Some(Err(err)) => {
                            tracing::error!("Disconnect SSE error: {:?}", err);
                        }

                        None => {
                            tracing::warn!("Disconnect SSE stream ended");
                            break;
                        }
                    }
                }
            }
        }

        Ok(())
    }
}

async fn send(request: RequestBuilder) -> AppResult<Response> {
    Ok(request
        .send()
        .await
        .and_then(Response::error_for_status)
        .map_err(reqwest::Error::without_url)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::AsyncWriteExt;

    #[tokio::test]
    async fn http_rejection_does_not_expose_query_parameters() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            use tokio::io::{AsyncBufReadExt, BufReader};
            let (stream, _) = listener.accept().await.unwrap();
            let mut stream = BufReader::new(stream);
            let mut line = String::new();
            loop {
                line.clear();
                let size = stream.read_line(&mut line).await.unwrap();
                if size == 0 || line == "\r\n" {
                    break;
                }
            }
            stream
                .get_mut()
                .write_all(
                    b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                )
                .await
                .unwrap();
        });
        let client = Client::builder().no_proxy().build().unwrap();
        let request = client
            .get(format!("http://{address}/state"))
            .query(&[("secret", "local-test&placeholder")]);
        let error = send(request).await.unwrap_err();
        assert!(error.to_string().contains("403"));
        assert!(!format!("{error:?}").contains("local-test"));
        server.await.unwrap();
    }
}
