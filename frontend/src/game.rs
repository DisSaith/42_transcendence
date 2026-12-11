use gloo_net::websocket::{Message, futures::WebSocket};
use gloo_net::http::Request;
use futures::{SinkExt, StreamExt, channel::mpsc};
use leptos::ev::SubmitEvent;
use leptos::logging;
use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::UserState;
use crate::Username;

pub fn GamePage() -> impl IntoView {
    let (message, set_message) = signal(String::new());
    let (response, set_response) = signal(String::new());
    let user_state = use_context::<UserState>().expect("UserState not shared yet");
    let username = use_context::<Username>().expect("Username not shared yet");
    let navigate = leptos_router::hooks::use_navigate();

    // Redirection to HomePage if user is not connected yet
    if user_state.connected.read() == false {
        navigate("/", Default::default());
    }

    // Connected by WebSocket for persistent connection with backend
    let ws = WebSocket::open("wss://localhost/ws").unwrap();
    let (mut write, mut read) = ws.split();
    
    // Canal non-bloquant : 'tx' reste utilisable à chaque clic (FnMut)
    // tx = transmission / rx = reception
    let (tx, mut rx) = mpsc::unbounded::<Message>();

    // Write WebSocket
    spawn_local(async move {
        logging::log!("Connexion WebSocket from : {}", username.username.read());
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
        logging::log!("WebSocket Closed for : {}", username.username.read());
    });

    let send = move |_| {
        // 'unbounded_set' prend '&self' : 'tx' n'est pas déplacé hors de la closure
        let _ = tx.unbounded_send(Message::Text(message.get_untracked()));
    };

    view! {
        <div>
            <h1 class="qd-title"> "Game" </h1>
            <p class="qd-subtitle"> "joueur connecté: " {username.username} </p>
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
        </div>
    }
}
