use futures::{SinkExt, StreamExt, channel::mpsc};
use gloo_net::http::Request;
use gloo_net::websocket::{Message, futures::WebSocket};
use leptos::logging;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::hooks::{use_navigate, use_params_map};
use serde::Deserialize;

use crate::UserState;
use crate::Username;
use crate::game::DrawingCanvas;
use crate::game::Timer;
use crate::game::CurrentWord;

#[derive(Deserialize, Clone)]
pub struct RoomInfo {
    pub id: String,
    pub player_count: usize,
}

#[derive(Deserialize)]
struct CreateRoomResponse {
    room_id: String,
}

#[component]
pub fn DisplayRooms() -> impl IntoView {
    let (rooms, set_rooms) = signal(Vec::<RoomInfo>::new());
    let (response, set_response) = signal(String::new());

    Effect::new(move |_| {
        spawn_local(async move {
            match Request::get("/api/rooms").send().await {
                Ok(resp) if resp.ok() => match resp.json::<Vec<RoomInfo>>().await {
                    Ok(rooms) => set_rooms.set(rooms),
                    Err(err) => set_response.set(format!("Erreur JSON : {err}")),
                },
                Ok(resp) => set_response.set(format!("Erreur serveur : {}", resp.status())),
                Err(err) => set_response.set(format!("Error réseau : {err}")),
            }
        })
    });

    view! {
        <div>
            <h2> "Salons disponibles" </h2>

            {move || {
                let err = response.get();
                (!err.is_empty()).then(|| view!{ <p> {err} </p> })
            }}
            <Show when=move || !rooms.read().is_empty()
                fallback=move || view!{
                    <p> "Aucun salon ouvert pour le moment" </p>
            }>
            <ul>
                <For
                    each=move || rooms.get()
                    key=|room| room.id.clone()
                    children=move |room| {
                        let room_url = format!("/game/{}", room.id);
                        view! {
                            <li>
                                <span>
                                    "Salon " {room.id} " — " {room.player_count} " joueur(s) "
                                </span>
                                <a href=room_url>"Rejoindre"</a>
                            </li>
                        }
                    }
                />
            </ul>
            </Show>
        </div>
    }
}

pub fn WaitingPage() -> impl IntoView {
    let user_state = use_context::<UserState>().expect("UserState not shared yet");
    let navigate = use_navigate();

    if user_state.connected.read_untracked() == false {
        navigate("/", Default::default());
    }

    // Créating a room in the backend then navigate to it
    let create_and_join_room = {
        let navigate = navigate.clone();
        move |_| {
            let navigate = navigate.clone();
            spawn_local(async move {
                if let Ok(resp) = Request::post("/api/rooms").send().await {
                    if let Ok(data) = resp.json::<CreateRoomResponse>().await {
                        navigate(&format!("/game/{}", data.room_id), Default::default());
                    }
                }
            });
        }
    };

    view! {
        <div class="qd-card">
            <h1 class="qd-title">"Jouer"</h1>
            <br />
            <DisplayRooms />
            <br />
            <button type="button" class="qd-btn" on:click=create_and_join_room.clone()>
                    "Commencer une partie"
             </button>
        </div>
    }
}

pub fn RoomPage() -> impl IntoView {
    let (message, set_message) = signal(String::new());
    let (response, set_response) = signal(String::new());
    let (show_canvas, set_show_canvas) = signal(false);
    let user_state = use_context::<UserState>().expect("UserState not shared yet");
    let user = use_context::<Username>().expect("Username not shared yet");
    let navigate = use_navigate();
    let params = use_params_map();

    // Redirection to HomePage if user is not connected yet
    if user_state.connected.read_untracked() == false {
        navigate("/", Default::default());
    }

    // Fetch param 'room_id' of the URL /game/{room_id}
    let room_id = params.read_untracked().get("room_id").unwrap_or_default();
    let ws_url = format!("wss://localhost:8443/ws/{}", room_id);

    // Connected by WebSocket for persistent connection with backend
    let ws = WebSocket::open(&ws_url).unwrap();
    logging::log!(
        "User: {} - Room: {} - connecting",
        user.username.get_untracked(),
        room_id
    );
    let (mut write, mut read) = ws.split();

    // non-blocking channel: 'tx' remains usable for each click (FnMut)
    // tx = transmission / rx = reception
    let (tx, mut rx) = mpsc::unbounded::<Message>();

    // Write WebSocket
    spawn_local(async move {
        while let Some(msg) = rx.next().await {
            if let Err(err) = write.send(msg).await {
                logging::log!("Error sending WebSocket : {:?}", err);
                break;
            };
        }
    });

    // Read WebSocket
    spawn_local(async move {
        while let Some(msg) = read.next().await {
            set_response.set(format!("1. {:?}", msg));
            logging::log!("1. {:?}", msg);
        }
        logging::log!("Room [{}] closed", room_id);
    });

    let send = move |_| {
        // 'unbounded_set' takes '&self': 'tx' is not moved out of the closure
        let _ = tx.unbounded_send(Message::Text(message.get_untracked()));
        set_message.set(String::from(""));
    };

    view! {
        <div class="qd-card-wide">
            <h1 class="qd-title"> "Game" </h1>
            <p class="qd-subtitle"> "joueur connecté: " {user.username} </p>
            <br />
            <input
                type="text"
                placeholder="message"
                prop:value=message
                on:input=move |ev| set_message.set(event_target_value(&ev))
            />
            <button type="button" on:click=send>
                "Envoyer"
            </button>
            <p> "Réponse : " {response} </p>
            <button
                type="button"
                class="qd-btn qd-btn-secondary"
                on:click=move |_| set_show_canvas.update(|s| *s = !*s)
            >
                {move || if show_canvas.get() { "Masquer le dessin" } else { "Afficher le dessin" }}
            </button>
            <div style:display=move || if show_canvas.get() { "block" } else { "none" }>
                <Timer seconds=60 />
                <CurrentWord />
                <DrawingCanvas />
            </div>
        </div>
    }
}
