mod app;
mod config;
mod error;
pub mod health;
mod router;
mod tracing_setup;

pub use app::Reforge;
pub use config::Config;
pub use error::{AppError, Result};
pub use health::HealthConfig;
pub use router::Router;

/// Re-exports for convenience
pub mod prelude {
    pub use crate::app::Reforge;
    pub use crate::config::Config;
    pub use crate::error::{AppError, Result};
    pub use crate::health::HealthConfig;
    pub use crate::router::Router;
    
    // Re-export commonly used axum types
    pub use axum::extract::{Json, Path, Query, State};
    pub use axum::response::IntoResponse;
    pub use axum::routing::{get, post, put, patch, delete};
    
    // Re-export serde
    pub use serde::{Deserialize, Serialize};
    
    // Re-export tracing macros
    pub use tracing::{debug, error, info, trace, warn};
}

/// Re-export axum for advanced usage
pub use axum;
pub use tokio;
pub use tower;
pub use tower_http;
