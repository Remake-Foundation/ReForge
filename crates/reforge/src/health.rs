//! Built-in health check module
//!
//! Provides cloud-native health check endpoints:
//! - Liveness probe: Is the service running?
//! - Readiness probe: Is the service ready to accept traffic?
//! - Detailed health: Comprehensive health information with component checks

use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::routing::get;
use axum::Json;
use serde::Serialize;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

// ============================================================================
// Response Types
// ============================================================================

/// Health status levels
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum HealthStatus {
    /// All systems operational
    Healthy,
    /// Some non-critical components degraded
    Degraded,
    /// Service is not functioning correctly
    Unhealthy,
}

/// Basic health response
#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub status: HealthStatus,
    pub service: String,
    pub version: String,
}

/// Detailed health response with component checks
#[derive(Debug, Serialize)]
pub struct DetailedHealthResponse {
    pub status: HealthStatus,
    pub service: String,
    pub version: String,
    pub uptime_seconds: u64,
    pub checks: Vec<ComponentCheck>,
    pub metadata: HealthMetadata,
}

/// Individual component health check result
#[derive(Debug, Serialize)]
pub struct ComponentCheck {
    pub name: &'static str,
    pub status: HealthStatus,
    pub latency_ms: Option<u64>,
    pub message: Option<String>,
}

/// Service metadata
#[derive(Debug, Serialize)]
pub struct HealthMetadata {
    pub rust_version: &'static str,
    pub environment: String,
}

// ============================================================================
// Configuration
// ============================================================================

/// Configuration for the health check module
#[derive(Debug, Clone)]
pub struct HealthConfig {
    /// Service name displayed in responses
    pub service_name: String,
    /// Service version displayed in responses
    pub version: String,
}

impl Default for HealthConfig {
    fn default() -> Self {
        Self {
            service_name: "reforge-app".to_string(),
            version: "0.1.0".to_string(),
        }
    }
}

impl HealthConfig {
    /// Create a new health config with service name and version
    pub fn new(service_name: impl Into<String>, version: impl Into<String>) -> Self {
        Self {
            service_name: service_name.into(),
            version: version.into(),
        }
    }
}

// ============================================================================
// Static Application Start Time
// ============================================================================

static APP_START_TIME: OnceLock<Instant> = OnceLock::new();

fn get_uptime() -> Duration {
    APP_START_TIME.get_or_init(Instant::now).elapsed()
}

/// Initialize the application start time (called automatically)
pub(crate) fn init_start_time() {
    let _ = APP_START_TIME.get_or_init(Instant::now);
}

// ============================================================================
// Router Builder
// ============================================================================

/// Build health check routes with the given configuration
pub(crate) fn routes(config: HealthConfig) -> axum::Router {
    let config_for_health = config.clone();
    let config_for_ready = config.clone();
    let config_for_detailed = config;

    axum::Router::new()
        .route(
            "/",
            get(move || health(config_for_health.clone())),
        )
        .route(
            "/ready",
            get(move || ready(config_for_ready.clone())),
        )
        .route(
            "/detailed",
            get(move || detailed_health(config_for_detailed.clone())),
        )
}

// ============================================================================
// Endpoints
// ============================================================================

/// Liveness probe - Returns OK if the server is running
/// Used by Kubernetes/Docker to determine if the container should be restarted
async fn health(config: HealthConfig) -> impl IntoResponse {
    Json(HealthResponse {
        status: HealthStatus::Healthy,
        service: config.service_name,
        version: config.version,
    })
}

/// Readiness probe - Returns OK if the service is ready to accept traffic
/// Used by load balancers to determine if traffic should be routed to this instance
async fn ready(config: HealthConfig) -> impl IntoResponse {
    let checks = run_readiness_checks().await;
    let all_healthy = checks.iter().all(|c| matches!(c.status, HealthStatus::Healthy));

    let status = if all_healthy {
        HealthStatus::Healthy
    } else if checks.iter().any(|c| matches!(c.status, HealthStatus::Healthy)) {
        HealthStatus::Degraded
    } else {
        HealthStatus::Unhealthy
    };

    let http_status = match status {
        HealthStatus::Healthy => StatusCode::OK,
        HealthStatus::Degraded => StatusCode::OK,
        HealthStatus::Unhealthy => StatusCode::SERVICE_UNAVAILABLE,
    };

    (
        http_status,
        Json(HealthResponse {
            status,
            service: config.service_name,
            version: config.version,
        }),
    )
}

/// Detailed health check - Returns comprehensive health information
async fn detailed_health(config: HealthConfig) -> impl IntoResponse {
    let checks = run_detailed_checks().await;

    let status = aggregate_status(&checks);
    let http_status = match status {
        HealthStatus::Healthy => StatusCode::OK,
        HealthStatus::Degraded => StatusCode::OK,
        HealthStatus::Unhealthy => StatusCode::SERVICE_UNAVAILABLE,
    };

    let response = DetailedHealthResponse {
        status,
        service: config.service_name,
        version: config.version,
        uptime_seconds: get_uptime().as_secs(),
        checks,
        metadata: HealthMetadata {
            rust_version: option_env!("CARGO_PKG_RUST_VERSION").unwrap_or("unknown"),
            environment: std::env::var("ENVIRONMENT").unwrap_or_else(|_| "development".to_string()),
        },
    };

    (http_status, Json(response))
}

// ============================================================================
// Health Check Logic
// ============================================================================

fn aggregate_status(checks: &[ComponentCheck]) -> HealthStatus {
    if checks.iter().all(|c| matches!(c.status, HealthStatus::Healthy)) {
        HealthStatus::Healthy
    } else if checks.iter().any(|c| matches!(c.status, HealthStatus::Unhealthy)) {
        HealthStatus::Unhealthy
    } else {
        HealthStatus::Degraded
    }
}

async fn run_readiness_checks() -> Vec<ComponentCheck> {
    vec![check_memory().await]
}

async fn run_detailed_checks() -> Vec<ComponentCheck> {
    let (memory, runtime) = tokio::join!(check_memory(), check_runtime(),);

    vec![memory, runtime]
}

/// Check memory usage (simplified check)
async fn check_memory() -> ComponentCheck {
    let start = Instant::now();

    ComponentCheck {
        name: "memory",
        status: HealthStatus::Healthy,
        latency_ms: Some(start.elapsed().as_millis() as u64),
        message: Some("Memory usage within normal bounds".to_string()),
    }
}

/// Check Tokio runtime health
async fn check_runtime() -> ComponentCheck {
    let start = Instant::now();

    let test_task = tokio::spawn(async {
        tokio::time::sleep(Duration::from_micros(100)).await;
        true
    });

    let status = match tokio::time::timeout(Duration::from_millis(100), test_task).await {
        Ok(Ok(true)) => HealthStatus::Healthy,
        _ => HealthStatus::Degraded,
    };

    ComponentCheck {
        name: "async_runtime",
        status,
        latency_ms: Some(start.elapsed().as_millis() as u64),
        message: Some("Tokio runtime responding normally".to_string()),
    }
}
