use gloo_net::http::Request;
use leptos::prelude::*;
use leptos_router::components::{Route, Router, Routes, A};
use leptos_router::path;

mod auth;

use crate::auth::RegisterPage;
use crate::auth::LoginPage;

async fn fetch_backend_status() -> String
{
    match Request::get("/api/health").send().await 
    {
        Ok(resp) if resp.ok() => format!("Connecté [{}]", resp.status()),
        Ok(resp) => format!("Déconnecté [{}]", resp.status()),
        Err(err) => format!("Erreur [{}]", err)
    }
}

async fn check_login_user() -> String
{
    match Request::get("/api/users").send().await
    {
        Ok(resp) if resp.ok() => format!("user logged [{}]", resp.status()),
        Ok(resp) => format!("user not connected [{}]", resp.status()),
        Err(err) => format!("Erreur with cookie handling [{}]", err)
    }
}

#[component]
fn BackendStatus() -> impl IntoView 
{
    let backend_status = LocalResource::new(move || fetch_backend_status());

    view!{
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
fn LoginStatus() -> impl IntoView 
{
    let login_status = LocalResource::new(move || check_login_user());

    view!{
        <p> "User login status : "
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
fn HomePage() -> impl IntoView 
{
    view! {
        <div class="qd-card">
            <h1 class="qd-title">"DessinRapide"</h1>
            <p class="qd-subtitle">"ft_transcendence de nofelten & acohaut"</p>

            <A href="/register" attr:class="qd-btn">"Créer son compte"</A>
            <A href="/login" attr:class="qd-btn">"Se connecter"</A>

            <hr class="qd-divider" />

            <div class="qd-status-badge">
            <BackendStatus />  // component DYW
            <LoginStatus /> // test cookie avec backend
            </div>
        </div>
    }
}

#[component]
fn App() -> impl IntoView {
    view! {
        <Router>
            // Bare de navigation affichée sur toutes les pages
            <nav class="qd-nav">
                <A href="/">"Accueil"</A>
                <A href="/register">"Inscription"</A>
                <A href="/login">"Connexion"</A>
            </nav>
            
            // Différentes pages & URL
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
    // affiche les messages d'erreur dans la console du navigateur
    console_error_panic_hook::set_once();
    mount_to_body(App);
}
