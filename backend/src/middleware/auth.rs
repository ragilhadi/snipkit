use axum::{
    async_trait,
    extract::{FromRequestParts, State},
    http::{request::Parts, StatusCode},
    RequestPartsExt,
};
use uuid::Uuid;

use crate::{error::AppError, models::ApiKey, AppState};

#[derive(Debug, Clone)]
pub struct AuthenticatedUser {
    pub user_id: Uuid,
    pub api_key_id: Uuid,
}

#[async_trait]
impl FromRequestParts<AppState> for AuthenticatedUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        // Extract Authorization header
        let auth_header = parts
            .headers
            .get("Authorization")
            .and_then(|h| h.to_str().ok())
            .ok_or_else(|| AppError::Unauthorized("Missing authorization header".to_string()))?;

        // Parse Bearer token
        let api_key = auth_header
            .strip_prefix("Bearer ")
            .ok_or_else(|| AppError::Unauthorized("Invalid authorization format".to_string()))?;

        // Hash the API key
        let key_hash = bcrypt::hash(api_key, bcrypt::DEFAULT_COST)
            .map_err(|_| AppError::InternalError)?;

        // Look up API key in database
        let api_key_record = sqlx::query_as::<_, ApiKey>(
            "SELECT * FROM api_keys WHERE key_hash = $1 AND is_active = true"
        )
        .bind(&key_hash)
        .fetch_optional(&state.db)
        .await
        .map_err(|_| AppError::Unauthorized("Invalid API key".to_string()))?
        .ok_or_else(|| AppError::Unauthorized("Invalid API key".to_string()))?;

        // Update last_used_at
        let _ = sqlx::query(
            "UPDATE api_keys SET last_used_at = NOW() WHERE id = $1"
        )
        .bind(api_key_record.id)
        .execute(&state.db)
        .await;

        Ok(AuthenticatedUser {
            user_id: api_key_record.user_id,
            api_key_id: api_key_record.id,
        })
    }
}
