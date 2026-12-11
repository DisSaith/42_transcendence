use axum::{
    Router,
    extract::ws::{Message, WebSocket, WebSocketUpgrade, CloseFrame},
    response::IntoResponse,
    routing::{get, post},
};
use serde::Serialize;
use sqlx::{FromRow, postgres::PgPoolOptions};
use std::env;

mod auth;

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

    // Routing
    let app = Router::new()
        .route("/", get(homepage))
        .route("/api/health", get(health_check))
        .route("/api/register", post(auth::register))
        .route("/api/users", get(auth::list_users))
        .route("/api/login", post(auth::login))
        .route("/api/logout", get(auth::logout))
        .route("/api/me", get(auth::me))
        .route("/ws", get(ws_handler))
        .with_state(pool);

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

async fn ws_handler(ws: WebSocketUpgrade) -> impl IntoResponse {
    ws.on_upgrade(handle_socket)
}

async fn handle_socket(mut socket: WebSocket) {
    // Return None if the stream has closed
    while let Some(msg) = socket.recv().await {
        if let Ok(msg) = msg {
            match msg {
                // 5 types of Messages (enum from Websocket)
                Message::Text(utf8_bytes) => {
                    println!("Text received: {}", utf8_bytes);
                    let result = socket.send(Message::Text(format!("Echo text: {}", utf8_bytes).into())).await;
                    if let Err(error) = result {
                        println!("Error sending: {}", error);
                        send_close_message(socket, 1011, &format!("Error occured: {}", error))
                            .await;
                        break;
                    }
                }
                Message::Binary(bytes) => {
                    println!("Bytes received: {} (length)", bytes.len());
                    let result = socket
                        .send(Message::Text(
                            format!("Received bytes of length: {}", bytes.len()).into(),
                        ))
                        .await;
                    if let Err(error) = result {
                        println!("Error sending: {}", error);
                        send_close_message(socket, 1011, &format!("Error occured: {}", error))
                            .await;
                        break;
                    }
                }
                _ => {} // Closes, Ping and Pong will be handled automatically
            }
        }
        else {
            let error = msg.err().unwrap();
            println!("Error receiving message: {:?}", error);
            send_close_message(socket, 1011, &format!("Error occured: {}", error)).await;
            break;
        }
    }
}

// We MAY “uncleanly” close a WebSocket connection at any time by simply dropping the WebSocket, ie: Break out of the recv loop.
// However, you may also use the graceful closing protocol, in which
// peer A sends a close frame, and does not send any further messages;
// peer B responds with a close frame, and does not send any further messages;
// peer A processes the remaining messages sent by peer B, before finally
// both peers close the connection.
//
// Close Code: https://kapeli.com/cheat_sheets/WebSocket_Status_Codes.docset/Contents/Resources/Documents/index
async fn send_close_message(mut socket: WebSocket, code: u16, reason: &str) {
    _ = socket
        .send(Message::Close(Some(CloseFrame {
            code: code,
            reason: reason.into(),
        })))
        .await;
}
