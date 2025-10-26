# Error Handling - Deep Dive

## Overview

Rust's error handling is explicit and type-safe. This guide explains how errors flow through our application and convert to HTTP responses.

## The Error Type (error.rs)

### AppError Enum

```rust
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
    
    #[error("Not found: {0}")]
    NotFound(String),
    
    #[error("Unauthorized: {0}")]
    Unauthorized(String),
    
    #[error("Bad request: {0}")]
    BadRequest(String),
    
    #[error("Rate limit exceeded")]
    RateLimitExceeded,
    
    #[error("Internal server error")]
    InternalError,
    
    #[error("Validation error: {0}")]
    ValidationError(String),
}
```

### Understanding Enums

**What is an enum:**
- Type that can be one of several variants
- Each variant can hold different data
- Like a union in C, but type-safe

**Example:**
```rust
let error1 = AppError::NotFound("Snippet not found".to_string());
let error2 = AppError::RateLimitExceeded;
let error3 = AppError::Database(sqlx_error);
```

### thiserror Derive Macro

**`#[derive(thiserror::Error)]`**
- Automatically implements `std::error::Error` trait
- Provides `Display` implementation
- Reduces boilerplate

**`#[error("...")]` attribute:**
- Defines error message format
- `{0}` - First field of variant
- Used when printing error

**Example:**
```rust
let err = AppError::NotFound("Snippet abc123".to_string());
println!("{}", err); // "Not found: Snippet abc123"
```

### Automatic Conversion with #[from]

```rust
#[error("Database error: {0}")]
Database(#[from] sqlx::Error),
```

**What `#[from]` does:**
- Implements `From<sqlx::Error> for AppError`
- Allows automatic conversion with `?`

**Without #[from]:**
```rust
let result = sqlx::query(...).await;
let row = match result {
    Ok(r) => r,
    Err(e) => return Err(AppError::Database(e)),
};
```

**With #[from]:**
```rust
let row = sqlx::query(...).await?;
// Automatically converts sqlx::Error to AppError::Database
```

### Variant Types

#### 1. Variants with Data

```rust
NotFound(String)
Unauthorized(String)
BadRequest(String)
ValidationError(String)
```

**Usage:**
```rust
return Err(AppError::NotFound("Snippet not found".to_string()));
```

**Why String:**
- Custom error messages
- Context-specific details
- Helps debugging

#### 2. Variants without Data

```rust
RateLimitExceeded
InternalError
```

**Usage:**
```rust
return Err(AppError::RateLimitExceeded);
```

**Why no data:**
- Message is always the same
- No additional context needed
- Simpler

#### 3. Variants with Wrapped Errors

```rust
Database(#[from] sqlx::Error)
```

**Usage:**
```rust
// Automatic with ?
let row = sqlx::query(...).await?;

// Manual
return Err(AppError::Database(sqlx_error));
```

**Why wrap:**
- Preserve original error
- Can inspect details if needed
- Automatic conversion

## Converting Errors to HTTP Responses

### IntoResponse Trait

```rust
impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, error_message) = match self {
            AppError::Database(ref e) => {
                tracing::error!("Database error: {:?}", e);
                (StatusCode::INTERNAL_SERVER_ERROR, "Database error".to_string())
            }
            AppError::NotFound(msg) => (StatusCode::NOT_FOUND, msg),
            AppError::Unauthorized(msg) => (StatusCode::UNAUTHORIZED, msg),
            AppError::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg),
            AppError::RateLimitExceeded => (StatusCode::TOO_MANY_REQUESTS, "Rate limit exceeded".to_string()),
            AppError::InternalError => (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error".to_string()),
            AppError::ValidationError(msg) => (StatusCode::BAD_REQUEST, msg),
        };

        let body = Json(json!({
            "error": error_message,
        }));

        (status, body).into_response()
    }
}
```

### Breaking Down the Implementation

#### 1. Match on Error Type

```rust
match self {
    AppError::Database(ref e) => { /* ... */ }
    AppError::NotFound(msg) => { /* ... */ }
    // ...
}
```

**Pattern matching:**
- Checks which variant
- Extracts data from variant
- Handles each case differently

**`ref e` vs `e`:**
```rust
AppError::Database(ref e) // Borrow the error
AppError::NotFound(msg)   // Take ownership of String
```

**Why `ref`:**
- Need to log the error
- But also need to move `self` later
- `ref` borrows instead of moving

#### 2. Map to Status Code

```rust
AppError::NotFound(msg) => (StatusCode::NOT_FOUND, msg)
```

**Status code mapping:**
- `NotFound` → 404
- `Unauthorized` → 401
- `BadRequest` → 400
- `ValidationError` → 400
- `RateLimitExceeded` → 429
- `Database` → 500
- `InternalError` → 500

**Why these codes:**
- RESTful conventions
- Client can handle appropriately
- Standard HTTP semantics

#### 3. Hide Sensitive Information

```rust
AppError::Database(ref e) => {
    tracing::error!("Database error: {:?}", e);
    (StatusCode::INTERNAL_SERVER_ERROR, "Database error".to_string())
}
```

**Security practice:**
- Log full error server-side
- Return generic message to client
- Don't expose:
  - Database structure
  - SQL queries
  - Internal paths
  - Stack traces

**Example:**
```rust
// Logged server-side:
// "Database error: connection refused to localhost:5432"

// Sent to client:
// {"error": "Database error"}
```

#### 4. Create JSON Response

```rust
let body = Json(json!({
    "error": error_message,
}));
```

**`json!` macro:**
- From serde_json
- Creates JSON value
- Type-safe

**Response format:**
```json
{
  "error": "Snippet not found"
}
```

**Why this format:**
- Consistent structure
- Easy to parse
- Could extend with error codes:
```json
{
  "error": "Snippet not found",
  "code": "SNIPPET_NOT_FOUND"
}
```

#### 5. Convert to Response

```rust
(status, body).into_response()
```

**Tuple to Response:**
- Axum implements `IntoResponse` for `(StatusCode, Json<T>)`
- Automatically sets status code
- Serializes JSON body
- Sets Content-Type header

## The Result Type Alias

```rust
pub type Result<T> = std::result::Result<T, AppError>;
```

### Why Type Alias

**Without alias:**
```rust
fn handler() -> std::result::Result<Json<Response>, AppError> {
    // ...
}
```

**With alias:**
```rust
fn handler() -> Result<Json<Response>> {
    // ...
}
```

**Benefits:**
- Less typing
- Consistent error type
- Easy to change later

### How It Works

```rust
// These are equivalent:
Result<T>
std::result::Result<T, AppError>
```

**Generic T:**
- Can be any type
- `Result<String>` → `Result<String, AppError>`
- `Result<Json<Snippet>>` → `Result<Json<Snippet>, AppError>`

## Error Flow Examples

### Example 1: Database Error

```rust
pub async fn get_snippet(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<SnippetResponse>> {
    let snippet = sqlx::query_as::<_, Snippet>(
        "SELECT * FROM snippets WHERE id = $1"
    )
    .bind(&id)
    .fetch_one(&state.db)
    .await?;  // ← Error happens here
    
    Ok(Json(snippet.into()))
}
```

**Flow:**
1. Database query fails (connection error)
2. Returns `Err(sqlx::Error)`
3. `?` operator converts to `AppError::Database` (via `#[from]`)
4. Function returns `Err(AppError::Database(...))`
5. Axum calls `into_response()`
6. Returns 500 with `{"error": "Database error"}`

### Example 2: Not Found

```rust
pub async fn get_snippet(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<SnippetResponse>> {
    let snippet = sqlx::query_as::<_, Snippet>(
        "SELECT * FROM snippets WHERE id = $1"
    )
    .bind(&id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("Snippet not found".to_string()))?;  // ← Error here
    
    Ok(Json(snippet.into()))
}
```

**Flow:**
1. Query succeeds but returns `None`
2. `.ok_or_else()` converts to `Err(AppError::NotFound(...))`
3. `?` propagates error
4. Function returns `Err(AppError::NotFound(...))`
5. Axum calls `into_response()`
6. Returns 404 with `{"error": "Snippet not found"}`

### Example 3: Validation Error

```rust
pub async fn create_snippet(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
    Json(payload): Json<CreateSnippetRequest>,
) -> Result<(StatusCode, Json<SnippetResponse>)> {
    payload.validate()
        .map_err(|e| AppError::ValidationError(e.to_string()))?;  // ← Error here
    
    // ...
}
```

**Flow:**
1. Validation fails
2. Returns `Err(validator::ValidationErrors)`
3. `.map_err()` converts to `AppError::ValidationError`
4. `?` propagates error
5. Function returns `Err(AppError::ValidationError(...))`
6. Axum calls `into_response()`
7. Returns 400 with `{"error": "Code must be between 1 and 1MB"}`

### Example 4: Manual Error

```rust
pub async fn create_snippet(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
    Json(payload): Json<CreateSnippetRequest>,
) -> Result<(StatusCode, Json<SnippetResponse>)> {
    if payload.code.len() > state.config.max_snippet_size {
        return Err(AppError::BadRequest(
            format!("Snippet too large. Max size: {} bytes", state.config.max_snippet_size)
        ));  // ← Manual error
    }
    
    // ...
}
```

**Flow:**
1. Check fails
2. Manually create `AppError::BadRequest`
3. Return early with `Err(...)`
4. Axum calls `into_response()`
5. Returns 400 with custom message

## The ? Operator

### What It Does

```rust
let value = operation()?;
```

**Expands to:**
```rust
let value = match operation() {
    Ok(v) => v,
    Err(e) => return Err(e.into()),
};
```

**Key points:**
- Returns early if error
- Unwraps Ok value
- Converts error type (if `From` implemented)

### Chaining Operations

```rust
let snippet = sqlx::query_as::<_, Snippet>("...")
    .bind(&id)
    .fetch_optional(&db)
    .await?                    // Propagate DB error
    .ok_or_else(|| AppError::NotFound("..."))?;  // Propagate NotFound
```

**Each `?`:**
- Checks for error
- Returns if error
- Continues if ok

### When Not to Use ?

**Don't use when:**
- Need to log error
- Need to convert error
- Need to add context

**Example:**
```rust
// Bad: Loses context
let data = parse_json(input)?;

// Good: Adds context
let data = parse_json(input)
    .map_err(|e| AppError::BadRequest(format!("Invalid JSON: {}", e)))?;
```

## Error Conversion Patterns

### Pattern 1: map_err

```rust
operation()
    .map_err(|e| AppError::BadRequest(e.to_string()))?
```

**When to use:**
- Convert one error type to another
- Add context to error
- Wrap external errors

### Pattern 2: ok_or_else

```rust
option
    .ok_or_else(|| AppError::NotFound("Not found".to_string()))?
```

**When to use:**
- Convert `Option` to `Result`
- Lazy error creation (closure)

### Pattern 3: Automatic with #[from]

```rust
let row = sqlx::query(...).await?;
```

**When to use:**
- Common error types
- No additional context needed
- Clean code

### Pattern 4: Manual Return

```rust
if condition {
    return Err(AppError::BadRequest("...".to_string()));
}
```

**When to use:**
- Custom validation
- Business logic errors
- Clear error messages

## Best Practices

### 1. Specific Error Messages

```rust
// Good
AppError::NotFound(format!("Snippet {} not found", id))

// Bad
AppError::NotFound("Not found".to_string())
```

### 2. Don't Expose Internals

```rust
// Good
AppError::InternalError

// Bad
AppError::InternalError(format!("Failed to connect to DB at {}", db_url))
```

### 3. Log Detailed Errors

```rust
AppError::Database(ref e) => {
    tracing::error!("Database error: {:?}", e);  // Log details
    (StatusCode::INTERNAL_SERVER_ERROR, "Database error".to_string())  // Generic message
}
```

### 4. Use Appropriate Status Codes

```rust
// 400 - Client error (bad input)
AppError::BadRequest("Invalid format")

// 401 - Authentication required
AppError::Unauthorized("Invalid API key")

// 404 - Resource not found
AppError::NotFound("Snippet not found")

// 500 - Server error
AppError::InternalError
```

### 5. Consistent Error Format

```json
{
  "error": "Error message"
}
```

**Could extend:**
```json
{
  "error": "Snippet not found",
  "code": "SNIPPET_NOT_FOUND",
  "details": {
    "snippet_id": "abc123"
  }
}
```

## Testing Error Handling

### Unit Test Example

```rust
#[tokio::test]
async fn test_get_nonexistent_snippet() {
    let state = setup_test_state().await;
    
    let result = get_snippet(
        State(state),
        Path("nonexistent".to_string())
    ).await;
    
    assert!(matches!(result, Err(AppError::NotFound(_))));
}
```

### Integration Test Example

```rust
#[tokio::test]
async fn test_unauthorized_request() {
    let response = client
        .post("/api/snippets")
        .json(&snippet_data)
        .send()
        .await?;
    
    assert_eq!(response.status(), 401);
    
    let body: serde_json::Value = response.json().await?;
    assert!(body["error"].as_str().unwrap().contains("authorization"));
}
```

## Common Pitfalls

### Pitfall 1: Swallowing Errors

```rust
// Bad: Error is lost
let _ = update_last_used(key_id).await;

// Good: Log if important
if let Err(e) = update_last_used(key_id).await {
    tracing::warn!("Failed to update last_used: {}", e);
}
```

### Pitfall 2: Exposing Sensitive Info

```rust
// Bad: Exposes database details
AppError::Database(e) => (500, e.to_string())

// Good: Generic message
AppError::Database(ref e) => {
    tracing::error!("DB error: {:?}", e);
    (500, "Database error".to_string())
}
```

### Pitfall 3: Wrong Status Code

```rust
// Bad: 500 for client error
if invalid_input {
    return Err(AppError::InternalError);
}

// Good: 400 for client error
if invalid_input {
    return Err(AppError::BadRequest("Invalid input".to_string()));
}
```

## Key Takeaways

1. **Explicit error handling** - No exceptions, all errors in type signature
2. **? operator** - Clean error propagation
3. **Type safety** - Compiler ensures errors are handled
4. **Automatic conversion** - `#[from]` for common errors
5. **Security** - Hide internal details from clients
6. **Logging** - Log detailed errors server-side
7. **HTTP semantics** - Use appropriate status codes

## Next Steps

You've completed the core backend documentation! Here's what you've learned:

1. **Architecture** - Overall structure and patterns
2. **Main Application** - Entry point and routing
3. **Models** - Data structures and types
4. **Handlers** - API endpoint logic
5. **Middleware** - Authentication system
6. **Error Handling** - Error flow and conversion

To continue learning:
- Read the database migration files
- Explore the Cargo.toml dependencies
- Try running the application
- Make modifications and see what breaks
- Write tests for handlers
