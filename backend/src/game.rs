use axum::{
    Json,
    extract::{
        Path, State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    http::StatusCode,
    response::IntoResponse,
};
use axum_extra::extract::cookie::CookieJar;
use futures_util::{SinkExt, StreamExt};
use serde::Serialize;
use std::{collections::HashMap, sync::Arc};
use tokio::sync::{
    RwLock,
    broadcast::{Sender, channel},
};
use uuid::Uuid;

use crate::AppState;
use crate::auth::me;

// Alias very usefull
pub type Rooms = Arc<RwLock<HashMap<String, Room>>>;

pub struct Room {
    pub tx: Sender<String>,
    pub players: Vec<String>,
    pub scores: HashMap<String, u32>,
}

impl Room {
    pub fn new() -> Self {
        let (tx, _) = channel(100);
        Self {
            tx,
            players: Vec::new(),
            scores: HashMap::new(),
        }
    }
}

// Send to the frontend with get::list_rooms()
#[derive(Serialize)]
pub struct RoomInfo {
    pub id: String,
    pub player_count: usize,
}

// Create and return a Vec container of RoomInfo to the frontend
pub async fn list_rooms(State(rooms): State<Rooms>) -> Json<Vec<RoomInfo>> {
    let rooms_guard = rooms.read().await;

    let list: Vec<RoomInfo> = rooms_guard
        .iter()
        .map(|(id, room)| RoomInfo {
            id: id.clone(),
            player_count: room.players.len(),
        })
        .collect(); // build a collection from an iterator (.iter())

    Json(list)
}

// Check the existence of a room (with its id)
pub async fn check_room(Path(room_id): Path<String>, State(rooms): State<Rooms>) -> StatusCode {
    if rooms.read().await.contains_key(&room_id) == true {
        return StatusCode::OK;
    } else {
        return StatusCode::NOT_FOUND;
    }
}

// Create a room and add it to the HashMap
pub async fn create_room(
    State(appstate): State<AppState>,
    jar: CookieJar,
) -> Result<(StatusCode, Json<serde_json::Value>), StatusCode> {
    let user = me(axum::extract::State(appstate.pool), jar).await?;

    // generate un room code of 6 characters
    let room_id = Uuid::new_v4().to_string()[..6].to_uppercase();
    appstate
        .rooms
        .write()
        .await
        .insert(room_id.clone(), Room::new());

    println!("Room [{}] créated by {}", room_id, user.1.0.username);

    Ok((
        StatusCode::CREATED,
        Json(serde_json::json!({"room_id": room_id})),
    ))
}

// Handling WebSocket :
pub async fn ws_handler(
    Path(room_id): Path<String>,
    State(appstate): State<AppState>,
    ws: WebSocketUpgrade,
    jar: CookieJar,
) -> Result<impl IntoResponse, StatusCode> {
    // Check if the room exist in the HashMap
    let exist = appstate.rooms.read().await.contains_key(&room_id);
    if !exist {
        return Err(StatusCode::NOT_FOUND);
    }

    let user = me(axum::extract::State(appstate.pool), jar).await?;

    // continue in handle_socket
    Ok(ws.on_upgrade(move |ws| handle_socket(appstate.rooms, room_id, ws, user.1.0.username)))
}

async fn handle_socket(rooms: Rooms, room_id: String, socket: WebSocket, username: String) {
    let (mut sender, mut receiver) = socket.split();

    // 1. new receiver subscribe to the room (channel)
    // and get tx
    let (tx, mut rx) = {
        //we stock the key for writting (till this variable existe in this block)
        let mut rooms_guard = rooms.write().await;

        //we borrow the room thanks to rooms_guard (who has the writting key)
        let Some(room) = rooms_guard.get_mut(&room_id) else {
            return;
        };

        if !room.players.contains(&username) {
            room.players.push(username.clone());
        }

        // return tx and rx
        (room.tx.clone(), room.tx.subscribe())
    }; // room and rooms_guard are destroy at the end

    // 2. send messages from the room to users
    let send_task = tokio::spawn(async move {
        while let Ok(msg) = rx.recv().await {
            if sender.send(Message::from(msg)).await.is_err() {
                break;
            }
        }
    });

    // 3. Receive from frontend and parsing
    // Return None if the stream has closed
    while let Some(msg) = receiver.next().await {
        match msg {
            // 5 types of Messages (enum from Websocket)
            Ok(Message::Text(utf8_bytes)) => {
                println!("Room [{}] - User [{}] Text : {}", room_id, username, utf8_bytes);
                if let Err(error) = tx.send(format!("Echo text: {}", utf8_bytes)) {
                    println!("Error sending: {}", error);
                    break;
                }
            }
            Ok(Message::Binary(bytes)) => {
                println!(
                    "Room [{}] - User [{}] Bytes : {} (length)",
                    room_id,
                    username,
                    bytes.len()
                );
                if let Err(error) = tx.send(format!("Received bytes of length: {}", bytes.len())) {
                    println!("Error sending: {}", error);
                    break;
                }
            }
            Ok(_) => {} // Closes, Ping and Pong will be handled automatically
            Err(error) => {
                println!("Error receiving message: {:?}", error);
                break;
            }
        }
    }

    // 4. Cleaning when the player close the page
    send_task.abort();
    let _ = send_task.await; //wait the end of sending task

    if tx.receiver_count() == 0 {
        rooms.write().await.remove(&room_id);
        println!("Room [{}] deleted", room_id);
    }
}
