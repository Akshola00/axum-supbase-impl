mod auth;
mod routes;
use axum::{
    routing::{get, post},
    Router,
    Extension,
    Json,
};

use crate::auth::Claims;

async fn public_handler() -> &'static str {
    "This is public!"
}

async fn protected_handler(Extension(claims): Extension<Claims>) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "message": "This is protected!",
        "user_id": claims.sub,
        "email": claims.email,
    }))
}

#[tokio::main]
async fn main() {
    let state = AppState {
        jwt_secret: std::env::var("SUPABASE_JWT_SECRET").expect("SUPABASE_JWT_SECRET must be set"),
    };

    let app = Router::new()
        .route("/public", get(public_handler))
        .route("/protected", get(protected_handler))
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            auth_middleware,
        ))
        .route("/health", get(|| async { "OK" })) // outside protected routes
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}