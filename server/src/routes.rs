use core::str;

use sqlx::PgPool;

pub struct Appstate {
    pub db: PgPool,
    pub env: Env
}

pub struct Env {
    pub jwt_secret: String,
}