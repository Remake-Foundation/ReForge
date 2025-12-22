//! Post business logic

use super::model::*;
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};
use uuid::Uuid;

static STORE: LazyLock<Mutex<HashMap<Uuid, Post>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

pub struct PostService;

impl PostService {
    pub fn get_all() -> Vec<Post> {
        STORE.lock().unwrap().values().cloned().collect()
    }

    pub fn find(id: Uuid) -> Option<Post> {
        STORE.lock().unwrap().get(&id).cloned()
    }

    pub fn create(input: CreatePost) -> Post {
        let post = Post::new(input.title, input.content);
        STORE.lock().unwrap().insert(post.id, post.clone());
        post
    }

    pub fn update(id: Uuid, input: UpdatePost) -> Option<Post> {
        let mut store = STORE.lock().unwrap();
        let post = store.get_mut(&id)?;

        if let Some(title) = input.title {
            post.slug = super::model::slugify(&title);
            post.title = title;
        }
        if let Some(content) = input.content {
            post.content = content;
        }

        Some(post.clone())
    }

    pub fn delete(id: Uuid) -> bool {
        STORE.lock().unwrap().remove(&id).is_some()
    }
}
