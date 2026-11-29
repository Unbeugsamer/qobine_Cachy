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
use disconnect_server_module::{
    DEVICE_HEADER, DisconnectServerEvent, GROUP_HEADER, PROTOCOL_PATH, canonical_device,
    valid_group, valid_secret,
};
use eventsource_stream::Eventsource;
use futures::StreamExt;
use player_module::{AppResult, error::PlayerError};
use reqwest::{
    Client, Method, RequestBuilder, Response, Url,
    header::{self, HeaderValue},
};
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
    endpoint: Url,
    group: HeaderValue,
    authorization: HeaderValue,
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
    ) -> AppResult<Self> {
        let endpoint = endpoint(base_url)?;
        let (group, authorization) = credentials(password)?;
        let device_name = canonical_device(device_name).trim().to_owned();
        if device_name.is_empty() {
            return Err(client_error(
                "Disconnect requires a device name with ASCII characters.",
            ));
        }
        let client = transport_builder()
            .build()
            .map_err(|_| client_error("Could not configure Disconnect HTTPS."))?;
        Ok(Self {
            client,
            endpoint,
            group,
            authorization,
            controls,
            device_name,
            tracklist_sender,
            position_sender,
            volume_sender,
            auto_play_sender,
            status_sender,
            active_sender,
            devices_sender,
            device_state: Arc::new(Mutex::new(DeviceState::default())),
        })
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
        let mut url = self.endpoint.clone();
        let destination = format!("{}{path}", url.path());
        url.set_path(&destination);
        self.client
            .request(method, url)
            .header(GROUP_HEADER, self.group.clone())
            .header(header::AUTHORIZATION, self.authorization.clone())
    }

    fn device_request(&self, method: Method, path: &str) -> RequestBuilder {
        self.request(method, path)
            .header(DEVICE_HEADER, &self.device_name)
    }

    pub async fn get_state(&self) -> AppResult<disconnect_server_module::DisconnectState> {
        send(self.request(Method::GET, "/state"))
            .await?
            .json()
            .await
            .map_err(|_| client_error("Invalid Disconnect state response."))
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
            .map(|chunk| chunk.map_err(|_| client_error("Disconnect stream transport failed.")))
            .eventsource();

        let initial_state = self.get_state().await?;
        let is_active = initial_state.active_device == self.device_name;

        self.update_active_device(initial_state.active_device);
        self.update_available_devices(initial_state.available_devices);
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
                            tracing::error!("{err}");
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
                                    Err(_) => {
                                        tracing::error!("Invalid Disconnect event.");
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

                        Some(Err(_)) => return Err(client_error("Disconnect event stream interrupted.")),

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

fn transport_builder() -> reqwest::ClientBuilder {
    Client::builder()
        .https_only(true)
        .redirect(reqwest::redirect::Policy::none())
        .referer(false)
        .min_tls_version(reqwest::tls::Version::TLS_1_2)
        .connect_timeout(Duration::from_secs(5))
        .read_timeout(Duration::from_secs(45))
}

#[must_use]
pub fn valid_server_url(value: &str) -> bool {
    endpoint(value).is_ok()
}

#[must_use]
pub fn valid_access_key(value: &str) -> bool {
    split_key(value).is_some()
}

fn client_error(message: &str) -> PlayerError {
    PlayerError::Client {
        message: message.into(),
    }
}

fn endpoint(value: &str) -> AppResult<Url> {
    let invalid = || {
        client_error(
            "Use an HTTPS Disconnect server URL without embedded credentials, query or fragment.",
        )
    };
    let mut url = Url::parse(value).map_err(|_| invalid())?;
    if url.scheme() != "https"
        || !url.has_host()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err(invalid());
    }
    let base = url.path().trim_end_matches('/');
    let path = format!("{base}{PROTOCOL_PATH}");
    url.set_path(&path);
    Ok(url)
}

fn credentials(value: &str) -> AppResult<(HeaderValue, HeaderValue)> {
    let invalid = || client_error("Disconnect requires a v2 access key issued by your server.");
    let (group, secret) = split_key(value).ok_or_else(invalid)?;
    let group = HeaderValue::from_str(group).map_err(|_| invalid())?;
    let mut authorization =
        HeaderValue::from_str(&format!("Bearer {secret}")).map_err(|_| invalid())?;
    authorization.set_sensitive(true);
    Ok((group, authorization))
}

fn split_key(value: &str) -> Option<(&str, &str)> {
    let (group, secret) = value.trim().split_once('.')?;
    (valid_group(group) && valid_secret(secret)).then_some((group, secret))
}

async fn send(request: RequestBuilder) -> AppResult<Response> {
    let response = request.send().await.map_err(|_| {
        client_error("Disconnect HTTPS connection failed. Check the server and its certificate.")
    })?;
    if !response.status().is_success() {
        return Err(client_error(&format!(
            "Disconnect returned HTTP {}.",
            response.status().as_u16()
        )));
    }
    Ok(response)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use tokio::io::AsyncWriteExt;

    #[test]
    fn only_https_and_structured_access_keys_are_accepted() {
        for value in [
            "http://localhost:3000",
            "https://user@example.test",
            "https://example.test/?x=1",
            "https://example.test/#fragment",
        ] {
            assert!(endpoint(value).is_err());
        }
        assert_eq!(
            endpoint("https://example.test/prefix/").unwrap().path(),
            "/prefix/v2"
        );
        assert!(credentials("legacy-password").is_err());
        let secret = "34".repeat(32);
        let (group, header) = credentials(&format!("fixture.{secret}")).unwrap();
        assert_eq!(group, "fixture");
        assert!(header.is_sensitive());
        assert!(!format!("{header:?}").contains(&secret));
    }

    #[tokio::test]
    #[ignore = "requires a local synthetic Disconnect server and OS-trusted test CA"]
    async fn https_client_fixture() {
        let url = std::env::var("DISCONNECT_FIXTURE_URL").unwrap();
        let key = std::env::var("DISCONNECT_FIXTURE_KEY").unwrap();
        let make_client = |url: &str, key: &str| {
            DisconnectClient::new(
                url,
                key,
                "rust-test-device",
                Controls::new(),
                watch::channel(Tracklist::default()).0,
                watch::channel(Duration::ZERO).0,
                watch::channel(0.0).0,
                watch::channel(false).0,
                watch::channel(Status::default()).0,
                watch::channel(false).0,
                watch::channel(Vec::new()).0,
            )
            .unwrap()
        };

        let client = make_client(&url, &key);
        let response = send(client.device_request(Method::GET, "/stream"))
            .await
            .unwrap();
        assert_eq!(
            client.get_state().await.unwrap().active_device,
            "rust-test-device"
        );
        drop(response);

        let wrong_host = url.replace("localhost", "127.0.0.1");
        let error = make_client(&wrong_host, &key)
            .get_state()
            .await
            .unwrap_err();
        assert!(error.to_string().contains("certificate"));
        assert!(!format!("{error:?}").contains(&key));

        let invalid = format!("fixture.{}", "00".repeat(32));
        let error = make_client(&url, &invalid).get_state().await.unwrap_err();
        assert!(error.to_string().contains("401"));
        assert!(!format!("{error:?}").contains(&invalid));
    }

    #[tokio::test]
    async fn redirect_is_returned_as_error_without_url() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            use tokio::io::{AsyncBufReadExt, BufReader};
            let (stream, _) = listener.accept().await.unwrap();
            let mut stream = BufReader::new(stream);
            let mut line = String::new();
            loop {
                line.clear();
                if stream.read_line(&mut line).await.unwrap() == 0 || line == "\r\n" {
                    break;
                }
            }
            stream.get_mut().write_all(
                b"HTTP/1.1 302 Found\r\nLocation: https://example.test/synthetic-redirect\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            ).await.unwrap();
        });
        let client = Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .unwrap();
        let error = send(client.get(format!("http://{address}/state")))
            .await
            .unwrap_err();
        assert!(error.to_string().contains("302"));
        assert!(!format!("{error:?}").contains("synthetic-redirect"));
        server.await.unwrap();
    }
}
