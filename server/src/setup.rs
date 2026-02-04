use sqlx::{PgPool, postgres::PgPoolOptions};
use std::time::Duration;
use utoipa::{
    Modify, OpenApi,
    openapi::{
        self,
        security::{Http, HttpAuthScheme, SecurityScheme},
    },
};

#[derive(OpenApi)]
#[openapi(
    modifiers(&SecurityAddon),
        security(("BearerAuth" = [])),
    components(
    )
)]
pub struct ApiDoc;

pub struct SecurityAddon;

impl Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        if let Some(components) = openapi.components.as_mut() {
            components.add_security_scheme(
                "BearerAuth",
                SecurityScheme::Http(
                    Http::builder()
                        .scheme(HttpAuthScheme::Bearer)
                        .bearer_format("JWT")
                        .build(),
                ),
            )
        }
    }
}

#[derive(Clone)]
pub struct Db {
    pub pool: PgPool,
}

impl Db {
    pub async fn new(env: &Env) -> Result<Self, String> {
        let db_connection_str = env.database_url.clone();

        if db_connection_str.trim().is_empty() {
            return Err("DATABASE_URL is empty".to_string());
        }

        let pool = PgPoolOptions::new()
            .max_connections(10)
            .acquire_timeout(Duration::from_secs(10))
            .connect(&db_connection_str)
            .await
            .map_err(|e| format!("can't connect to database: {}", e))?;

        Ok(Self { pool })
    }

    pub async fn run_migrations(&self) -> Result<(), String> {
        sqlx::migrate!("./migrations")
            .run(&self.pool)
            .await
            .map_err(|e| format!("could not run migrations {} ", e))?;
        Ok(())
    }
}

#[derive(Clone)]
pub struct Env {
    pub jwt_secret: String,
    pub database_url: String,
}

impl Env {
    pub fn init() -> Env {
        let database_url = std::env::var("DATABASE_URL").expect("Database url must be set");
        let jwt_secret = std::env::var("JWT_SECRET").expect("JWT_SECRET must be set");

        Env {
            database_url,
            jwt_secret,
        }
    }
}
