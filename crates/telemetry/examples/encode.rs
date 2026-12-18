//! Constructs a minimal `TelemetryBatch` and encodes it to its OTLP-envelope
//! wire bytes, proving the protocol layer actually round-trips end to end.
use barrel_telemetry_core::protocol::otlp::{TelemetryBatch, WireContext};
use prost::Message;

fn main() {
    let batch = TelemetryBatch {
        protocol_version: u32::from(barrel_telemetry_core::PROTOCOL_VERSION),
        batch_id: "example-batch".to_owned(),
        context: Some(WireContext {
            installation_id: "local".to_owned(),
            session_id: "example-session".to_owned(),
            channel: "stable".to_owned(),
            observed_version: "0.1.0".to_owned(),
            framework: "electron".to_owned(),
            sdk_version: env!("CARGO_PKG_VERSION").to_owned(),
            platform: "darwin".to_owned(),
            arch: "arm64".to_owned(),
        }),
        ..Default::default()
    };

    let mut bytes = Vec::new();
    batch
        .encode(&mut bytes)
        .expect("encoding a valid message never fails");
    println!("encoded {} bytes", bytes.len());

    let decoded = TelemetryBatch::decode(bytes.as_slice()).expect("just-encoded bytes decode");
    assert_eq!(decoded, batch);
    println!("round-trip verified");
}
