use reforge::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: i32,
    pub name: String,
    pub email: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateUserDto {
    pub name: String,
    pub email: String,
}

pub fn router() -> reforge::Router {
    reforge::Router::new()
        .get("/", list)
        .get("/:id", get_by_id)
        .post("/", create)
}

async fn list() -> impl IntoResponse {
    let users = vec![
        User { id: 1, name: "Alice".into(), email: "alice@example.com".into() },
        User { id: 2, name: "Bob".into(), email: "bob@example.com".into() },
    ];
    Json(users)
}

async fn get_by_id(Path(id): Path<i32>) -> impl IntoResponse {
    let user = User {
        id,
        name: "Alice".into(),
        email: "alice@example.com".into(),
    };
    Json(user)
}

async fn create(Json(dto): Json<CreateUserDto>) -> impl IntoResponse {
    let user = User {
        id: 3,
        name: dto.name,
        email: dto.email,
    };
    Json(user)
}
