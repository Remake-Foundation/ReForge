//! Blog API — Reforge Example

use reforge::prelude::*;

// [reforge:modules]
mod authors;
mod posts;
// [/reforge:modules]

mod routes;

#[tokio::main]
async fn main() -> Result<()> {
    Reforge::new()
        .with_config()
        .with_tracing()
        .with_healthcheck("/health")  // Built-in health endpoints
        .with_routes(routes::all)
        .run()
        .await
}
