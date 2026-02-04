use core::str;

use crate::auth::Claims;
use crate::setup::ApiDoc;
use crate::setup::Env;
use crate::types::GetProfileResponse;
use axum::extract::{Path, State};
use axum::{Extension, Json};
use axum::{Router, http::StatusCode};
use sqlx::PgPool;
use sqlx::types::Uuid;
use utoipa::OpenApi;
use utoipa_axum::{router::OpenApiRouter, routes};
use utoipa_scalar::{Scalar, Servable};

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub env: Env,
}

pub fn router(state: AppState) -> Router {
    let (router, api) = OpenApiRouter::with_openapi(ApiDoc::openapi())
        .routes(routes!(health_check))
        .routes(routes!(get_current_profile))
        .routes(routes!(get_open_profile))
        .with_state(state)
        .fallback(|| async { (StatusCode::UNAUTHORIZED, "UNAUTHORIZED ORIGIN") })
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
    "This is public!"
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
    let id = Uuid::from_slice(user.sub.as_bytes()).unwrap();
    
    let profile_details = sqlx::query_as!(
        GetProfileResponse,
        "SELECT id::text, email, name FROM profiles WHERE id = $1",
        id
    )
    .fetch_one(&state.db)
    .await
    .map_err(|e| {
        eprintln!("Error fetching profile details: {}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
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
