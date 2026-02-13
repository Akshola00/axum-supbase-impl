mod auth;
mod routes;
mod setup;
mod types;
mod jwt;
use axum::{
    Extension, Json, Router,
    routing::{get, post},
};
use tokio::net::TcpListener;

use crate::{
    jwt::JwksCache, routes::{AppState, router}, setup::{Db, Env}
};

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    let env = Env::init();

    println!("Initializing db");
    let db = Db::new(&env).await.expect("Failed to initialize DB");

        let supabase_url = std::env::var("SUPABASE_URL")
        .expect("SUPABASE_URL must be set");
    let config = AppState {
        db: db.pool.clone(),
        env,
                jwks_cache: JwksCache::new(supabase_url),
    supabase_url: std::env::var("SUPABASE_URL").expect("SUPABASE_URL must be set"),
    supabase_anon_key: std::env::var("SUPABASE_ANON_KEY").expect("SUPABASE_ANON_KEY must be set"),

    };

    println!("Running Migrations");
    db.run_migrations().await;

    let listener = TcpListener::bind("0.0.0.0:8080").await.unwrap();
    println!("listening on {}", listener.local_addr().unwrap());

    let router = router(config);

    axum::serve(listener, router)
        .await
        .expect("Failed to start server")
}
