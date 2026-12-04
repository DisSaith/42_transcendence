use gloo_net::http::Request;
use leptos::prelude::*;
use leptos_router::components::{A, Route, Router, Routes};
use leptos_router::path;
use leptos::task::spawn_local;

mod auth;

use crate::auth::LoginPage;
use crate::auth::RegisterPage;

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
    view! {
        <div class="qd-card">
            <h1 class="qd-title">"DessinRapide"</h1>
            <p class="qd-subtitle">"ft_transcendence de nofelten & acohaut"</p>

            <A href="/register" attr:class="qd-btn">"Créer son compte"</A>
            <A href="/login" attr:class="qd-btn">"Se connecter"</A>

            <hr class="qd-divider" />

            <div class="qd-status-badge">
            <BackendStatus />  // component DYW
            <LoginStatus /> // show if user is connected (cookie)
            </div>
        </div>
    }
}

#[component]
fn App() -> impl IntoView {
    let logout = move |_| {
        spawn_local(async move {
            let _ = Request::get("/api/logout").send().await;
        }
        );
    };

    view! {
        <Router>
            // Navigation bar displayed on all pages
            <nav class="qd-nav">
                <A href="/">"Accueil"</A>
                <A href="/register">"Inscription"</A>
                <A href="/login">"Connexion"</A>
                <button type="button" class="qd-btn" on:click=logout>
                    "Déconnexion"
                </button>
            </nav>

            // All routes (URL)
            <main class="qd-container">
                <Routes fallback=|| view! { <div class="qd-card"><h2 class="qd-title">"404 — Page introuvable"</h2></div> }>
                    <Route path=path!("/") view=HomePage />
                    <Route path=path!("/register") view=RegisterPage />
                    <Route path=path!("/login") view=LoginPage />
                </Routes>
            </main>
        </Router>
    }
}

fn main() {
    // displays error messages in the browser console
    console_error_panic_hook::set_once();
    mount_to_body(App);
 view!}
