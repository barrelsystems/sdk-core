//! Re-exports the vendored upstream `trace` messages under their established names.

pub use super::generated::opentelemetry::proto::trace::v1::span::SpanKind;
pub use super::generated::opentelemetry::proto::trace::v1::status::StatusCode;
pub use super::generated::opentelemetry::proto::trace::v1::{
    ResourceSpans, ScopeSpans, Span, Status,
};
