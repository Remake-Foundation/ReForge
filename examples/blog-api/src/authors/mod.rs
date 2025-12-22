//! Authors feature

mod model;
mod service;

use axum::{extract::Path, http::StatusCode, response::IntoResponse, Json};
use reforge::prelude::*;
use uuid::Uuid;

pub use model::*;
use service::*;

pub fn routes() -> Router {
    Router::new()
        .route("/", get(list).post(create))
        .route("/{id}", get(get_one).put(update).delete(delete))
}

async fn list() -> Json<Vec<Author>> {
    Json(AuthorService::get_all())
}

async fn get_one(Path(id): Path<Uuid>) -> impl IntoResponse {
    match AuthorService::find(id) {
        Some(author) => Ok(Json(author)),
        None => Err(StatusCode::NOT_FOUND),
    }
}

async fn create(Json(input): Json<CreateAuthor>) -> impl IntoResponse {
    let author = AuthorService::create(input);
    (StatusCode::CREATED, Json(author))
}

async fn update(Path(id): Path<Uuid>, Json(input): Json<UpdateAuthor>) -> impl IntoResponse {
    match AuthorService::update(id, input) {
        Some(author) => Ok(Json(author)),
        None => Err(StatusCode::NOT_FOUND),
    }
}

async fn delete(Path(id): Path<Uuid>) -> impl IntoResponse {
    match AuthorService::delete(id) {
        true => StatusCode::NO_CONTENT,
        false => StatusCode::NOT_FOUND,
    }
}
