use gloo_net::http::Request;
use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos::task::spawn_local;
use serde::{Deserialize, Serialize};

pub fn GamePage() -> impl IntoView {
    view! {
        <div>
            <h1> "Game" </h1>
        </div>
    }
}
