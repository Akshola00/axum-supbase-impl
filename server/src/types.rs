use serde::Serialize;
use sqlx::prelude::FromRow;
use utoipa::ToSchema;

// profile
#[derive(Debug, Clone, ToSchema, FromRow, Serialize)]
pub struct GetProfileResponse {
    pub id: Option<String>,
    pub email: Option<String>,
    pub name: Option<String>,
}
