//! Author business logic

use super::model::*;
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};
use uuid::Uuid;

static STORE: LazyLock<Mutex<HashMap<Uuid, Author>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

pub struct AuthorService;

impl AuthorService {
    pub fn get_all() -> Vec<Author> {
        STORE.lock().unwrap().values().cloned().collect()
    }

    pub fn find(id: Uuid) -> Option<Author> {
        STORE.lock().unwrap().get(&id).cloned()
    }

    pub fn create(input: CreateAuthor) -> Author {
        let author = Author::new(input.name, input.email);
        STORE.lock().unwrap().insert(author.id, author.clone());
        author
    }

    pub fn update(id: Uuid, input: UpdateAuthor) -> Option<Author> {
        let mut store = STORE.lock().unwrap();
        let author = store.get_mut(&id)?;

        if let Some(name) = input.name {
            author.name = name;
        }
        if let Some(email) = input.email {
            author.email = email;
        }

        Some(author.clone())
    }

    pub fn delete(id: Uuid) -> bool {
        STORE.lock().unwrap().remove(&id).is_some()
    }
}
