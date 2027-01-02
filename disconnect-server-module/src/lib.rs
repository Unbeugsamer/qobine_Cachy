use std::time::Duration;

use controls_module::{Status, controls::ControlCommand, tracklist::Tracklist};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum DisconnectServerEvent {
    Tracklist(Tracklist),
    Status(Status),
    Position(Duration),
    Volume(f32),
    AutoPlay(bool),
    ActiveDevice(String),
    Control(ControlCommand),
    AvailableDevices(Vec<String>),
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DisconnectState {
    pub active_device: String,
    pub available_devices: Vec<String>,
    pub playback_status: Status,
    pub tracklist: Tracklist,
    pub position: Duration,
    pub volume: f32,
    pub auto_play: bool,
}

pub const GROUP_HEADER: &str = "x-disconnect-group";
pub const DEVICE_HEADER: &str = "x-disconnect-device";
pub const PROTOCOL_PATH: &str = "/v2";

#[must_use]
pub fn valid_group(group: &str) -> bool {
    (1..=48).contains(&group.len())
        && group
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

#[must_use]
pub fn valid_secret(secret: &str) -> bool {
    secret.len() == 64
        && secret
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

#[must_use]
pub fn canonical_device(value: &str) -> String {
    value
        .chars()
        .filter(|ch| ch.is_ascii() && !ch.is_ascii_control())
        .take(20)
        .collect()
}
