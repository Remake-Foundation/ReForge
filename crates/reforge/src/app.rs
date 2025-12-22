//! Main Forge application builder.

use crate::{config::Config, health::{self, HealthConfig}, tracing_setup, Router, Result};
use axum::{
    handler::Handler,
    routing::{get, post, put, patch, delete, MethodRouter},
};
use std::net::SocketAddr;
use tower_http::trace::TraceLayer;
use tracing::info;

/// The main Reforge application builder
pub struct Reforge {
    router: axum::Router,
    config: Config,
    tracing_enabled: bool,
}

impl Reforge {
    /// Create a new Reforge application with default config
    pub fn new() -> Self {
        Self {
            router: axum::Router::new(),
            config: Config::default(),
            tracing_enabled: false,
        }
    }

    /// Load configuration from forge.toml and environment
    pub fn with_config(mut self) -> Self {
        match Config::load() {
            Ok(config) => self.config = config,
            Err(e) => {
                eprintln!("Warning: Failed to load config: {}. Using defaults.", e);
            }
        }
        self
    }

    /// Enable tracing/logging with environment-appropriate defaults
    pub fn with_tracing(mut self) -> Self {
        if !self.tracing_enabled {
            tracing_setup::init_tracing(self.config.env);
            self.tracing_enabled = true;
            self.router = self.router.layer(TraceLayer::new_for_http());
        }
        self
    }

    pub fn with_swagger(self) -> Self {
        // Placeholder for future Swagger/OpenAPI integration
        self
    }

    /// Add a layer/extension to the router (for sharing state)
    pub fn layer<L>(mut self, layer: L) -> Self
    where
        L: tower::Layer<axum::routing::Route> + Clone + Send + Sync + 'static,
        L::Service: tower::Service<
                axum::http::Request<axum::body::Body>,
                Response = axum::response::Response,
                Error = std::convert::Infallible,
            > + Clone
            + Send
            + Sync
            + 'static,
        <L::Service as tower::Service<axum::http::Request<axum::body::Body>>>::Future: Send + 'static,
    {
        self.router = self.router.layer(layer);
        self
    }

    /// Add a GET route
    pub fn get<H, T>(mut self, path: &str, handler: H) -> Self
    where
        H: Handler<T, ()>,
        T: 'static,
    {
        self.router = self.router.route(path, get(handler));
        self
    }

    /// Add a POST route
    pub fn post<H, T>(mut self, path: &str, handler: H) -> Self
    where
        H: Handler<T, ()>,
        T: 'static,
    {
        self.router = self.router.route(path, post(handler));
        self
    }

    /// Add a PUT route
    pub fn put<H, T>(mut self, path: &str, handler: H) -> Self
    where
        H: Handler<T, ()>,
        T: 'static,
    {
        self.router = self.router.route(path, put(handler));
        self
    }

    /// Add a PATCH route
    pub fn patch<H, T>(mut self, path: &str, handler: H) -> Self
    where
        H: Handler<T, ()>,
        T: 'static,
    {
        self.router = self.router.route(path, patch(handler));
        self
    }

    /// Add a DELETE route
    pub fn delete<H, T>(mut self, path: &str, handler: H) -> Self
    where
        H: Handler<T, ()>,
        T: 'static,
    {
        self.router = self.router.route(path, delete(handler));
        self
    }

    /// Add a route with a custom method router
    pub fn route(mut self, path: &str, method_router: MethodRouter) -> Self {
        self.router = self.router.route(path, method_router);
        self
    }

    /// Register a module's routes (merge at root level)
    /// 
    /// The router's routes are merged directly into the application.
    /// Use this when the module defines its own path prefixes.
    /// 
    /// # Example
    /// ```rust,ignore
    /// app.register(health::routes())  // routes define /health, /health/ready
    /// ```
    pub fn register(mut self, router: Router) -> Self {
        self.router = self.router.merge(router.into_inner());
        self
    }

    /// Register a module's routes under a path prefix
    /// 
    /// All routes from the router are nested under the given prefix.
    /// Use this for grouping routes (e.g., /v1, /external, /admin).
    /// 
    /// # Example
    /// ```rust,ignore
    /// app.register_at("/v1", api_v1::routes())  // /v1/posts, /v1/authors
    /// ```
    pub fn register_at(mut self, prefix: &str, router: Router) -> Self {
        self.router = self.router.nest(prefix, router.into_inner());
        self
    }

    /// Add built-in health check endpoints at the specified path
    /// 
    /// This adds three endpoints:
    /// - `{path}/` - Liveness probe (is the service running?)
    /// - `{path}/ready` - Readiness probe (is the service ready for traffic?)
    /// - `{path}/detailed` - Detailed health with component checks and uptime
    /// 
    /// # Example
    /// ```rust,ignore
    /// Reforge::new()
    ///     .with_healthcheck("/health")  // Adds /health, /health/ready, /health/detailed
    ///     .run()
    ///     .await
    /// ```
    pub fn with_healthcheck(mut self, path: &str) -> Self {
        health::init_start_time();
        let health_config = HealthConfig::new(
            env!("CARGO_PKG_NAME"),
            env!("CARGO_PKG_VERSION"),
        );
        self.router = self.router.nest(path, health::routes(health_config));
        self
    }

    /// Add built-in health check endpoints with custom service info
    /// 
    /// # Example
    /// ```rust,ignore
    /// Reforge::new()
    ///     .with_healthcheck_config("/health", HealthConfig::new("my-api", "1.0.0"))
    ///     .run()
    ///     .await
    /// ```
    pub fn with_healthcheck_config(mut self, path: &str, config: HealthConfig) -> Self {
        health::init_start_time();
        self.router = self.router.nest(path, health::routes(config));
        self
    }

    /// Register routes using a function
    pub fn with_routes<F>(self, register: F) -> Self
    where
        F: FnOnce(Self) -> Self,
    {
        register(self)
    }

    /// Run the application on the configured address
    pub async fn run(self) -> Result<()> {
        let addr: SocketAddr = self.config.bind_addr().parse().map_err(|e| {
            crate::AppError::internal(format!("Invalid bind address: {}", e))
        })?;

        info!("🔥 Reforge server starting on http://{}", addr);
        info!("   Environment: {:?}", self.config.env);

        let listener = tokio::net::TcpListener::bind(addr).await?;
        axum::serve(listener, self.router).await?;

        Ok(())
    }

    /// Run the application on a specific address (overrides config)
    pub async fn run_on(self, addr: &str) -> Result<()> {
        let addr: SocketAddr = addr.parse().map_err(|e| {
            crate::AppError::internal(format!("Invalid bind address: {}", e))
        })?;

        info!("🔥 Reforge server starting on http://{}", addr);
        info!("   Environment: {:?}", self.config.env);

        let listener = tokio::net::TcpListener::bind(addr).await?;
        axum::serve(listener, self.router).await?;

        Ok(())
    }
}

impl Default for Reforge {
    fn default() -> Self {
        Self::new()
    }
}
