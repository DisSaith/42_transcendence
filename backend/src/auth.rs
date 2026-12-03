use argon2::{password_hash::{phc::PasswordHash, PasswordHasher, PasswordVerifier}, Argon2};
use axum::{extract::State, http::StatusCode, Json};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use serde::{Deserialize, Serialize};
use validator::{Validate, ValidationError};
use sqlx::PgPool;
use uuid::Uuid;

use crate::User;

// Données attendues dans le corps JSON de la requête POST
#[derive(Deserialize, Validate)]
pub struct RegisterRequest
{
    #[validate(
        length(min = 3, max = 20, message = "Pseudo : entre 3 et 20 caractères"), 
        custom(function = "validate_username"))]
    pub username: String,
    #[validate(email(message = "Format d'email invalide"))]
    pub email: String,
    #[validate(length(min = 8, message = "Mot de passe : au moins 8 caractères"))]
    pub password: String,
}

//Custom check for username
fn validate_username(username: &str) -> Result<(), ValidationError>
{
    if username.contains(' ')
    {
        return Err(ValidationError::new("Le pseudo ne doit pas contenir d'espace."));
    }
    Ok(())
}

#[derive(Deserialize)]
pub struct LoginRequest
{
    pub login: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct ErrorResponse
{
    pub error: String,
}

pub async fn register(
    State(pool): State<PgPool>,
    Json(request): Json<RegisterRequest>) 
    -> Result<(StatusCode, Json<User>), (StatusCode, Json<ErrorResponse>)>
{
    // 1. Validation des champs (exigence obligatoire du sujet)
    if let Err(validation_errors) = request.validate() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                error: validation_errors.to_string(),
            }),
        ));
    }

    // 2. Hachage et salage du mot de passe avec Argon2
    let password_hash = Argon2::default()
        .hash_password(request.password.as_bytes())
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse {
                    error: String::from("Erreur lors du hachage du mot de passe"),
                }),
            )
        })?
        .to_string();

    // 3. Insertion en base et récupération de l'utilisateur créé via RETURNING
    let result = sqlx::query_as::<_, User>(
        "INSERT INTO users (username, email, password_hash)
         VALUES ($1, $2, $3)
         RETURNING id, username, email, password_hash")
    .bind(&request.username)
    .bind(&request.email)
    .bind(&password_hash)
    .fetch_one(&pool)
    .await;

    // 4. Gestion de la réponse et des erreurs SQL (ex: doublon email/username)
    match result 
    {
        Ok(new_user) => Ok((StatusCode::CREATED, Json(new_user))),
        Err(sqlx::Error::Database(db_err)) if db_err.code().as_deref() == Some("23505") => 
        {
            Err((
                StatusCode::CONFLICT,
                Json(ErrorResponse {
                    error: String::from("Cet email ou ce pseudo est déjà utilisé"),}),
               ))
        }
        Err(_) => Err((
                        StatusCode::INTERNAL_SERVER_ERROR,
                        Json(ErrorResponse {
                            error: String::from("Erreur interne du serveur")}))),
    }
}

pub async fn login(
    State(pool): State<PgPool>,
    jar: CookieJar,
    Json(request) : Json<LoginRequest>)
    -> Result<(CookieJar, StatusCode), (StatusCode, Json<ErrorResponse>)> 
{
    // Recherche de l'utilisateur par username OU par email
    let user = sqlx::query_as::<_, User>(
        "SELECT id, username, email, password_hash
         FROM users
         WHERE username = $1 OR email = $1")
    .bind(&request.login)
    .fetch_optional(&pool)
    .await
    .map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                error: String::from("Erreur interne du serveur"),
            }),
        )
    })?;

    // Vérification du mot de passe si l'utilisateur existe
    if let Some(user) = user 
    {
        if let Ok(parsed_hash) = PasswordHash::new(&user.password_hash)
        {
            if Argon2::default()
                .verify_password(request.password.as_bytes(), &parsed_hash)
                .is_ok()
            {
                // génération d'un token aléatoire
                let session_token = Uuid::new_v4().to_string();

                // ajout de cette session à la database
                sqlx::query("INSERT INTO sessions (token, user_id) VALUES ($1, $2)")
                    .bind(&session_token)
                    .bind(user.id)
                    .execute(&pool)
                    .await
                    .map_err(|_| {
                        (
                            StatusCode::INTERNAL_SERVER_ERROR,
                            Json(ErrorResponse {
                            error: String::from("Impossible de créer la session"),
                            }),
                        )
                    })?;

                // création du cookie lié au token puis renvoyé dans la CookieJar du nav
                // Cookie (clé=valeur)
                // /!\ un cookie doit toujours être "session_id"=.. pour le navig
                let cookie = Cookie::build(("session_id", session_token))
                                    .path("/")
                                    .http_only(true)
                                    .same_site(SameSite::Lax);
                
                // Si Ok : renvoi que tout est bon au frontend + cookie
                return Ok((jar.add(cookie), StatusCode::OK));
            }
        }
    }

    // Sinon : renvoi une erreur au frontend
    Err(( StatusCode::BAD_REQUEST, Json(ErrorResponse { 
            error: String::from("Identifiants incorrects") })))
}

pub async fn check_login(
    State(pool) : State<PgPool>,
    jar : CookieJar)
    -> Result<(StatusCode, Json<User>), StatusCode> 
{
    // Verifie si un cookie existe pour l'utilisateur (s'il est log in)
    // ok_or() transforme un None en Err()
    let cookie = jar.get("session_id").ok_or(StatusCode::UNAUTHORIZED)?;

    let user = sqlx::query_as::<_, User>("SELECT u.id, u.username, u.email, u.password_hash
                                        FROM users u
                                        INNER JOIN sessions s ON s.user_id = u.id
                                        WHERE s.token = $1 AND s.expires_at > NOW()")
                    .bind(&cookie.value())
                    .fetch_optional(&pool)
                    .await
                    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    match user 
    {
        Some(user) => return Ok((StatusCode::OK, Json(user))),
        None => Err(StatusCode::UNAUTHORIZED),
    }

}

pub async fn list_users(State(pool): State<PgPool>) 
                 -> Result<Json<Vec<User>>, StatusCode>
{
    sqlx::query_as::<_, User>("SELECT id, username, email, password_hash FROM users")
        .fetch_all(&pool).await
        .map(Json)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}
