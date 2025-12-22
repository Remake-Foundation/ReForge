use reforge::prelude::*;

mod routes;

#[tokio::main]
async fn main() -> Result<()> {
    Reforge::new()
        .with_config()
        .with_tracing()
        .with_routes(routes::register)
        .run()
        .await
}
