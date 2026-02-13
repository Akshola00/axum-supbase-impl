use core::str;

use crate::auth::Claims;
use crate::auth::auth_middleware;
use crate::jwt::JwksCache;
use crate::setup::ApiDoc;
use crate::setup::Env;
use crate::types::GetProfileResponse;
use axum::extract::{Path, State};
use axum::http;

use axum::middleware;
use axum::middleware::from_fn_with_state;
use axum::{Extension, Json};
use axum::{Router, http::StatusCode};
use sqlx::PgPool;
use sqlx::types::Uuid;
use utoipa::OpenApi;
use utoipa_axum::{router::OpenApiRouter, routes};
use utoipa_scalar::{Scalar, Servable};

use tower_http::cors::{Any, CorsLayer};
use hyper::header::HeaderValue;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub env: Env,
    pub jwks_cache: JwksCache,
        pub supabase_url: String,

        pub supabase_anon_key: String,


}

pub fn router(state: AppState) -> Router {
    let cors = CorsLayer::new()
    .allow_origin([
        "https://usestudly.com".parse::<HeaderValue>().unwrap(),
        "https://www.usestudly.com".parse::<HeaderValue>().unwrap(),
        "http://localhost:5173".parse::<HeaderValue>().unwrap(),
        "http://127.0.0.1:5173".parse::<HeaderValue>().unwrap(),
        "https://studly-test.vercel.app".parse::<HeaderValue>().unwrap(),
        "http://localhost:3000".parse::<HeaderValue>().unwrap(),
    ])
    .allow_methods([
        http::Method::GET,
        http::Method::POST,
        http::Method::PUT,
        http::Method::DELETE,
        http::Method::OPTIONS,
    ])
    .allow_headers([http::header::AUTHORIZATION, http::header::CONTENT_TYPE])
    .allow_credentials(true);


    let (router, api) = OpenApiRouter::with_openapi(ApiDoc::openapi())
        .routes(routes!(health_check))
        .routes(routes!(get_current_profile))
        .routes(routes!(get_open_profile))
        .with_state(state.clone())
        .layer(from_fn_with_state(state.clone(), auth_middleware))
        .fallback(|| async { (StatusCode::UNAUTHORIZED, "UNAUTHORIZED ORIGIN") })
        .layer(cors)
        .split_for_parts();

    let router = router.merge(Scalar::with_url("/scalar", api));

    router
}

#[utoipa::path(
    get,
    path = "/health",
    responses(
        (status = 200, description = "Health check endpoint")
    )
)]
async fn health_check() -> &'static str {
    println!("Health check endpoint called");
    return "This is public!";
}

#[axum::debug_handler]
#[utoipa::path(
    get,
    path = "/profile/current",
    responses(
        (status = 200, description = "Get current user's profile", body = String),
        (status = 401, description = "Unauthorized")
    ),
    security(
        ("bearer_auth" = [])
    )
)]
async fn get_current_profile(
    State(state): State<AppState>,
    Extension(user): Extension<Claims>,
) -> Result<Json<GetProfileResponse>, StatusCode> {
    println!("calling this function");
    let id = Uuid::from_slice(user.sub.as_bytes()).unwrap();
    println!("claims: {:?}", user);
    
    let profile_details = sqlx::query_as!(
        GetProfileResponse,
        "SELECT id::text, email, name FROM profiles WHERE id = $1",
        id
    )
    .fetch_one(&state.db)
    .await
    .map_err(|e| {
        println!("Error fetching profile details: {}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    println!("profile_details: {:?}", profile_details);
    Ok(Json(profile_details))
}

#[utoipa::path(
    get,
    path = "/profile/open/{about}",
    responses(
        (status = 200, description = "Get open profile", body = String)
    )
)]
async fn get_open_profile(
    State(state): State<AppState>,
    Path(about): Path<String>,
    Extension(user): Extension<Claims>,
) -> Result<String, StatusCode> {
    // In a real implementation, you would extract the user information from the request context
    // and fetch the profile from the database. Here we just return a dummy profile.
    Ok("This is an open profile".to_string())
}

// #[utoipa::path(
//     get,
//     path = "/abvout/{about}",
//     responses(
//         (status = 200, description = "Get open profile", body = String)
//     )
// )]
// async fn get_about(
//     State(state): State<AppState>,
//     Path(about): Path<String>,
//     Extension(user): Extension<Claims>,
// ) -> Result<String, StatusCode> {
//     // In a real implementation, you would extract the user information from the request context
//     // and fetch the profile from the database. Here we just return a dummy profile.
//     Ok("This is an open profile".to_string())
// }
