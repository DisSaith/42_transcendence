use gloo_net::http::Request;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::{A, Route, Router, Routes};
use leptos_router::path;

mod auth;
<<<<<<< Updated upstream
=======
mod room;
>>>>>>> Stashed changes
mod game;

use crate::auth::LoginPage;
use crate::auth::RegisterPage;
<<<<<<< Updated upstream
=======
use crate::room::WaitingPage;
use crate::room::RoomPage;
>>>>>>> Stashed changes
use crate::game::GamePage;

// Struct share will all components
#[derive(Clone, Copy)]
struct UserState {
    connected: ReadSignal<bool>,
    set_connected: WriteSignal<bool>,
}

async fn fetch_backend_status() -> String {
    match Request::get("/api/health").send().await {
        Ok(resp) if resp.ok() => format!("Connecté [{}]", resp.status()),
        Ok(resp) => format!("Déconnecté [{}]", resp.status()),
        Err(err) => format!("Erreur depuis \"/api/health\" [{}]", err),
    }
}

async fn is_connected() -> bool {
    match Request::get("/api/me").send().await {
        Ok(resp) if resp.ok() => true,
        Ok(_) => false,
        Err(_) => false,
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
            <p class="qd-subtitle">"ft_transcendence de nofelten & acohaut"</p>

            <Show when=move || user.connected.get()
            fallback=move || view!{
            <A href="/register" attr:class="qd-btn">"Créer son compte"</A>
            <A href="/login" attr:class="qd-btn">"Se connecter"</A>
            }>
            <A href="/game" attr:class="qd-btn">"Commencer une partie"</A>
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
fn NavigationBarre() -> impl IntoView {
    let user = use_context::<UserState>().expect("UserState not shared yet");
    let logout = move |_| {
        spawn_local(async move {
            let _ = Request::get("/api/logout").send().await;
            user.set_connected.set(false);
        });
    };
    view! {
        <nav class="qd-nav">
            <Show when=move || user.connected.get()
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
    provide_context(UserState {
        connected,
        set_connected,
    });
    // Check the cookie of the user (if he's already log in or not)
    Effect::new(move |_| {
        spawn_local(async move {
            match Request::get("/api/me").send().await {
                Ok(resp) if resp.ok() => set_connected.set(true),
                Ok(_) => set_connected.set(false),
                Err(_) => set_connected.set(false),
            }
        });
    });

    view! {
        <Router>
            <NavigationBarre />

            // All routes (URL)
            <main class="qd-container">
                <Routes fallback=|| view! { <div class="qd-card"><h2 class="qd-title">"404 — Page introuvable"</h2></div> }>
                    <Route path=path!("/") view=HomePage />
                    <Route path=path!("/register") view=RegisterPage />
                    <Route path=path!("/login") view=LoginPage />
<<<<<<< Updated upstream
                    <Route path=path!("/game") view=GamePage />
=======
                    <Route path=path!("/game/:room_id") view=RoomPage />
                    <Route path=path!("/game/:room_id/draw") view=GamePage />
                    <Route path=path!("/game") view=WaitingPage />
>>>>>>> Stashed changes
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
