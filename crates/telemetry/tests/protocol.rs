//! Wire-shape round-trip tests for the protocol layer: every type here must
//! survive a real encode/decode cycle, not just compile.
use barrel_telemetry_core::protocol::otlp::{TelemetryBatch, WireContext};
use barrel_telemetry_core::{Arch, Framework, InstallationIdentity, ObservationContext, Platform};
use prost::Message;

#[test]
fn installation_identity_round_trips_through_display_and_from_str() {
    for identity in [
        InstallationIdentity::Local,
        InstallationIdentity::Cloud(uuid::Uuid::new_v4()),
    ] {
        let wire = identity.to_string();
        let parsed: InstallationIdentity = wire.parse().expect("a value we just formatted parses");
        assert_eq!(parsed, identity);
    }
}

#[test]
fn installation_identity_rejects_garbage() {
    assert!("not-a-uuid".parse::<InstallationIdentity>().is_err());
}

#[test]
fn observation_context_round_trips_through_json() {
    let context = ObservationContext {
        installation_id: InstallationIdentity::Cloud(uuid::Uuid::new_v4()),
        session_id: "session-1".to_owned(),
        channel: "stable".to_owned(),
        observed_version: "1.2.3".to_owned(),
        framework: Framework::Tauri,
        sdk_version: "0.1.0".to_owned(),
        platform: Platform::Linux,
        arch: Arch::X64,
    };

    let json = serde_json::to_string(&context).expect("serializes");
    let decoded: ObservationContext = serde_json::from_str(&json).expect("deserializes");

    assert_eq!(decoded.installation_id, context.installation_id);
    assert_eq!(decoded.session_id, context.session_id);
    assert_eq!(decoded.framework, context.framework);
    assert_eq!(decoded.platform, context.platform);
    assert_eq!(decoded.arch, context.arch);
}

#[test]
fn telemetry_batch_round_trips_through_protobuf_bytes() {
    let batch = TelemetryBatch {
        protocol_version: u32::from(barrel_telemetry_core::PROTOCOL_VERSION),
        batch_id: "batch-1".to_owned(),
        context: Some(WireContext {
            installation_id: "local".to_owned(),
            session_id: "session-1".to_owned(),
            channel: "stable".to_owned(),
            observed_version: "1.2.3".to_owned(),
            framework: "swift".to_owned(),
            sdk_version: "0.1.0".to_owned(),
            platform: "darwin".to_owned(),
            arch: "arm64".to_owned(),
        }),
        ..Default::default()
    };

    let mut bytes = Vec::new();
    batch
        .encode(&mut bytes)
        .expect("encoding a valid message never fails");

    let decoded = TelemetryBatch::decode(bytes.as_slice()).expect("just-encoded bytes decode");
    assert_eq!(decoded, batch);
}
