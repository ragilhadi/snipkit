# Handlers - API Endpoint Logic Deep Dive

## Overview

Handlers are async functions that process HTTP requests and return responses. They contain the business logic for each API endpoint.

## Handler Anatomy

### Basic Structure

```rust
pub async fn handler_name(
    State(state): State<AppState>,           // Shared state
    auth: AuthenticatedUser,                  // Authentication (optional)
    Path(param): Path<String>,                // URL parameters (optional)
    Json(payload): Json<RequestType>,         // Request body (optional)
) -> Result<(StatusCode, Json<ResponseType>)> {
    // Business logic here
    Ok((StatusCode::OK, Json(response)))
}
```

**Key components:**

1. **`async fn`** - Can use `await` for async operations
2. **Extractors** - Parse request data (State, Path, Json, etc.)
3. **Return type** - `Result<T, AppError>` for error handling
4. **`?` operator** - Propagate errors automatically

## Create Snippet Handler

Let's break down the most complex handler:

```rust
pub async fn create_snippet(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
    Json(payload): Json<CreateSnippetRequest>,
) -> Result<(StatusCode, Json<SnippetResponse>)> {
```

### Step 1: Function Signature

**Extractors explained:**

1. **`State(state): State<AppState>`**
   ```rust
   // Axum extracts shared state
   // state.db - Database pool
   // state.config - Configuration
   ```

2. **`auth: AuthenticatedUser`**
   ```rust
   // Custom extractor (see middleware/auth.rs)
   // Validates API key from Authorization header
   // If invalid, returns 401 before handler runs
   // If valid, provides:
   // - auth.user_id
   // - auth.api_key_id
   ```

3. **`Json(payload): Json<CreateSnippetRequest>`**
   ```rust
   // Parses request body as JSON
   // Deserializes into CreateSnippetRequest struct
   // If invalid JSON, returns 400 before handler runs
   ```

**Return type:**
```rust
Result<(StatusCode, Json<SnippetResponse>)>
```
- `Result` - Can return error with `?`
- `StatusCode` - HTTP status (201 Created)
- `Json<T>` - Automatically serializes to JSON

### Step 2: Validate Input

```rust
payload.validate()
    .map_err(|e| AppError::ValidationError(e.to_string()))?;
```

**What happens:**
1. Calls `validate()` from validator crate
2. Checks all `#[validate(...)]` attributes
3. Returns `Err` if validation fails
4. `.map_err()` converts validator error to AppError
5. `?` returns error early if validation fails

**Example validation failure:**
```json
// Request
{
  "code": "",
  "language": "rust"
}

// Response: 400 Bad Request
{
  "error": "Code must be between 1 and 1MB"
}
```

### Step 3: Check Size Limit

```rust
if payload.code.len() > state.config.max_snippet_size {
    return Err(AppError::BadRequest(
        format!("Snippet too large. Max size: {} bytes", state.config.max_snippet_size)
    ));
}
```

**Why separate from validation:**
- Config value might change
- More flexible than compile-time validation
- Clear error message with actual limit

**How it works:**
- `payload.code.len()` - Byte length of string
- `state.config.max_snippet_size` - From environment variable
- Returns early if too large

### Step 4: Generate ID

```rust
let id = generate_snippet_id();
```

**Implementation (utils/mod.rs):**
```rust
pub fn generate_snippet_id() -> String {
    nanoid!(12)  // Generates 12-character ID
}
```

**Why nanoid:**
- URL-safe characters
- Collision-resistant
- Shorter than UUID
- Example: `V1StGXR8_Z5j`

### Step 5: Calculate Metadata

```rust
let line_count = payload.code.lines().count() as i32;
let file_size = payload.code.len() as i32;
let is_public = payload.is_public.unwrap_or(true);
```

**Line by line:**

1. **`payload.code.lines()`**
   - Iterator over lines
   - Handles `\n`, `\r\n`, `\r`
   - `.count()` counts them

2. **`as i32`**
   - Casts usize to i32
   - Database expects i32
   - Safe because we checked size limit

3. **`unwrap_or(true)`**
   - If `is_public` is `Some(value)`, use value
   - If `None`, use `true` as default
   - Common pattern for optional fields with defaults

### Step 6: Calculate Expiration

```rust
let expires_at = payload.expires_in_hours.map(|hours| {
    Utc::now() + Duration::hours(hours)
});
```

**How `.map()` works on Option:**

```rust
// If Some(24):
Some(24).map(|h| Utc::now() + Duration::hours(h))
// Returns: Some(DateTime)

// If None:
None.map(|h| Utc::now() + Duration::hours(h))
// Returns: None
```

**Why this pattern:**
- Elegant handling of optional expiration
- No if/else needed
- Type-safe

### Step 7: Database Insert

```rust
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
```

**Breaking it down:**

1. **`sqlx::query_as::<_, Snippet>`**
   - Execute query and map result to Snippet struct
   - `<_, Snippet>` - Infer database type, return Snippet
   - Compile-time checked if `SQLX_OFFLINE=false`

2. **`r#"..."#`** - Raw string literal
   - No need to escape quotes
   - Multiline SQL is readable

3. **`$1, $2, ...`** - Parameterized query
   - Prevents SQL injection
   - Values bound separately
   - Database handles escaping

4. **`.bind(&value)`** - Bind parameters in order
   - `&` - Borrow, don't move
   - Type-safe (compiler checks types match)
   - Order must match $1, $2, etc.

5. **`RETURNING *`** - PostgreSQL feature
   - Returns inserted row
   - Gets auto-generated fields (created_at, updated_at)
   - Single query instead of INSERT + SELECT

6. **`.fetch_one(&state.db)`**
   - Execute query
   - Expect exactly one row
   - Returns error if 0 or >1 rows

7. **`.await?`**
   - Wait for async operation
   - `?` propagates error if query fails

**What can go wrong:**
- Database connection fails → AppError::Database
- Constraint violation → AppError::Database
- Network timeout → AppError::Database

### Step 8: Return Response

```rust
Ok((StatusCode::CREATED, Json(snippet.into())))
```

**What happens:**

1. **`StatusCode::CREATED`** - HTTP 201
   - Indicates resource created successfully
   - RESTful convention

2. **`snippet.into()`**
   - Calls `From<Snippet> for SnippetResponse`
   - Converts Snippet → SnippetResponse
   - Hides sensitive fields

3. **`Json(...)`**
   - Serializes to JSON
   - Sets `Content-Type: application/json`
   - Automatic with serde

4. **`Ok(...)`**
   - Wraps in Result
   - Handler succeeded

**HTTP Response:**
```http
HTTP/1.1 201 Created
Content-Type: application/json

{
  "id": "V1StGXR8_Z5j",
  "title": "Hello World",
  "code": "console.log('hi')",
  "language": "javascript",
  "is_public": true,
  "view_count": 0,
  "created_at": "2024-01-01T12:00:00Z",
  "expires_at": "2024-01-02T12:00:00Z",
  "line_count": 1
}
```

## Get Snippet Handler

```rust
pub async fn get_snippet(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<SnippetResponse>> {
```

### Extracting Path Parameters

```rust
Path(id): Path<String>
```

**How it works:**
- Route: `/api/snippets/:id`
- Request: `GET /api/snippets/abc123`
- Extracted: `id = "abc123"`

**Type safety:**
```rust
// Can extract as different types:
Path(id): Path<String>        // String
Path(id): Path<i32>           // Parse as integer
Path((user, post)): Path<(String, i32)>  // Multiple params
```

### Fetching from Database

```rust
let snippet = sqlx::query_as::<_, Snippet>(
    "SELECT * FROM snippets WHERE id = $1"
)
.bind(&id)
.fetch_optional(&state.db)
.await?
.ok_or_else(|| AppError::NotFound("Snippet not found".to_string()))?;
```

**Why `.fetch_optional()`:**
- Returns `Option<Snippet>`
- `Some(snippet)` if found
- `None` if not found
- Doesn't error on 0 rows (unlike `fetch_one`)

**The `.ok_or_else()` pattern:**
```rust
// Option<T> → Result<T, E>
Some(snippet).ok_or_else(|| error) // Ok(snippet)
None.ok_or_else(|| error)          // Err(error)
```

**Why lazy evaluation:**
- `ok_or_else(|| ...)` - Closure only called if None
- More efficient than `ok_or(...)` which always evaluates

### Checking Expiration

```rust
if let Some(expires_at) = snippet.expires_at {
    if expires_at < Utc::now() {
        return Err(AppError::NotFound("Snippet has expired".to_string()));
    }
}
```

**Pattern breakdown:**

1. **`if let Some(expires_at) = ...`**
   - Only runs if expires_at is Some
   - Extracts the DateTime value
   - Skips if None (no expiration)

2. **`expires_at < Utc::now()`**
   - Compare timestamps
   - True if expired

3. **Return 404 for expired**
   - Don't reveal snippet existed
   - Security: prevent enumeration

### Incrementing View Count

```rust
sqlx::query("UPDATE snippets SET view_count = view_count + 1 WHERE id = $1")
    .bind(&id)
    .execute(&state.db)
    .await?;
```

**Why separate query:**
- Don't block response on update
- Could be async (fire and forget)
- Simple atomic increment

**Atomic increment:**
- `view_count = view_count + 1` is atomic in PostgreSQL
- No race conditions
- Multiple concurrent views counted correctly

## Get Raw Snippet Handler

```rust
pub async fn get_snippet_raw(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<String> {
```

**Return type: `Result<String>`**
- Returns plain text, not JSON
- Axum automatically sets `Content-Type: text/plain`
- Perfect for `curl` or downloading

**Usage:**
```bash
curl https://snipkit.dev/api/snippets/abc123/raw
# Returns just the code, no JSON wrapper
```

## List User Snippets Handler

```rust
pub async fn list_user_snippets(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
) -> Result<Json<Vec<SnippetListItem>>> {
```

**Return type: `Vec<SnippetListItem>`**
- Array of snippets
- Lighter than full Snippet (no code field)
- Faster queries and responses

### Query with Ordering and Limit

```rust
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
```

**SQL breakdown:**

1. **`SELECT` specific columns**
   - Not `SELECT *`
   - Only what SnippetListItem needs
   - Faster, less data transferred

2. **`WHERE user_id = $1`**
   - Filter by authenticated user
   - Security: users only see their snippets

3. **`ORDER BY created_at DESC`**
   - Newest first
   - DESC = descending
   - Important for UX

4. **`LIMIT 100`**
   - Prevent huge responses
   - Pagination would be next step
   - Protects server resources

**`.fetch_all()`:**
- Returns `Vec<SnippetListItem>`
- Empty vec if no results
- Doesn't error on 0 rows

## Delete Snippet Handler

```rust
pub async fn delete_snippet(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
    Path(id): Path<String>,
) -> Result<StatusCode> {
```

**Return type: `StatusCode`**
- No body needed for delete
- Just status code
- RESTful convention: 204 No Content

### Secure Delete

```rust
let result = sqlx::query(
    "DELETE FROM snippets WHERE id = $1 AND user_id = $2"
)
.bind(&id)
.bind(auth.user_id)
.execute(&state.db)
.await?;
```

**Security: `AND user_id = $2`**
- Users can only delete their own snippets
- Even if they know another user's snippet ID
- Database enforces authorization

**Why not separate check:**
```rust
// DON'T do this (race condition):
let snippet = get_snippet(id).await?;
if snippet.user_id != auth.user_id {
    return Err(Unauthorized);
}
delete_snippet(id).await?;

// DO this (atomic):
DELETE FROM snippets WHERE id = $1 AND user_id = $2
```

### Checking Result

```rust
if result.rows_affected() == 0 {
    return Err(AppError::NotFound("Snippet not found or unauthorized".to_string()));
}
```

**`rows_affected()`:**
- 0 = Nothing deleted (not found or not owned)
- 1 = Successfully deleted
- >1 = Impossible (id is primary key)

**Error message:**
- Don't reveal if snippet exists
- "Not found or unauthorized" is vague
- Security: prevent enumeration

### Success Response

```rust
Ok(StatusCode::NO_CONTENT)
```

**HTTP 204 No Content:**
- Success but no body
- Standard for DELETE
- Client knows it worked

## Error Handling Patterns

### Pattern 1: Early Return

```rust
if condition {
    return Err(AppError::BadRequest("..."));
}
// Continue if condition false
```

### Pattern 2: ? Operator

```rust
let result = async_operation().await?;
// If error, returns immediately
// If ok, continues with unwrapped value
```

### Pattern 3: ok_or_else

```rust
let value = option
    .ok_or_else(|| AppError::NotFound("..."))?;
```

### Pattern 4: map_err

```rust
operation()
    .map_err(|e| AppError::ValidationError(e.to_string()))?;
```

## Performance Considerations

### 1. Connection Pooling
```rust
// Good: Reuses connections
state.db.fetch_one(...).await

// Bad: Would create new connection each time
PgConnection::connect(...).await
```

### 2. Async/Await
```rust
// Good: Non-blocking
let snippet = query.fetch_one(&db).await?;

// Bad: Blocks entire thread
let snippet = query.fetch_one(&db).blocking()?;
```

### 3. Selective Queries
```rust
// Good: Only needed columns
SELECT id, title, language FROM snippets

// Bad: All columns when not needed
SELECT * FROM snippets
```

## Key Takeaways

1. **Extractors parse request data** - Type-safe, automatic
2. **? operator for error handling** - Clean, propagates errors
3. **Async/await for I/O** - Non-blocking, high concurrency
4. **Security in SQL** - Filter by user_id, parameterized queries
5. **Atomic operations** - Single query better than multiple
6. **Appropriate status codes** - 200, 201, 204, 400, 401, 404

## Next Steps

Read `05-MIDDLEWARE.md` to understand how authentication works before handlers run.
