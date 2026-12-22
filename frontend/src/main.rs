use gloo_net::http::Request;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::{A, Route, Router, Routes};
use leptos_router::path;
use serde::Deserialize;

mod auth;
mod room;
mod game;

use crate::auth::LoginPage;
use crate::auth::RegisterPage;
use crate::room::WaitingPage;
use crate::room::RoomPage;

// Struct UserState shared with all components
#[derive(Clone, Copy)]
struct UserState {
    connected: ReadSignal<bool>,
    set_connected: WriteSignal<bool>,
}

// Struct Username shared with all components
#[derive(Clone, Copy)]
struct Username {
    username: ReadSignal<String>,
    set_username: WriteSignal<String>,
}

// Struct received from backend (/register, /me)
#[derive(Deserialize, Clone, Debug)]
struct User {
    id: usize,
    username: String,
    email: String,
}

async fn fetch_backend_status() -> String {
    match Request::get("/api/health").send().await {
        Ok(resp) if resp.ok() => format!("Connecté [{}]", resp.status()),
        Ok(resp) => format!("Déconnecté [{}]", resp.status()),
        Err(err) => format!("Erreur depuis \"/api/health\" [{}]", err),
    }
}

async fn fetch_user_status() -> String {
    match Request::get("/api/me").send().await {
        Ok(resp) if resp.ok() => format!("Connecté [{}]", resp.status()),
        Ok(resp) => format!("Déconnecté [{}]", resp.status()),
        Err(err) => format!("Erreur depuis \"api/me\" [{}]", err),
    }
}

#[component]
fn BackendStatus() -> impl IntoView {
    let backend_status = LocalResource::new(move || fetch_backend_status());

    view! {
        <p> "Backend : "
        { move || match backend_status.get()
            {
                None => "en attente..".to_string(),
                Some(status) => status,
            }
        }
        </p>
    }
}

#[component]
fn LoginStatus() -> impl IntoView {
    let login_status = LocalResource::new(move || fetch_user_status());

    view! {
        <p> "Etat de l'utilisateur : "
        { move || match login_status.get()
            {
                None => "en attente..".to_string(),
                Some(status) => status,
            }
        }
        </p>
    }
}

#[component]
fn HomePage() -> impl IntoView {
    let user = use_context::<UserState>().expect("UserState not shared yet");

    view! {
        <div class="qd-card">
            <h1 class="qd-title">"DessinRapide"</h1>
            <p class="qd-subtitle">"ft_transcendence de nofelten, ccauderl, jmetayer, opapouts & acohaut"</p>

            <Show when=move || user.connected.get()
                fallback=move || view! {
                    <A href="/register" attr:class="qd-btn">"Créer son compte"</A>
                    <A href="/login" attr:class="qd-btn">"Se connecter"</A>
            }>
                <A href="/game" attr:class="qd-btn">"Jouer"</A>
            </Show>

            <hr class="qd-divider" />
            <div class="qd-status-badge">
                <BackendStatus />  // component DYW
                <LoginStatus /> // show if user is connected (cookie)
            </div>
        </div>
    }
}

// Navigation bar displayed on all pages
#[component]
fn NavigationBar() -> impl IntoView {
    let user_state = use_context::<UserState>().expect("UserState not shared yet");
    let navigate = leptos_router::hooks::use_navigate();
    let logout = move |_| {
        spawn_local(async move {
            let _ = Request::get("/api/logout").send().await;
            user_state.set_connected.set(false);
        });
    };

    // If the user disconnects, he's redirected into HomePage
    Effect::new(move |_| {
        if user_state.connected.read() == false {
            navigate("/", Default::default());
        }
    });

    view! {
        <nav class="qd-nav">
            <Show when=move || user_state.connected.get()
            fallback= move || view!{
                <A href="/">"Accueil"</A>
                <A href="/register">"Inscription"</A>
                <A href="/login">"Connexion"</A>
            }>
                <A href="/">"Accueil"</A>
                <A href="/game">"Jouer"</A>
                <button type="button" class="qd-btn" on:click=logout>
                    "Déconnexion"
                </button>
            </Show>
        </nav>
    }
}

// Main function for frontend
#[component]
fn App() -> impl IntoView {
    let (connected, set_connected) = signal(false);
    let (username, set_username) = signal(String::new());

    // Shared these variables throughout all the applications
    provide_context(UserState {
        connected,
        set_connected,
    });
    provide_context(Username {
        username,
        set_username,
    });

    // Check the cookie of the user (if he's already log in or not)
    Effect::new(move |_| {
        spawn_local(async move {
            match Request::get("/api/me").send().await {
                Ok(resp) if resp.ok() => {
                    set_connected.set(true);
                    if let Ok(user) = resp.json::<User>().await {
                        set_username.set(user.username);
                    }
                }
                Ok(_) => set_connected.set(false),
                Err(_) => set_connected.set(false),
            }
        });
    });

    view! {
        <Router>
            <NavigationBar />

            // All routes (URL)
            <main class="qd-container">
                <Routes fallback=|| view! { <div class="qd-card"><h2 class="qd-title">"404 — Page introuvable"</h2></div> }>
                    <Route path=path!("/") view=HomePage />
                    <Route path=path!("/register") view=RegisterPage />
                    <Route path=path!("/login") view=LoginPage />
                    <Route path=path!("/game/:room_id") view=RoomPage />
                    <Route path=path!("/game") view=WaitingPage />
                </Routes>
            </main>
        </Router>
    }
}

fn main() {
    // displays error messages in the browser console
    console_error_panic_hook::set_once();
    mount_to_body(App);
}
