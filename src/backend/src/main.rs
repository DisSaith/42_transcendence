use axum::{routing::{get, post}, Router};
use sqlx::{ postgres::PgPoolOptions, FromRow };
use serde::Serialize;
use std::env;

mod auth;

// User struct (for each user registered on the application)
#[derive(Clone, Serialize, FromRow)]
pub struct User
{
    pub id: i32,
    pub username: String,
    pub email: String,
    #[serde(skip_serializing)] //security: doesn't send the password
    pub password_hash: String,
}

#[tokio::main]
async fn main() 
{
    let db_url = env::var("DATABASE_URL")
                        .expect("DATABASE_URL must be set");
    let pool = PgPoolOptions::new()
                                .connect(&db_url)
                                .await
                                .expect("Failed to connect to DB");
    sqlx::migrate!().run(&pool).await.expect("Migration failed");

    // Routing
    let app = Router::new()
                        .route("/", get(homepage))
                        .route("/api/health", get(health_check))
                        .route("/api/register", post(auth::register))
                        .route("/api/users", get(auth::list_users))
                        .route("/api/login", post(auth::login))
                        .with_state(pool);

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
                                .await
                                .expect("failed to bind on port 3000"); //remplace .unwrap()
    println!("\nServer running on http://localhost:3000");
    
    axum::serve(listener, app)
            .await
            .expect("server error");
}

async fn homepage() -> &'static str
{
    "DessinRapide"
}

async fn health_check() -> &'static str
{
    "Backend opérationnel !"
}
