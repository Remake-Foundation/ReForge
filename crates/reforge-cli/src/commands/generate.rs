//! `forge generate` commands

use std::fs;
use std::path::Path;

fn to_pascal_case(s: &str) -> String {
    s.split('_')
        .map(|part| {
            let mut c = part.chars();
            match c.next() {
                None => String::new(),
                Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
            }
        })
        .collect()
}

fn to_snake_case(s: &str) -> String {
    s.to_lowercase().replace('-', "_")
}

pub fn route(name: &str) -> anyhow::Result<()> {
    let snake_name = to_snake_case(name);
    let pascal_name = to_pascal_case(&snake_name);
    
    let routes_dir = Path::new("src/routes");
    if !routes_dir.exists() {
        anyhow::bail!("src/routes directory not found. Are you in a Forge project?");
    }

    let file_path = routes_dir.join(format!("{}.rs", snake_name));
    if file_path.exists() {
        anyhow::bail!("Route {} already exists", snake_name);
    }

    let content = format!(
        r#"use reforge::prelude::*;
use crate::errors::AppError;

pub fn router() -> reforge::Router {{
    reforge::Router::new()
        .get("/", list)
        .get("/:id", get_by_id)
        .post("/", create)
        .put("/:id", update)
        .delete("/:id", delete)
}}

async fn list() -> Result<impl IntoResponse, AppError> {{
    // TODO: Implement list {}
    Ok(Json(serde_json::json!({{
        "data": []
    }})))
}}

async fn get_by_id(Path(id): Path<i32>) -> Result<impl IntoResponse, AppError> {{
    // TODO: Implement get {} by id
    Ok(Json(serde_json::json!({{
        "id": id
    }})))
}}

async fn create(Json(body): Json<serde_json::Value>) -> Result<impl IntoResponse, AppError> {{
    // TODO: Implement create {}
    Ok(Json(body))
}}

async fn update(
    Path(id): Path<i32>,
    Json(body): Json<serde_json::Value>,
) -> Result<impl IntoResponse, AppError> {{
    // TODO: Implement update {}
    Ok(Json(serde_json::json!({{
        "id": id,
        "updated": body
    }})))
}}

async fn delete(Path(id): Path<i32>) -> Result<impl IntoResponse, AppError> {{
    // TODO: Implement delete {}
    Ok(Json(serde_json::json!({{
        "id": id,
        "deleted": true
    }})))
}}
"#,
        snake_name, snake_name, snake_name, snake_name, snake_name
    );

    fs::write(&file_path, content)?;
    
    println!("✅ Created route: src/routes/{}.rs", snake_name);
    println!();
    println!("   Don't forget to register it in src/routes/mod.rs:");
    println!("   mod {};", snake_name);
    println!("   .nest(\"/{}\", {}::router())", snake_name, snake_name);

    Ok(())
}

pub fn model(name: &str) -> anyhow::Result<()> {
    let snake_name = to_snake_case(name);
    let pascal_name = to_pascal_case(&snake_name);
    
    let models_dir = Path::new("src/models");
    if !models_dir.exists() {
        anyhow::bail!("src/models directory not found. Are you in a Forge project?");
    }

    let file_path = models_dir.join(format!("{}.rs", snake_name));
    if file_path.exists() {
        anyhow::bail!("Model {} already exists", snake_name);
    }

    let content = format!(
        r#"use serde::{{Deserialize, Serialize}};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct {} {{
    pub id: i32,
    // TODO: Add fields
}}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Create{}Dto {{
    // TODO: Add fields
}}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Update{}Dto {{
    // TODO: Add fields
}}
"#,
        pascal_name, pascal_name, pascal_name
    );

    fs::write(&file_path, content)?;
    
    println!("✅ Created model: src/models/{}.rs", snake_name);
    println!();
    println!("   Don't forget to export it in src/models/mod.rs:");
    println!("   mod {};", snake_name);
    println!("   pub use {}::{};", snake_name, pascal_name);

    Ok(())
}

pub fn service(name: &str) -> anyhow::Result<()> {
    let snake_name = to_snake_case(name);
    let pascal_name = to_pascal_case(&snake_name);
    
    let services_dir = Path::new("src/services");
    if !services_dir.exists() {
        anyhow::bail!("src/services directory not found. Are you in a Forge project?");
    }

    let file_path = services_dir.join(format!("{}_service.rs", snake_name));
    if file_path.exists() {
        anyhow::bail!("Service {} already exists", snake_name);
    }

    let content = format!(
        r#"use crate::repositories::{}_repo::{}Repo;
use crate::models::{}::*;
use crate::errors::AppError;

#[derive(Clone)]
pub struct {}Service {{
    repo: {}Repo,
}}

impl {}Service {{
    pub fn new(repo: {}Repo) -> Self {{
        Self {{ repo }}
    }}

    pub async fn list(&self) -> Result<Vec<{}>, AppError> {{
        // TODO: Implement
        todo!()
    }}

    pub async fn find(&self, id: i32) -> Result<{}, AppError> {{
        // TODO: Implement
        todo!()
    }}

    pub async fn create(&self, dto: Create{}Dto) -> Result<{}, AppError> {{
        // TODO: Implement
        todo!()
    }}

    pub async fn update(&self, id: i32, dto: Update{}Dto) -> Result<{}, AppError> {{
        // TODO: Implement
        todo!()
    }}

    pub async fn delete(&self, id: i32) -> Result<(), AppError> {{
        // TODO: Implement
        todo!()
    }}
}}
"#,
        snake_name, pascal_name, snake_name,
        pascal_name, pascal_name,
        pascal_name, pascal_name,
        pascal_name, pascal_name,
        pascal_name, pascal_name,
        pascal_name, pascal_name
    );

    fs::write(&file_path, content)?;
    
    println!("✅ Created service: src/services/{}_service.rs", snake_name);
    println!();
    println!("   Don't forget to export it in src/services/mod.rs:");
    println!("   mod {}_service;", snake_name);
    println!("   pub use {}_service::{}Service;", snake_name, pascal_name);

    Ok(())
}

pub fn repo(name: &str) -> anyhow::Result<()> {
    let snake_name = to_snake_case(name);
    let pascal_name = to_pascal_case(&snake_name);
    
    let repos_dir = Path::new("src/repositories");
    if !repos_dir.exists() {
        anyhow::bail!("src/repositories directory not found. Are you in a Forge project?");
    }

    let file_path = repos_dir.join(format!("{}_repo.rs", snake_name));
    if file_path.exists() {
        anyhow::bail!("Repository {} already exists", snake_name);
    }

    let content = format!(
        r#"use crate::models::{}::*;
use crate::errors::AppError;

#[derive(Clone)]
pub struct {}Repo {{
    // TODO: Add database pool
}}

impl {}Repo {{
    pub fn new() -> Self {{
        Self {{}}
    }}

    pub async fn find_all(&self) -> Result<Vec<{}>, AppError> {{
        // TODO: Implement database query
        todo!()
    }}

    pub async fn find_by_id(&self, id: i32) -> Result<Option<{}>>, AppError> {{
        // TODO: Implement database query
        todo!()
    }}

    pub async fn create(&self, dto: &Create{}Dto) -> Result<{}, AppError> {{
        // TODO: Implement database insert
        todo!()
    }}

    pub async fn update(&self, id: i32, dto: &Update{}Dto) -> Result<{}, AppError> {{
        // TODO: Implement database update
        todo!()
    }}

    pub async fn delete(&self, id: i32) -> Result<(), AppError> {{
        // TODO: Implement database delete
        todo!()
    }}
}}
"#,
        snake_name,
        pascal_name,
        pascal_name,
        pascal_name, pascal_name,
        pascal_name, pascal_name,
        pascal_name, pascal_name
    );

    fs::write(&file_path, content)?;
    
    println!("✅ Created repository: src/repositories/{}_repo.rs", snake_name);
    println!();
    println!("   Don't forget to export it in src/repositories/mod.rs:");
    println!("   mod {}_repo;", snake_name);
    println!("   pub use {}_repo::{}Repo;", snake_name, pascal_name);

    Ok(())
}

pub fn migration(name: &str) -> anyhow::Result<()> {
    let migrations_dir = Path::new("migrations");
    if !migrations_dir.exists() {
        fs::create_dir_all(migrations_dir)?;
    }

    let timestamp = chrono_lite_timestamp();
    let snake_name = to_snake_case(name);
    let filename = format!("{}_{}.sql", timestamp, snake_name);
    let file_path = migrations_dir.join(&filename);

    let content = format!(
        r#"-- Migration: {}
-- Created: {}

-- Write your SQL here

"#,
        snake_name, timestamp
    );

    fs::write(&file_path, content)?;
    
    println!("✅ Created migration: migrations/{}", filename);

    Ok(())
}

fn chrono_lite_timestamp() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("Time went backwards");
    let secs = now.as_secs();
    
    // Convert to YYYYMMDDHHMMSS format (approximate)
    let days = secs / 86400;
    let years = 1970 + days / 365;
    let remaining_days = days % 365;
    let months = remaining_days / 30 + 1;
    let day = remaining_days % 30 + 1;
    let hours = (secs % 86400) / 3600;
    let minutes = (secs % 3600) / 60;
    let seconds = secs % 60;
    
    format!(
        "{:04}{:02}{:02}{:02}{:02}{:02}",
        years, months, day, hours, minutes, seconds
    )
}
