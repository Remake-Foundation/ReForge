//! Posts feature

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

async fn list() -> Json<Vec<Post>> {
    Json(PostService::get_all())
}

async fn get_one(Path(id): Path<Uuid>) -> impl IntoResponse {
    match PostService::find(id) {
        Some(post) => Ok(Json(post)),
        None => Err(StatusCode::NOT_FOUND),
    }
}

async fn create(Json(input): Json<CreatePost>) -> impl IntoResponse {
    let post = PostService::create(input);
    (StatusCode::CREATED, Json(post))
}

async fn update(Path(id): Path<Uuid>, Json(input): Json<UpdatePost>) -> impl IntoResponse {
    match PostService::update(id, input) {
        Some(post) => Ok(Json(post)),
        None => Err(StatusCode::NOT_FOUND),
    }
}

async fn delete(Path(id): Path<Uuid>) -> impl IntoResponse {
    match PostService::delete(id) {
        true => StatusCode::NO_CONTENT,
        false => StatusCode::NOT_FOUND,
    }
}
