mod health;
mod users;

use reforge::Reforge;

pub fn register(app: Reforge) -> Reforge {
    app.get("/", || async { "🔥 Welcome to Reforge!" })
        .get("/health", health::check)
        .nest("/users", users::router())
}
