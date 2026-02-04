mod auth;
mod routes;
mod setup;
mod types;
use axum::{
    Extension, Json, Router,
    routing::{get, post},
};
use tokio::net::TcpListener;

use crate::{
    routes::{AppState, router},
    setup::{Db, Env},
};

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    let env = Env::init();

    println!("Initializing db");
    let db = Db::new(&env).await.expect("Failed to initialize DB");

    let config = AppState {
        db: db.pool.clone(),
        env,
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
