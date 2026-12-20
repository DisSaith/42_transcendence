use axum::{
    Router,
    extract::FromRef,
    routing::{get, post},
};
use serde::Serialize;
use sqlx::{FromRow, PgPool, postgres::PgPoolOptions};
use std::{collections::HashMap, env, sync::Arc};
use tokio::sync::RwLock;

mod auth;
mod game;

use game::Rooms;

// Struct shared in all routes (backend)
// State needs Clone, FromRef is necessary for automatic extraction
#[derive(Clone, FromRef)]
pub struct AppState {
    pub pool: PgPool,
    pub rooms: Rooms,
}

// User struct (stocked in our data base)
#[derive(Clone, Serialize, FromRow)]
pub struct User {
    pub id: i32,
    pub username: String,
    pub email: String,
    #[serde(skip_serializing)] //security: doesn't send the password
    pub password_hash: String,
}

#[tokio::main]
async fn main() {
    let db_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let pool = PgPoolOptions::new()
        .connect(&db_url)
        .await
        .expect("Failed to connect to DB");
    sqlx::migrate!().run(&pool).await.expect("Migration failed");

    let rooms: Rooms = Arc::new(RwLock::new(HashMap::new()));

    let appstate = AppState { pool, rooms };

    // Routing
    let app = Router::new()
        .route("/", get(homepage))
        .route("/api/health", get(health_check))
        .route("/api/register", post(auth::register))
        .route("/api/users", get(auth::list_users))
        .route("/api/login", post(auth::login))
        .route("/api/logout", get(auth::logout))
        .route("/api/me", get(auth::me))
        .route("/api/rooms", get(game::list_rooms).post(game::create_room))
        .route("/api/rooms/{room_id}", get(game::check_room))
        .route("/ws/{room_id}", get(game::ws_handler))
        .with_state(appstate);

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .expect("failed to bind on port 3000"); //better than .unwrap()
    println!("\nServer running on http://localhost:3000");

    axum::serve(listener, app).await.expect("server error");
}

async fn homepage() -> &'static str {
    "DessinRapide"
}

async fn health_check() -> &'static str {
    "Backend opérationnel !"
}
