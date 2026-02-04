use serde::Serialize;
use sqlx::prelude::FromRow;
use utoipa::ToSchema;

// profile
#[derive(Debug, Clone, ToSchema, FromRow, Serialize)]
pub struct GetProfileResponse {
    pub id: String,
    pub email: String,
    pub name: Option<String>,
}
