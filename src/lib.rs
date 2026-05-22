pub mod db;
pub mod models;
pub mod tools;

use sqlx::SqlitePool;
use std::sync::Arc;
use tokio::sync::Mutex;

pub struct AppState {
    pub pool: SqlitePool,
}

pub type SharedState = Arc<Mutex<AppState>>;
