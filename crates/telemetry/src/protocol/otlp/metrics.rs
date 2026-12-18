//! Re-exports the vendored upstream `metrics` messages under their established names.

pub use super::generated::opentelemetry::proto::metrics::v1::metric::Data as MetricData;
pub use super::generated::opentelemetry::proto::metrics::v1::number_data_point::Value as NumberValue;
pub use super::generated::opentelemetry::proto::metrics::v1::{
    AggregationTemporality, Gauge, Metric, NumberDataPoint, ResourceMetrics, ScopeMetrics, Sum,
};
