//! Tracing/logging setup with dev/prod modes.

use crate::config::Environment;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

/// Initialize tracing with environment-appropriate defaults
pub fn init_tracing(env: Environment) {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| {
            if env.is_dev() {
                EnvFilter::new("debug,tower_http=debug,sqlx=warn")
            } else {
                EnvFilter::new("info,tower_http=info,sqlx=warn")
            }
        });

    if env.is_dev() {
        // Development: pretty, colored output
        tracing_subscriber::registry()
            .with(filter)
            .with(
                tracing_subscriber::fmt::layer()
                    .pretty()
                    .with_target(true)
                    .with_thread_names(true),
            )
            .init();
    } else {
        // Production: JSON output
        tracing_subscriber::registry()
            .with(filter)
            .with(
                tracing_subscriber::fmt::layer()
                    .json()
                    .with_target(true)
                    .flatten_event(true),
            )
            .init();
    }
}
