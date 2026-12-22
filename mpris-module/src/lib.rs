use std::time::Duration;

use controls_module::{
    ExitReceiver, ExitSender, PositionReceiver, Status, StatusReceiver, TracklistReceiver,
    VolumeReceiver, controls::Controls, models::Track, tracklist::RepeatMode,
};
use mpris_server::{
    LoopStatus, Metadata, PlaybackRate, PlaybackStatus, PlayerInterface, Property, RootInterface,
    Server, Time, TrackId, Volume,
    zbus::{self, fdo},
};
use num_traits::ToPrimitive;
use player_module::{AppResult, error::PlayerError, player::Player};
use tokio::sync::mpsc;

pub fn spawn_mpris(player: &Player, exit_sender: &ExitSender, mpris_name: String) {
    drop(spawn_mpris_with_identity(
        player,
        exit_sender,
        mpris_name.clone(),
        mpris_name,
        None,
    ));
}

pub fn spawn_mpris_with_identity(
    player: &Player,
    exit_sender: &ExitSender,
    mpris_suffix: String,
    identity: String,
    activation: Option<mpsc::Sender<()>>,
) -> tokio::task::JoinHandle<()> {
    let position_receiver = player.position();
    let tracklist_receiver = player.tracklist();
    let volume_receiver = player.volume();
    let status_receiver = player.status();
    let controls = player.controls();
    let active = player.active();
    let exit_receiver = exit_sender.subscribe();
    let exit_sender = exit_sender.clone();
    let quit_on_error = activation.is_none();

    tokio::spawn(async move {
        if let Err(err) = init(
            position_receiver,
            tracklist_receiver,
            volume_receiver,
            status_receiver,
            controls,
            active,
            exit_sender.clone(),
            exit_receiver,
            mpris_suffix,
            identity,
            activation,
        )
        .await
        {
            if quit_on_error {
                _ = exit_sender.send(true);
                eprintln!("{err}");
            } else {
                eprintln!("Desktop media controls are unavailable");
            }
        }
    })
}

struct MprisPlayer {
    controls: Controls,
    active: tokio::sync::watch::Receiver<bool>,
    position_receiver: PositionReceiver,
    tracklist_receiver: TracklistReceiver,
    volume_receiver: VolumeReceiver,
    status_receiver: StatusReceiver,
    exit_sender: ExitSender,
    mpris_suffix: String,
    identity: String,
    activation: Option<mpsc::Sender<()>>,
}

impl MprisPlayer {
    fn check_mode_control(&self) -> zbus::Result<()> {
        if *self.active.borrow() && self.tracklist_receiver.borrow().modes_available() {
            Ok(())
        } else {
            Err(zbus::Error::Unsupported)
        }
    }
}

fn loop_status(mode: RepeatMode) -> LoopStatus {
    match mode {
        RepeatMode::Off => LoopStatus::None,
        RepeatMode::All => LoopStatus::Playlist,
        RepeatMode::One => LoopStatus::Track,
    }
}

impl RootInterface for MprisPlayer {
    #[allow(clippy::unused_async_trait_impl)]
    async fn identity(&self) -> fdo::Result<String> {
        Ok(self.identity.clone())
    }
    #[allow(clippy::unused_async_trait_impl)]
    async fn raise(&self) -> fdo::Result<()> {
        let Some(activation) = &self.activation else {
            return Err(fdo::Error::NotSupported("No application window".into()));
        };
        match activation.try_send(()) {
            Ok(()) | Err(mpsc::error::TrySendError::Full(())) => Ok(()),
            Err(mpsc::error::TrySendError::Closed(())) => Err(fdo::Error::Failed(
                "Application window is unavailable".into(),
            )),
        }
    }
    #[allow(clippy::unused_async_trait_impl)]
    async fn quit(&self) -> fdo::Result<()> {
        match self.exit_sender.send(true) {
            Ok(_) => Ok(()),
            Err(_) => Err(fdo::Error::Failed("Unable to send exit signal".into())),
        }
    }
    #[allow(clippy::unused_async_trait_impl)]
    async fn can_quit(&self) -> fdo::Result<bool> {
        Ok(true)
    }
    #[allow(clippy::unused_async_trait_impl)]
    async fn fullscreen(&self) -> fdo::Result<bool> {
        Err(fdo::Error::NotSupported("Not supported".into()))
    }
    #[allow(clippy::unused_async_trait_impl)]
    async fn set_fullscreen(&self, _fullscreen: bool) -> zbus::Result<()> {
        Err(zbus::Error::Unsupported)
    }
    #[allow(clippy::unused_async_trait_impl)]
    async fn can_set_fullscreen(&self) -> fdo::Result<bool> {
        Ok(false)
    }
    #[allow(clippy::unused_async_trait_impl)]
    async fn can_raise(&self) -> fdo::Result<bool> {
        Ok(self
            .activation
            .as_ref()
            .is_some_and(|activation| !activation.is_closed()))
    }
    #[allow(clippy::unused_async_trait_impl)]
    async fn has_track_list(&self) -> fdo::Result<bool> {
        Ok(false)
    }
    #[allow(clippy::unused_async_trait_impl)]
    async fn desktop_entry(&self) -> fdo::Result<String> {
        Ok(self.mpris_suffix.clone())
    }
    #[allow(clippy::unused_async_trait_impl)]
    async fn supported_uri_schemes(&self) -> fdo::Result<Vec<String>> {
        Ok(vec![])
    }
    #[allow(clippy::unused_async_trait_impl)]
    async fn supported_mime_types(&self) -> fdo::Result<Vec<String>> {
        Ok(vec![])
    }
}

impl PlayerInterface for MprisPlayer {
    #[allow(clippy::unused_async_trait_impl)]
    async fn next(&self) -> fdo::Result<()> {
        self.controls.next();
        Ok(())
    }

    #[allow(clippy::unused_async_trait_impl)]
    async fn previous(&self) -> fdo::Result<()> {
        self.controls.previous();
        Ok(())
    }

    #[allow(clippy::unused_async_trait_impl)]
    async fn pause(&self) -> fdo::Result<()> {
        self.controls.pause();
        Ok(())
    }

    #[allow(clippy::unused_async_trait_impl)]
    async fn play_pause(&self) -> fdo::Result<()> {
        self.controls.play_pause();
        Ok(())
    }

    #[allow(clippy::unused_async_trait_impl)]
    async fn stop(&self) -> fdo::Result<()> {
        self.controls.pause();
        Ok(())
    }

    #[allow(clippy::unused_async_trait_impl)]
    async fn play(&self) -> fdo::Result<()> {
        self.controls.play();
        Ok(())
    }

    #[allow(clippy::unused_async_trait_impl)]
    async fn seek(&self, offset: Time) -> fdo::Result<()> {
        let current_position = *self.position_receiver.borrow();
        let offset_millis = offset.as_millis();

        let new_position = if offset_millis < 0 {
            current_position
                .checked_sub(Duration::from_millis(
                    offset_millis
                        .abs()
                        .try_into()
                        .map_err(|e| fdo::Error::InvalidArgs(format!("{e}")))?,
                ))
                .ok_or_else(|| fdo::Error::InvalidArgs("Invalid seek arguments".to_string()))?
        } else {
            current_position.saturating_add(Duration::from_millis(
                offset_millis
                    .abs()
                    .try_into()
                    .map_err(|e| fdo::Error::InvalidArgs(format!("{e}")))?,
            ))
        };

        self.controls.seek(new_position);
        Ok(())
    }

    #[allow(clippy::unused_async_trait_impl)]
    async fn set_position(&self, target: TrackId, position: Time) -> fdo::Result<()> {
        let Ok(micros) = u64::try_from(position.as_micros()) else {
            return Ok(());
        };
        let position = Duration::from_micros(micros);
        let current = self.tracklist_receiver.borrow();
        if current.current_track().is_some_and(|track| {
            track_id(track.id).as_ref() == Some(&target)
                && position <= Duration::from_secs(u64::from(track.duration_seconds))
        }) {
            self.controls.seek(position);
        }
        Ok(())
    }

    #[allow(clippy::unused_async_trait_impl)]
    async fn open_uri(&self, _uri: String) -> fdo::Result<()> {
        Err(fdo::Error::NotSupported("Not supported".into()))
    }

    #[allow(clippy::unused_async_trait_impl)]
    async fn playback_status(&self) -> fdo::Result<PlaybackStatus> {
        Ok(playback_status(
            *self.status_receiver.borrow(),
            self.tracklist_receiver.borrow().current_track().is_some(),
        ))
    }

    #[allow(clippy::unused_async_trait_impl)]
    async fn loop_status(&self) -> fdo::Result<LoopStatus> {
        Ok(loop_status(self.tracklist_receiver.borrow().repeat()))
    }

    #[allow(clippy::unused_async_trait_impl)]
    async fn set_loop_status(&self, loop_status: LoopStatus) -> zbus::Result<()> {
        self.check_mode_control()?;
        self.controls.set_repeat(match loop_status {
            LoopStatus::None => RepeatMode::Off,
            LoopStatus::Playlist => RepeatMode::All,
            LoopStatus::Track => RepeatMode::One,
        });
        Ok(())
    }

    #[allow(clippy::unused_async_trait_impl)]
    async fn rate(&self) -> fdo::Result<PlaybackRate> {
        Ok(1.0)
    }

    #[allow(clippy::unused_async_trait_impl)]
    async fn set_rate(&self, _rate: PlaybackRate) -> zbus::Result<()> {
        Err(zbus::Error::Unsupported)
    }

    #[allow(clippy::unused_async_trait_impl)]
    async fn shuffle(&self) -> fdo::Result<bool> {
        Ok(self.tracklist_receiver.borrow().shuffle())
    }

    #[allow(clippy::unused_async_trait_impl)]
    async fn set_shuffle(&self, shuffle: bool) -> zbus::Result<()> {
        self.check_mode_control()?;
        self.controls.set_shuffle(shuffle);
        Ok(())
    }

    #[allow(clippy::unused_async_trait_impl)]
    async fn metadata(&self) -> fdo::Result<Metadata> {
        let tracklist = self.tracklist_receiver.borrow();
        let current_track = tracklist.current_track();

        if let Some(current_track) = current_track {
            return Ok(track_to_metadata(current_track));
        }

        Ok(Metadata::new())
    }

    #[allow(clippy::unused_async_trait_impl)]
    async fn volume(&self) -> fdo::Result<Volume> {
        let volume = self.volume_receiver.borrow();
        Ok(f64::from(*volume))
    }

    #[allow(clippy::unused_async_trait_impl)]
    async fn set_volume(&self, volume: Volume) -> zbus::Result<()> {
        if !volume.is_finite() {
            return Err(zbus::Error::ExcessData);
        }
        let volume = volume
            .clamp(0.0, 1.0)
            .to_f32()
            .ok_or(zbus::Error::ExcessData)?;
        self.controls.set_volume(volume);
        Ok(())
    }

    #[allow(clippy::unused_async_trait_impl)]
    async fn position(&self) -> fdo::Result<Time> {
        let position_millis = self.position_receiver.borrow().as_millis();
        let position_millis = position_millis.to_i64().ok_or(zbus::Error::ExcessData)?;
        let time = Time::from_millis(position_millis);
        Ok(time)
    }

    #[allow(clippy::unused_async_trait_impl)]
    async fn minimum_rate(&self) -> fdo::Result<PlaybackRate> {
        Ok(1.0)
    }

    #[allow(clippy::unused_async_trait_impl)]
    async fn maximum_rate(&self) -> fdo::Result<PlaybackRate> {
        Ok(1.0)
    }

    #[allow(clippy::unused_async_trait_impl)]
    async fn can_go_next(&self) -> fdo::Result<bool> {
        let tracklist = self.tracklist_receiver.borrow();
        Ok(tracklist.next_position(false).is_some())
    }

    #[allow(clippy::unused_async_trait_impl)]
    async fn can_go_previous(&self) -> fdo::Result<bool> {
        let tracklist = self.tracklist_receiver.borrow();
        Ok(tracklist.previous_position().is_some())
    }

    #[allow(clippy::unused_async_trait_impl)]
    async fn can_play(&self) -> fdo::Result<bool> {
        Ok(self.tracklist_receiver.borrow().current_track().is_some()
            && *self.status_receiver.borrow() != Status::Buffering)
    }

    #[allow(clippy::unused_async_trait_impl)]
    async fn can_pause(&self) -> fdo::Result<bool> {
        self.can_play().await
    }

    #[allow(clippy::unused_async_trait_impl)]
    async fn can_seek(&self) -> fdo::Result<bool> {
        Ok(self.tracklist_receiver.borrow().current_track().is_some())
    }

    #[allow(clippy::unused_async_trait_impl)]
    async fn can_control(&self) -> fdo::Result<bool> {
        Ok(true)
    }
}

async fn init(
    position_receiver: PositionReceiver,
    mut tracklist_receiver: TracklistReceiver,
    mut volume_receiver: VolumeReceiver,
    mut status_receiver: StatusReceiver,
    controls: Controls,
    active: tokio::sync::watch::Receiver<bool>,
    exit_sender: ExitSender,
    mut exit_receiver: ExitReceiver,
    mpris_suffix: String,
    identity: String,
    activation: Option<mpsc::Sender<()>>,
) -> AppResult<()> {
    let server = Server::new(
        &mpris_suffix.clone(),
        MprisPlayer {
            controls,
            active,
            position_receiver,
            tracklist_receiver: tracklist_receiver.clone(),
            volume_receiver: volume_receiver.clone(),
            status_receiver: status_receiver.clone(),
            exit_sender,
            mpris_suffix,
            identity,
            activation,
        },
    )
    .await
    .map_err(|error| PlayerError::MprisInitError {
        message: error.to_string(),
    })?;

    loop {
        tokio::select! {
            Ok(()) = tracklist_receiver.changed() => {
                let tracklist = tracklist_receiver.borrow_and_update().clone();
                let metadata = tracklist.current_track().map_or_else(Metadata::new, track_to_metadata);
                let has_track = tracklist.current_track().is_some();
                let status = *status_receiver.borrow();
                let can_play = has_track && status != Status::Buffering;
                server.properties_changed([
                    Property::Metadata(metadata),
                    Property::CanGoPrevious(tracklist.previous_position().is_some()),
                    Property::CanGoNext(tracklist.next_position(false).is_some()),
                    Property::Shuffle(tracklist.shuffle()),
                    Property::LoopStatus(loop_status(tracklist.repeat())),
                    Property::CanPlay(can_play),
                    Property::CanPause(can_play),
                    Property::CanSeek(has_track),
                    Property::PlaybackStatus(playback_status(status, has_track)),
                ]).await.map_err(|_| PlayerError::MprisPropertyError { property: "Tracklist".into() })?;
            },
            Ok(()) = volume_receiver.changed() => {
                let volume = *volume_receiver.borrow_and_update();
                let Ok(()) = server
                    .properties_changed([Property::Volume(volume.into())])
                    .await else {
                        return Err(PlayerError::MprisPropertyError { property: "Volume".into() });
                    };
            },
            Ok(()) = status_receiver.changed() => {
                let status = *status_receiver.borrow_and_update();
                let has_track = tracklist_receiver.borrow().current_track().is_some();
                let can_play = has_track && status != Status::Buffering;
                let Ok(()) = server
                    .properties_changed([
                        Property::CanPlay(can_play),
                        Property::CanPause(can_play),
                        Property::PlaybackStatus(playback_status(status, has_track)),
                    ])
                    .await else {
                        return Err(PlayerError::MprisPropertyError { property: "CanPlay, CanPause, PlaybackStatus".into() });
                    };
            },
            Ok(exit) = exit_receiver.recv() => {
                if exit {
                    if tracklist_receiver.borrow().current_track().is_none() {
                        server.properties_changed([
                            Property::Metadata(Metadata::new()),
                            Property::PlaybackStatus(PlaybackStatus::Stopped),
                            Property::CanGoPrevious(false),
                            Property::CanGoNext(false),
                            Property::Shuffle(false),
                            Property::LoopStatus(LoopStatus::None),
                            Property::CanPlay(false),
                            Property::CanPause(false),
                            Property::CanSeek(false),
                        ]).await.map_err(|_| PlayerError::MprisPropertyError { property: "Playback reset".into() })?;
                    }
                    break Ok(());
                }
            }
        }
    }
}

fn playback_status(status: Status, has_track: bool) -> PlaybackStatus {
    match (has_track, status) {
        (false, _) => PlaybackStatus::Stopped,
        (true, Status::Playing) => PlaybackStatus::Playing,
        (true, Status::Paused | Status::Buffering) => PlaybackStatus::Paused,
    }
}

fn track_to_metadata(track: &Track) -> Metadata {
    let mut metadata = Metadata::new();
    let duration = mpris_server::Time::from_secs(i64::from(track.duration_seconds));
    metadata.set_length(Some(duration));

    metadata.set_album(track.album_title.clone());
    metadata.set_art_url(track.image.clone());

    // artist
    let artist_name = track.artist_name.clone();

    metadata.set_artist(artist_name.as_ref().map(|a| vec![a]));
    metadata.set_album_artist(artist_name.as_ref().map(|a| vec![a]));

    // track
    metadata.set_title(Some(track.title.clone()));
    metadata.set_track_number(track.number.to_i32());
    metadata.set_trackid(track_id(track.id));

    metadata
}

fn track_id(id: u32) -> Option<TrackId> {
    let string = format!("/org/mpris/MediaPlayer2/Track/{id}");
    string.try_into().ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::sync::{broadcast, watch};

    #[tokio::test]
    async fn a_cleared_queue_has_stopped_status_and_no_metadata()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut queue = controls_module::tracklist::Tracklist::default();
        queue.push_track(Track {
            id: 42,
            title: "Synthetic playback".into(),
            duration_seconds: 30,
            status: controls_module::models::TrackStatus::Playing,
            ..Track::default()
        });
        let (tracklist, tracklist_receiver) = watch::channel(queue);
        let (position, position_receiver) = watch::channel(Duration::from_secs(7));
        let controls = Controls::new();
        let mut commands = controls.subscribe();
        let player = MprisPlayer {
            controls,
            active: watch::channel(true).1,
            position_receiver,
            tracklist_receiver,
            volume_receiver: watch::channel(0.5).1,
            status_receiver: watch::channel(Status::Playing).1,
            exit_sender: broadcast::channel(1).0,
            mpris_suffix: "test.player".into(),
            identity: "Test player".into(),
            activation: None,
        };
        assert_eq!(player.playback_status().await?, PlaybackStatus::Playing);
        assert_eq!(
            player.metadata().await?.title().as_deref(),
            Some("Synthetic playback")
        );
        let current = track_id(42).ok_or("missing fixture track id")?;
        let previous = track_id(41).ok_or("missing fixture track id")?;
        player.set_position(previous, Time::from_secs(10)).await?;
        player
            .set_position(current.clone(), Time::from_secs(-1))
            .await?;
        player
            .set_position(current.clone(), Time::from_secs(31))
            .await?;
        assert!(commands.try_recv().is_err());
        player
            .set_position(current, Time::from_micros(1_234_567))
            .await?;
        assert!(matches!(
            commands.try_recv()?,
            controls_module::controls::ControlCommand::Seek { time }
                if time == Duration::from_micros(1_234_567)
        ));
        assert!(player.set_volume(f64::NAN).await.is_err());
        assert!(commands.try_recv().is_err());

        tracklist.send_replace(controls_module::tracklist::Tracklist::default());
        position.send_replace(Duration::ZERO);

        assert_eq!(player.playback_status().await?, PlaybackStatus::Stopped);
        assert!(player.metadata().await?.title().is_none());
        assert_eq!(player.position().await?, Time::from_millis(0));
        assert!(!player.can_play().await? && !player.can_seek().await?);
        Ok(())
    }

    #[tokio::test]
    async fn mpris_uses_the_shared_modes_and_rejects_remote_writes()
    -> Result<(), Box<dyn std::error::Error>> {
        use controls_module::{controls::ControlCommand, tracklist::Tracklist};
        let (active, active_rx) = watch::channel(true);
        let (queue, tracklist_receiver) = watch::channel(Tracklist::default());
        let controls = Controls::new();
        let mut commands = controls.subscribe();
        let player = MprisPlayer {
            controls,
            active: active_rx,
            tracklist_receiver,
            position_receiver: watch::channel(Duration::ZERO).1,
            volume_receiver: watch::channel(0.5).1,
            status_receiver: watch::channel(Status::Paused).1,
            exit_sender: broadcast::channel(1).0,
            mpris_suffix: "test.player".into(),
            identity: "Test player".into(),
            activation: None,
        };
        player.set_shuffle(true).await?;
        player.set_loop_status(LoopStatus::Playlist).await?;
        assert!(matches!(
            commands.try_recv()?,
            ControlCommand::SetShuffle { enabled: true }
        ));
        assert!(matches!(
            commands.try_recv()?,
            ControlCommand::SetRepeat {
                mode: RepeatMode::All
            }
        ));
        queue.send_modify(|tracklist| {
            for id in [42, 43, 42] {
                tracklist.push_track(Track {
                    id,
                    ..Default::default()
                });
            }
            tracklist.skip_to_track(1);
            tracklist.reshuffle_entire_queue(<[_]>::reverse);
            tracklist.set_repeat(RepeatMode::All);
        });
        assert!(player.shuffle().await? && player.can_go_next().await?);
        assert_eq!(queue.borrow().currently_playing(), Some(43));
        assert_eq!(player.loop_status().await?, LoopStatus::Playlist);
        active.send_replace(false);
        assert!(player.set_shuffle(false).await.is_err());
        queue.send_replace(Tracklist::default());
        assert!(!player.shuffle().await?);
        assert_eq!(player.loop_status().await?, LoopStatus::None);
        Ok(())
    }

    #[tokio::test]
    async fn raise_is_optional_and_coalesces_requests() -> Result<(), Box<dyn std::error::Error>> {
        let (activation, mut requests) = mpsc::channel(1);
        let player = MprisPlayer {
            controls: Controls::new(),
            active: watch::channel(true).1,
            position_receiver: watch::channel(Duration::default()).1,
            tracklist_receiver: watch::channel(Default::default()).1,
            volume_receiver: watch::channel(0.5).1,
            status_receiver: watch::channel(Status::Paused).1,
            exit_sender: broadcast::channel(1).0,
            mpris_suffix: "test.player".into(),
            identity: "Test player".into(),
            activation: Some(activation),
        };

        assert!(player.can_raise().await?);
        player.raise().await?;
        player.raise().await?;
        assert_eq!(requests.try_recv(), Ok(()));
        assert!(matches!(
            requests.try_recv(),
            Err(mpsc::error::TryRecvError::Empty)
        ));
        drop(requests);
        assert!(!player.can_raise().await?);
        assert!(player.raise().await.is_err());

        let headless = MprisPlayer {
            activation: None,
            ..player
        };
        assert!(!headless.can_raise().await?);
        assert!(headless.raise().await.is_err());
        Ok(())
    }
}
