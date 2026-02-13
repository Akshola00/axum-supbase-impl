use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::auth::Claims;

// JWKS response structure from Supabase
#[derive(Debug, Deserialize)]
struct JwksResponse {
    keys: Vec<Jwk>,
}

#[derive(Debug, Deserialize, Clone)]
struct Jwk {
    kid: String,
    alg: String,
    // EC key fields
    crv: Option<String>,
    x: Option<String>,
    y: Option<String>,
}

// Cache the JWKS so you're not fetching on every request
#[derive(Clone)]
pub struct JwksCache {
    keys: Arc<RwLock<Option<JwksResponse>>>,
    supabase_url: String,
}

impl JwksCache {
    pub fn new(supabase_url: String) -> Self {
        Self {
            keys: Arc::new(RwLock::new(None)),
            supabase_url,
        }
    }

    pub async fn get_keys(&self) -> Result<JwksResponse, reqwest::Error> {
        // Fetch fresh keys from Supabase JWKS endpoint
        let jwks_url = format!(
            "{}/auth/v1/.well-known/jwks.json",
            self.supabase_url
        );

        let response = reqwest::get(&jwks_url)
            .await?
            .json::<JwksResponse>()
            .await?;

        Ok(response)
    }
}
pub async fn verify_supabase_token(
    token: &str,
    supabase_url: &str,
    supabase_anon_key: &str,
) -> Result<Claims, Box<dyn std::error::Error>> {
    let client = reqwest::Client::new();

    // Ask Supabase's Auth server directly if the token is valid
    let response = client
        .get(format!("{}/auth/v1/user", supabase_url))
        .header("apikey", supabase_anon_key)
        .header("Authorization", format!("Bearer {}", token))
        .send()
        .await?;
    
    let status = &response.status();
    let body = &response.text().await?;
    println!("Supabase response status: {}", status);
    println!("Supabase response body: {}", body);
    
    if !status.is_success() {
        return Err("Invalid token".into());
    }

    // Parse the user response into claims
    // let user: serde_json::Value = response.json().await?;

    // let claims = Claims {
    //     sub: user["id"].as_str().ok_or("Missing id")?.to_string(),
    //     email: user["email"].as_str().map(|s| s.to_string()),
    //     exp: 0, // already validated by Supabase server
    //     iat: 0,
    //     role: user["role"].as_str().map(|s| s.to_string()),
    // };

    // Ok(claims)
    todo!()
}

fn try_decode_with_jwk(token: &str, jwk: &Jwk) -> Result<Claims, Box<dyn std::error::Error>> {
    let decoding_key = DecodingKey::from_ec_components(
        jwk.x.as_deref().ok_or("Missing x component")?,
        jwk.y.as_deref().ok_or("Missing y component")?,
    )?;

    let mut validation = Validation::new(Algorithm::ES256);
    validation.validate_exp = true;
    validation.validate_aud = false;

    let token_data = decode::<Claims>(token, &decoding_key, &validation)?;
    Ok(token_data.claims)
}