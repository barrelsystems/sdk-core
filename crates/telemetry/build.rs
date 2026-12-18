//! Compiles `proto/` (the vendored upstream OTLP schema plus Barrel's own envelope)
//! into Rust via prost-build. Uses `protox`, a pure-Rust protoc replacement, so no
//! system `protoc` install lands on every developer/CI machine.

fn main() {
    let protos = [
        "proto/opentelemetry/proto/common/v1/common.proto",
        "proto/opentelemetry/proto/resource/v1/resource.proto",
        "proto/opentelemetry/proto/metrics/v1/metrics.proto",
        "proto/opentelemetry/proto/logs/v1/logs.proto",
        "proto/opentelemetry/proto/trace/v1/trace.proto",
        "proto/telemetry.proto",
    ];
    for proto in protos {
        println!("cargo:rerun-if-changed={proto}");
    }

    let file_descriptors = protox::compile(protos, ["proto"]).expect("compile proto/");

    // Upstream proto comments contain example snippets rustdoc would run as doctests.
    prost_build::Config::new()
        .disable_comments(["."])
        .compile_fds(file_descriptors)
        .expect("generate Rust from the compiled proto descriptors");
}
