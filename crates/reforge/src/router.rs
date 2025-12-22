//! Router wrapper for ergonomic route registration.

use axum::{
    handler::Handler,
    routing::{MethodRouter, get, post, put, patch, delete},
};

/// A thin wrapper around axum::Router for ergonomic chaining
pub struct Router {
    inner: axum::Router,
}

impl Router {
    pub fn new() -> Self {
        Self {
            inner: axum::Router::new(),
        }
    }

    /// Add a GET route
    pub fn get<H, T>(mut self, path: &str, handler: H) -> Self
    where
        H: Handler<T, ()>,
        T: 'static,
    {
        self.inner = self.inner.route(path, get(handler));
        self
    }

    /// Add a POST route
    pub fn post<H, T>(mut self, path: &str, handler: H) -> Self
    where
        H: Handler<T, ()>,
        T: 'static,
    {
        self.inner = self.inner.route(path, post(handler));
        self
    }

    /// Add a PUT route
    pub fn put<H, T>(mut self, path: &str, handler: H) -> Self
    where
        H: Handler<T, ()>,
        T: 'static,
    {
        self.inner = self.inner.route(path, put(handler));
        self
    }

    /// Add a PATCH route
    pub fn patch<H, T>(mut self, path: &str, handler: H) -> Self
    where
        H: Handler<T, ()>,
        T: 'static,
    {
        self.inner = self.inner.route(path, patch(handler));
        self
    }

    /// Add a DELETE route
    pub fn delete<H, T>(mut self, path: &str, handler: H) -> Self
    where
        H: Handler<T, ()>,
        T: 'static,
    {
        self.inner = self.inner.route(path, delete(handler));
        self
    }

    /// Add a route with a custom method router
    pub fn route(mut self, path: &str, method_router: MethodRouter) -> Self {
        self.inner = self.inner.route(path, method_router);
        self
    }

    /// Nest another router under a path prefix
    pub fn nest(mut self, path: &str, router: Router) -> Self {
        self.inner = self.inner.nest(path, router.inner);
        self
    }

    /// Convert to the inner axum Router
    pub fn into_inner(self) -> axum::Router {
        self.inner
    }
}

impl Default for Router {
    fn default() -> Self {
        Self::new()
    }
}

impl From<Router> for axum::Router {
    fn from(router: Router) -> Self {
        router.inner
    }
}
