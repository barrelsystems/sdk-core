//! Real OTLP protobuf types, generated from the upstream `opentelemetry-proto` schema
//! vendored unchanged under `proto/opentelemetry/`, nested inside one
//! Barrel-proprietary envelope (`proto/telemetry.proto`). Only the nested resource
//! metrics/logs/spans are standard-tooling-compatible OTLP; the envelope is not.
//! Edit `.proto` files, never generated code; conversions into these types live in
//! `service::envelope`.
pub mod common;
pub mod generated;
pub mod logs;
pub mod metrics;
pub mod trace;

pub use common::{AnyValue, AnyValueKind, InstrumentationScope, KeyValue, Resource};
pub use logs::{LogRecord, ResourceLogs, ScopeLogs};
pub use metrics::{
    AggregationTemporality, Gauge, Metric, MetricData, NumberDataPoint, NumberValue,
    ResourceMetrics, ScopeMetrics, Sum,
};
pub use trace::{ResourceSpans, ScopeSpans, Span, SpanKind, Status, StatusCode};

pub use generated::barrel::telemetry::v1::{TelemetryBatch, WireContext};
