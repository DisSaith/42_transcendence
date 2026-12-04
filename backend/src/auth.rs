use argon2::{
    Argon2,
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};
use axum::{Json, extract::State, http::StatusCode};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;
use validator::{Validate, ValidationError};

use crate::User;

// Struct for request registration (received from frontend)
#[derive(Deserialize, Validate)]
pub struct RegisterRequest {
    #[validate(
        length(min = 3, max = 20, message = "Pseudo : entre 3 et 20 caractères"),
        custom(function = "validate_username")
    )]
    pub username: String,
    #[validate(email(message = "Format d'email invalide"))]
    pub email: String,
    #[validate(length(min = 8, message = "Mot de passe : au moins 8 caractères"))]
    pub password: String,
}

//Custom check for username (used by validate in RegisterRequest)
fn validate_username(username: &str) -> Result<(), ValidationError> {
    if username.contains(' ') {
        return Err(ValidationError::new(
            "Le pseudo ne doit pas contenir d'espace.",
        ));
    }
    Ok(())
}

// Struct used for request login
#[derive(Deserialize)]
pub struct LoginRequest {
    pub login: String,
    pub password: String,
}

// Struct used to send error messages
#[derive(Serialize)]
pub struct ErrorResponse {
    pub error: String,
}

pub async fn register(
    State(pool): State<PgPool>,
    Json(request): Json<RegisterRequest>,
) -> Result<(StatusCode, Json<User>), (StatusCode, Json<ErrorResponse>)> {
    // 1. Validation of fields (mandatory requirement of the subject)
    if let Err(validation_errors) = request.validate() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                error: validation_errors.to_string(),
            }),
        ));
    }

    // 2. Hashing and salting the password with Argon2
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

    // 3. Inserting in the base and retrieving the user created via RETURNING
    let result = sqlx::query_as::<_, User>(
        "INSERT INTO users (username, email, password_hash)
         VALUES ($1, $2, $3)
         RETURNING id, username, email, password_hash",
    )
    .bind(&request.username)
    .bind(&request.email)
    .bind(&password_hash)
    .fetch_one(&pool)
    .await;

    // 4. Management of SQL response and errors (e.g., duplicate email/username)
    match result {
        Ok(new_user) => Ok((StatusCode::CREATED, Json(new_user))),
        Err(sqlx::Error::Database(db_err)) if db_err.code().as_deref() == Some("23505") => Err((
            StatusCode::CONFLICT,
            Json(ErrorResponse {
                error: String::from("Cet email ou ce pseudo est déjà utilisé"),
            }),
        )),
        Err(_) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                error: String::from("Erreur interne du serveur"),
            }),
        )),
    }
}

pub async fn login(
    State(pool): State<PgPool>,
    jar: CookieJar,
    Json(request): Json<LoginRequest>,
) -> Result<(CookieJar, StatusCode), (StatusCode, Json<ErrorResponse>)> {
    // User search by username OR by email
    let user = sqlx::query_as::<_, User>(
        "SELECT id, username, email, password_hash
         FROM users
         WHERE username = $1 OR email = $1",
    )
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

    // Checking the password if the user exists
    if let Some(user) = user {
        if let Ok(parsed_hash) = PasswordHash::new(&user.password_hash) {
            if Argon2::default()
                .verify_password(request.password.as_bytes(), &parsed_hash)
                .is_ok()
            {
                // generation of a random token
                let session_token = Uuid::new_v4().to_string();

                // adding this session to the database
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

                /* 
                 * creation of the cookie linked to the token 
                 * and then returned in the CookieJar of the browser
                 * Cookie (clé=valeur)
                 * /!\ A cookie must always be "session_id"=.. for the browser
                 */
                let cookie = Cookie::build(("session_id", session_token))
                    .path("/")
                    .http_only(true)
                    .same_site(SameSite::Lax);

                // If OK: feedback that everything is good at the frontend + cookie
                return Ok((jar.add(cookie), StatusCode::OK));
            }
        }
    }

    // Otherwise: return an error to the frontend
    Err((
        StatusCode::BAD_REQUEST,
        Json(ErrorResponse {
            error: String::from("Identifiants incorrects"),
        }),
    ))
}

pub async fn logout(
    State(pool): State<PgPool>,
    jar: CookieJar,
)   -> Result<(CookieJar, StatusCode), StatusCode>
{
    let cookie = jar.get("session_id").ok_or(StatusCode::UNAUTHORIZED)?;

    sqlx::query("DELETE FROM sessions WHERE token = $1")
        .bind(&cookie.value())
        .execute(&pool)
        .await
        .map_err(|_| StatusCode::UNAUTHORIZED)?;
        
    Ok((jar.remove(Cookie::from("session_id")), StatusCode::OK))
}

/*
 * Function that checks cookies (from the CookieJar) with those from the database
 * then return the user's struct (he's connected)
 * otherwise send StatusCode::UNAUTHORIZED (if he's not connected yet)
 */
pub async fn me(
    State(pool): State<PgPool>,
    jar: CookieJar,
) -> Result<(StatusCode, Json<User>), StatusCode> {
    /*
     * Checks whether a cookie exists for the user (if it is logged in)
     * ok_or() transforms a None into an Err()
     */
    let cookie = jar.get("session_id").ok_or(StatusCode::UNAUTHORIZED)?;

    let user = sqlx::query_as::<_, User>(
        "SELECT u.id, u.username, u.email, u.password_hash
        FROM users u
        INNER JOIN sessions s ON s.user_id = u.id
        WHERE s.token = $1 AND s.expires_at > NOW()",
    )
    .bind(&cookie.value())
    .fetch_optional(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    match user {
        Some(user) => return Ok((StatusCode::OK, Json(user))),
        None => Err(StatusCode::UNAUTHORIZED),
    }
}

// not used yet
pub async fn list_users(State(pool): State<PgPool>) -> Result<Json<Vec<User>>, StatusCode> {
    sqlx::query_as::<_, User>("SELECT id, username, email, password_hash FROM users")
        .fetch_all(&pool)
        .await
        .map(Json)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
NOW}
