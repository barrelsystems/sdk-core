//! Re-exports the vendored upstream `common`/`resource` messages under their
//! established names. No helper constructors: encoding logic belongs where
//! it's actually consumed, not pre-built here ahead of any real caller.

pub use super::generated::opentelemetry::proto::common::v1::any_value::Value as AnyValueKind;
pub use super::generated::opentelemetry::proto::common::v1::{
    AnyValue, InstrumentationScope, KeyValue,
};
pub use super::generated::opentelemetry::proto::resource::v1::Resource;
