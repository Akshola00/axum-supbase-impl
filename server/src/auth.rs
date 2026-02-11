use crate::routes::AppState;
use base64::{engine::general_purpose::STANDARD, Engine};

use axum::{
    extract::{Request, State},
    http::{HeaderMap, StatusCode},
    middleware::Next,
    response::Response,
};

use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: String,
    pub email: Option<String>,
    pub exp: usize,
    pub iat: usize,
    pub role: Option<String>,
}

pub async fn auth_middleware(
    State(state): State<AppState>,
    headers: HeaderMap,
    mut request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    let auth_header = headers
        .get("Authorization")
        .and_then(|h| h.to_str().ok())
        .ok_or(StatusCode::UNAUTHORIZED)?;

    let token = auth_header
        .strip_prefix("Bearer ")
        .ok_or(StatusCode::UNAUTHORIZED)?;

    println!("Received token: {} from auth header {}", token, auth_header);
    println!("JWT Secret: {}", state.env.jwt_secret);

    let claims = verify_supabase_token(token, &state.env.jwt_secret)
        .await
        .map_err(|_| StatusCode::UNAUTHORIZED)?;

    // Add claims to request extensions for use in handlers
    request.extensions_mut().insert(claims);

    Ok(next.run(request).await)
}

async fn verify_supabase_token(
    token: &str,
    jwt_secret: &str,
) -> Result<Claims, jsonwebtoken::errors::Error> {
    let mut validation = Validation::new(Algorithm::HS256);
    validation.validate_exp = true;

    // Supabase secret is base64 encoded, decode it first
    let secret_bytes = STANDARD
        .decode(jwt_secret)
        .unwrap_or_else(|e|  {
            println!("Failed to decode JWT secret: {} \n original secret key = {}", e, jwt_secret);
            jwt_secret.as_bytes().to_vec()
        }); // fallback to raw if decode fails

    let token_data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(&secret_bytes),
        &validation,
    )
    .map_err(|e| {
        println!("Token verification error: {}", e);
        e
    })?;

    Ok(token_data.claims)
}
