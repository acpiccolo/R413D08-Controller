use crate::protocol::{PortState, PortStates};
use device_daemon_core::TelemetryEnvelope;

pub const DEVICE_TYPE: &str = "r413d08";

/// Complete MQTT telemetry envelope containing an R413D08 snapshot.
pub type R413d08TelemetryEnvelope = TelemetryEnvelope<R413d08Snapshot>;

/// Device-specific payload published in `TelemetryEnvelope::values`.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct R413d08Snapshot {
    pub ports: Vec<String>,
}

impl From<&PortStates> for R413d08Snapshot {
    fn from(states: &PortStates) -> Self {
        Self {
            ports: states
                .iter()
                .map(state_payload)
                .map(str::to_owned)
                .collect(),
        }
    }
}

fn state_payload(state: &PortState) -> &'static str {
    match state {
        PortState::Open => "open",
        PortState::Close => "close",
    }
}

#[cfg(all(test, feature = "serde"))]
mod tests {
    use super::*;

    #[test]
    fn deserializes_r413d08_payload_in_shared_envelope() {
        let payload = r#"{
            "device":"r413d08",
            "timestamp_unix_ms":1730000000000,
            "values":{
                "ports":["open","close","open","close","open","close","open","close"]
            }
        }"#;

        let envelope: R413d08TelemetryEnvelope = serde_json::from_str(payload).unwrap();
        assert_eq!(envelope.device, DEVICE_TYPE);
        assert_eq!(envelope.timestamp_unix_ms, 1_730_000_000_000);
        assert_eq!(
            envelope.values.ports,
            ["open", "close", "open", "close", "open", "close", "open", "close"]
        );
    }
}
