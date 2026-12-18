//! Generated messages mirror the protobuf package nesting because cross-package
//! references use relative paths. JSON implementations are optional inspection code.

macro_rules! messages {
    ($package:literal) => {
        include!(concat!(env!("OUT_DIR"), "/", $package, ".rs"));
        #[cfg(feature = "json")]
        include!(concat!(env!("OUT_DIR"), "/", $package, ".serde.rs"));
    };
}

pub mod barrel {
    pub mod telemetry {
        pub mod v1 {
            messages!("barrel.telemetry.v1");
        }
    }
}

pub mod opentelemetry {
    pub mod proto {
        pub mod common {
            pub mod v1 {
                messages!("opentelemetry.proto.common.v1");
            }
        }
        pub mod resource {
            pub mod v1 {
                messages!("opentelemetry.proto.resource.v1");
            }
        }
        pub mod metrics {
            pub mod v1 {
                messages!("opentelemetry.proto.metrics.v1");
            }
        }
        pub mod logs {
            pub mod v1 {
                messages!("opentelemetry.proto.logs.v1");
            }
        }
        pub mod trace {
            pub mod v1 {
                messages!("opentelemetry.proto.trace.v1");
            }
        }
    }
}
