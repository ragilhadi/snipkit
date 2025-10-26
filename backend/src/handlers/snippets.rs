use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use chrono::{Duration, Utc};
use validator::Validate;

use crate::{
    error::{AppError, Result},
    models::{CreateSnippetRequest, Snippet, SnippetListItem, SnippetResponse},
    utils::generate_snippet_id,
    AppState, AuthenticatedUser,
};

pub async fn create_snippet(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
    Json(payload): Json<CreateSnippetRequest>,
) -> Result<(StatusCode, Json<SnippetResponse>)> {
    // Validate input
    payload.validate()
        .map_err(|e| AppError::ValidationError(e.to_string()))?;

    // Check snippet size
    if payload.code.len() > state.config.max_snippet_size {
        return Err(AppError::BadRequest(
            format!("Snippet too large. Max size: {} bytes", state.config.max_snippet_size)
        ));
    }

    // Generate unique ID
    let id = generate_snippet_id();
    
    // Calculate metadata
    let line_count = payload.code.lines().count() as i32;
    let file_size = payload.code.len() as i32;
    let is_public = payload.is_public.unwrap_or(true);
    
    // Calculate expiration
    let expires_at = payload.expires_in_hours.map(|hours| {
        Utc::now() + Duration::hours(hours)
    });

    // Insert into database
    let snippet = sqlx::query_as::<_, Snippet>(
        r#"
        INSERT INTO snippets (
            id, user_id, api_key_id, title, code, language,
            is_public, expires_at, line_count, file_size
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
        RETURNING *
        "#,
    )
    .bind(&id)
    .bind(auth.user_id)
    .bind(auth.api_key_id)
    .bind(&payload.title)
    .bind(&payload.code)
    .bind(&payload.language)
    .bind(is_public)
    .bind(expires_at)
    .bind(line_count)
    .bind(file_size)
    .fetch_one(&state.db)
    .await?;

    Ok((StatusCode::CREATED, Json(snippet.into())))
}

pub async fn get_snippet(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<SnippetResponse>> {
    // Fetch snippet
    let snippet = sqlx::query_as::<_, Snippet>(
        "SELECT * FROM snippets WHERE id = $1"
    )
    .bind(&id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Snippet not found".to_string()))?;

    // Check if expired
    if let Some(expires_at) = snippet.expires_at {
        if expires_at < Utc::now() {
            return Err(AppError::NotFound("Snippet has expired".to_string()));
        }
    }

    // Increment view count
    sqlx::query("UPDATE snippets SET view_count = view_count + 1 WHERE id = $1")
        .bind(&id)
        .execute(&state.db)
        .await?;

    Ok(Json(snippet.into()))
}

pub async fn get_snippet_raw(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<String> {
    let snippet = sqlx::query_as::<_, Snippet>(
        "SELECT * FROM snippets WHERE id = $1"
    )
    .bind(&id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Snippet not found".to_string()))?;

    // Check if expired
    if let Some(expires_at) = snippet.expires_at {
        if expires_at < Utc::now() {
            return Err(AppError::NotFound("Snippet has expired".to_string()));
        }
    }

    Ok(snippet.code)
}

pub async fn list_user_snippets(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
) -> Result<Json<Vec<SnippetListItem>>> {
    let snippets = sqlx::query_as::<_, SnippetListItem>(
        r#"
        SELECT id, title, language, is_public, view_count, created_at, line_count
        FROM snippets
        WHERE user_id = $1
        ORDER BY created_at DESC
        LIMIT 100
        "#
    )
    .bind(auth.user_id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(snippets))
}

pub async fn delete_snippet(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
    Path(id): Path<String>,
) -> Result<StatusCode> {
    let result = sqlx::query(
        "DELETE FROM snippets WHERE id = $1 AND user_id = $2"
    )
    .bind(&id)
    .bind(auth.user_id)
    .execute(&state.db)
    .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Snippet not found or unauthorized".to_string()));
    }

    Ok(StatusCode::NO_CONTENT)
}
