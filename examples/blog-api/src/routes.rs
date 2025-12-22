//! Route registration

use reforge::prelude::*;

// [reforge:imports]
use crate::authors;
use crate::posts;
// [/reforge:imports]

/// Register all application routes.
pub fn all(app: Reforge) -> Reforge {
    app.get("/", || async { "🔥 Welcome to Blog API — Powered by Reforge" })
        .register_at("/api", api())
}

/// Public API routes
fn api() -> Router {
    Router::new()
        .nest("/posts", posts::routes())
        .nest("/authors", authors::routes())

        
}
