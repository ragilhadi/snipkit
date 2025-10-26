use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Snippet {
    pub id: String,
    pub user_id: Uuid,
    pub api_key_id: Uuid,
    pub title: Option<String>,
    pub code: String,
    pub language: String,
    pub is_public: bool,
    pub password_hash: Option<String>,
    pub expires_at: Option<DateTime<Utc>>,
    pub view_count: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub file_size: Option<i32>,
    pub line_count: Option<i32>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct CreateSnippetRequest {
    pub title: Option<String>,
    #[validate(length(min = 1, max = 1048576, message = "Code must be between 1 and 1MB"))]
    pub code: String,
    #[validate(length(min = 1, max = 50))]
    pub language: String,
    pub is_public: Option<bool>,
    pub expires_in_hours: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct SnippetResponse {
    pub id: String,
    pub title: Option<String>,
    pub code: String,
    pub language: String,
    pub is_public: bool,
    pub view_count: i32,
    pub created_at: DateTime<Utc>,
    pub expires_at: Option<DateTime<Utc>>,
    pub line_count: Option<i32>,
}

impl From<Snippet> for SnippetResponse {
    fn from(snippet: Snippet) -> Self {
        SnippetResponse {
            id: snippet.id,
            title: snippet.title,
            code: snippet.code,
            language: snippet.language,
            is_public: snippet.is_public,
            view_count: snippet.view_count,
            created_at: snippet.created_at,
            expires_at: snippet.expires_at,
            line_count: snippet.line_count,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct SnippetListItem {
    pub id: String,
    pub title: Option<String>,
    pub language: String,
    pub is_public: bool,
    pub view_count: i32,
    pub created_at: DateTime<Utc>,
    pub line_count: Option<i32>,
}
