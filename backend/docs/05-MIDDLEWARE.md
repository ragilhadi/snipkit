# Middleware - Authentication Deep Dive

## Overview

Middleware intercepts requests before they reach handlers. Our authentication middleware validates API keys and provides user context to handlers.

## What is Middleware?

Think of middleware as layers wrapping your handler:

```
Request →
  [Middleware 1] →
    [Middleware 2] →
      [Handler] →
    [Middleware 2] →
  [Middleware 1] →
Response
```

Each layer can:
- Inspect/modify the request
- Short-circuit (return early)
- Inspect/modify the response
- Add context for inner layers

## Custom Extractor Pattern

Axum uses "extractors" to parse request data. We implement a custom extractor for authentication.

## AuthenticatedUser Struct

```rust
#[derive(Debug, Clone)]
pub struct AuthenticatedUser {
    pub user_id: Uuid,
    pub api_key_id: Uuid,
}
```

**What it contains:**
- `user_id` - Who is making the request
- `api_key_id` - Which API key they're using

**Why both:**
- Track which key was used (analytics, rate limiting)
- Link snippets to both user and key
- Audit trail

**Derive traits:**
- `Debug` - Can print for debugging
- `Clone` - Can be copied (cheap, just two UUIDs)

## FromRequestParts Trait

This is the magic that makes `AuthenticatedUser` work as an extractor.

```rust
#[async_trait]
impl FromRequestParts<AppState> for AuthenticatedUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        // Implementation
    }
}
```

### Breaking Down the Trait

**`#[async_trait]`**
- Macro that enables async in traits
- Traits don't natively support async yet
- Transforms async fn into something Rust can handle

**`FromRequestParts<AppState>`**
- Generic over state type
- `AppState` - Our application state
- Gives access to database and config

**`type Rejection = AppError`**
- What error type to return if extraction fails
- Our custom error type
- Automatically converts to HTTP response

**`async fn from_request_parts`**
- Called by Axum before handler runs
- `parts` - Request metadata (headers, method, path)
- `state` - Shared application state
- Returns `Result<Self, AppError>`

### How Axum Calls This

When you write:
```rust
async fn handler(auth: AuthenticatedUser) {
    // ...
}
```

Axum does:
```rust
// 1. Extract state
let state = /* get from router */;

// 2. Call from_request_parts
let auth = match AuthenticatedUser::from_request_parts(&mut parts, &state).await {
    Ok(user) => user,
    Err(e) => return e.into_response(), // Return error response
};

// 3. Call handler with extracted value
handler(auth).await
```

## Authentication Flow

### Step 1: Extract Authorization Header

```rust
let auth_header = parts
    .headers
    .get("Authorization")
    .and_then(|h| h.to_str().ok())
    .ok_or_else(|| AppError::Unauthorized("Missing authorization header".to_string()))?;
```

**Breaking it down:**

1. **`parts.headers.get("Authorization")`**
   - Returns `Option<&HeaderValue>`
   - `Some(&value)` if header exists
   - `None` if missing

2. **`.and_then(|h| h.to_str().ok())`**
   - Chains another operation if Some
   - `h.to_str()` converts HeaderValue to &str
   - `.ok()` converts Result to Option
   - Returns `Option<&str>`

3. **`.ok_or_else(|| AppError::...)?`**
   - Converts Option to Result
   - If None, creates error
   - `?` returns error early if None

**Why this chain:**
- Handles missing header
- Handles invalid UTF-8 in header
- Single expression, no if/else
- Idiomatic Rust

**Example headers:**
```http
# Valid
Authorization: Bearer sk_abc123xyz

# Missing
(no header)

# Invalid
Authorization: Basic dXNlcjpwYXNz
```

### Step 2: Parse Bearer Token

```rust
let api_key = auth_header
    .strip_prefix("Bearer ")
    .ok_or_else(|| AppError::Unauthorized("Invalid authorization format".to_string()))?;
```

**What `strip_prefix` does:**
```rust
"Bearer sk_abc123".strip_prefix("Bearer ") // Some("sk_abc123")
"Basic xyz".strip_prefix("Bearer ")        // None
"sk_abc123".strip_prefix("Bearer ")        // None
```

**Why "Bearer ":**
- Standard HTTP authentication scheme
- RFC 6750 (OAuth 2.0)
- Space after "Bearer" is required

**Security note:**
- Rejects non-Bearer auth
- Prevents confusion with Basic auth
- Clear error message

### Step 3: Hash the API Key

```rust
let key_hash = bcrypt::hash(api_key, bcrypt::DEFAULT_COST)
    .map_err(|_| AppError::InternalError)?;
```

**Why hash before lookup:**
- Database stores hashed keys
- Can't compare plain key to hash
- Must hash incoming key first

**bcrypt details:**
- `DEFAULT_COST` - Usually 12 (2^12 iterations)
- Slow by design (prevents brute force)
- Takes ~100-300ms
- Salt is included in hash

**Error handling:**
- Hashing can fail (rare)
- Convert to InternalError
- Don't expose bcrypt errors to client

**Important:** This is NOT how it should work! See "Security Issue" below.

### Step 4: Database Lookup

```rust
let api_key_record = sqlx::query_as::<_, ApiKey>(
    "SELECT * FROM api_keys WHERE key_hash = $1 AND is_active = true"
)
.bind(&key_hash)
.fetch_optional(&state.db)
.await
.map_err(|_| AppError::Unauthorized("Invalid API key".to_string()))?
.ok_or_else(|| AppError::Unauthorized("Invalid API key".to_string()))?;
```

**Query breakdown:**

1. **`WHERE key_hash = $1`**
   - Find key by hash
   - Parameterized (SQL injection safe)

2. **`AND is_active = true`**
   - Ignore deactivated keys
   - Soft delete pattern
   - Can reactivate later

3. **`.fetch_optional()`**
   - Returns `Option<ApiKey>`
   - None if not found
   - Doesn't error on 0 rows

4. **`.map_err(|_| AppError::Unauthorized(...))?`**
   - Convert database errors to Unauthorized
   - Don't leak database details
   - Generic error message

5. **`.ok_or_else(|| AppError::Unauthorized(...))?`**
   - Convert None to error
   - Same error as database error
   - Can't tell if key doesn't exist or DB failed

**Why same error message:**
- Don't reveal if key exists
- Timing attacks harder
- Security through obscurity (minor)

### Step 5: Update Last Used

```rust
let _ = sqlx::query(
    "UPDATE api_keys SET last_used_at = NOW() WHERE id = $1"
)
.bind(api_key_record.id)
.execute(&state.db)
.await;
```

**Pattern: `let _ = ...`**
- Ignores result
- Update is best-effort
- Don't fail auth if update fails
- Fire and forget

**Why track last_used_at:**
- Identify unused keys
- Security: detect compromised keys
- Analytics: usage patterns

**Could be improved:**
- Async task (don't block auth)
- Batch updates (reduce DB load)
- Cache recent updates

### Step 6: Return Authenticated User

```rust
Ok(AuthenticatedUser {
    user_id: api_key_record.user_id,
    api_key_id: api_key_record.id,
})
```

**What happens next:**
- Handler receives this struct
- Can access user_id and api_key_id
- Type-safe, can't forget to check auth

## Security Issue in Current Implementation

**CRITICAL BUG:** The current code hashes the incoming key and compares hashes. This is WRONG!

### The Problem

```rust
// WRONG: Hashing incoming key
let key_hash = bcrypt::hash(api_key, bcrypt::DEFAULT_COST)?;
let record = query("SELECT * FROM api_keys WHERE key_hash = $1")
    .bind(&key_hash)
    .fetch_optional(&db).await?;
```

**Why this fails:**
- bcrypt generates a NEW salt each time
- Same input → different hash each time
- Hash will never match stored hash

**Example:**
```rust
let hash1 = bcrypt::hash("sk_abc123", 12); // $2b$12$xyz...
let hash2 = bcrypt::hash("sk_abc123", 12); // $2b$12$abc...
// hash1 != hash2 (different salts!)
```

### The Fix

```rust
// CORRECT: Verify against stored hash
let api_key_record = sqlx::query_as::<_, ApiKey>(
    "SELECT * FROM api_keys WHERE key_prefix = $1"
)
.bind(&api_key[..8])  // Use prefix for lookup
.fetch_optional(&state.db)
.await?
.ok_or_else(|| AppError::Unauthorized("Invalid API key".to_string()))?;

// Verify the full key against stored hash
let valid = bcrypt::verify(api_key, &api_key_record.key_hash)
    .map_err(|_| AppError::InternalError)?;

if !valid {
    return Err(AppError::Unauthorized("Invalid API key".to_string()));
}
```

**How bcrypt.verify works:**
- Extracts salt from stored hash
- Hashes incoming key with same salt
- Compares hashes
- Returns true if match

**Why use key_prefix:**
- Can't search by hash (changes each time)
- Prefix is stored separately
- Index on prefix for fast lookup
- Then verify full key

## Complete Corrected Implementation

```rust
use axum::{
    async_trait,
    extract::{FromRequestParts, State},
    http::request::Parts,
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

        // Extract prefix for lookup
        if api_key.len() < 8 {
            return Err(AppError::Unauthorized("Invalid API key".to_string()));
        }
        let key_prefix = &api_key[..8];

        // Look up API key by prefix
        let api_key_record = sqlx::query_as::<_, ApiKey>(
            "SELECT * FROM api_keys WHERE key_prefix = $1 AND is_active = true"
        )
        .bind(key_prefix)
        .fetch_optional(&state.db)
        .await
        .map_err(|_| AppError::Unauthorized("Invalid API key".to_string()))?
        .ok_or_else(|| AppError::Unauthorized("Invalid API key".to_string()))?;

        // Verify the full key against stored hash
        let valid = bcrypt::verify(api_key, &api_key_record.key_hash)
            .map_err(|_| AppError::InternalError)?;

        if !valid {
            return Err(AppError::Unauthorized("Invalid API key".to_string()));
        }

        // Update last_used_at (best effort)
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
```

## Usage in Handlers

### Protected Endpoint

```rust
pub async fn create_snippet(
    State(state): State<AppState>,
    auth: AuthenticatedUser,  // ← Requires authentication
    Json(payload): Json<CreateSnippetRequest>,
) -> Result<(StatusCode, Json<SnippetResponse>)> {
    // auth.user_id - Who is creating
    // auth.api_key_id - Which key they used
    
    // Insert snippet with user_id
    let snippet = sqlx::query_as::<_, Snippet>(
        "INSERT INTO snippets (user_id, api_key_id, ...) VALUES ($1, $2, ...)"
    )
    .bind(auth.user_id)
    .bind(auth.api_key_id)
    .fetch_one(&state.db)
    .await?;
    
    Ok((StatusCode::CREATED, Json(snippet.into())))
}
```

### Public Endpoint

```rust
pub async fn get_snippet(
    State(state): State<AppState>,
    // No auth parameter - anyone can access
    Path(id): Path<String>,
) -> Result<Json<SnippetResponse>> {
    // No authentication required
    let snippet = /* fetch from db */;
    Ok(Json(snippet.into()))
}
```

## Error Responses

When authentication fails, Axum automatically converts `AppError` to HTTP response:

```http
HTTP/1.1 401 Unauthorized
Content-Type: application/json

{
  "error": "Invalid API key"
}
```

Handler never runs if authentication fails.

## Performance Considerations

### 1. bcrypt is Slow (By Design)

```rust
// Takes ~100-300ms
bcrypt::verify(key, hash)?;
```

**Impact:**
- Limits request rate
- Prevents brute force
- Trade-off: security vs speed

**Mitigation:**
- Cache valid keys (Redis)
- Use faster hash for high-traffic (HMAC)
- Rate limit by IP

### 2. Database Query Per Request

```rust
// Every request queries database
let api_key_record = query("SELECT * FROM api_keys WHERE key_prefix = $1")
    .fetch_optional(&db).await?;
```

**Impact:**
- Database load
- Latency

**Mitigation:**
- Cache API keys (short TTL)
- Connection pooling (already done)
- Read replicas

### 3. Update Last Used

```rust
// Extra write per request
UPDATE api_keys SET last_used_at = NOW() WHERE id = $1
```

**Impact:**
- Write load
- Lock contention

**Mitigation:**
- Async task queue
- Batch updates
- Update only every N minutes

## Security Best Practices

### 1. Constant-Time Comparison

bcrypt.verify uses constant-time comparison to prevent timing attacks.

### 2. Generic Error Messages

```rust
// Good: Same message for all failures
"Invalid API key"

// Bad: Reveals information
"API key not found"
"API key is deactivated"
```

### 3. HTTPS Only

API keys should only be sent over HTTPS in production.

### 4. Key Rotation

Users should be able to:
- Create multiple keys
- Deactivate old keys
- See last used time

## Testing Authentication

### Valid Request

```bash
curl -H "Authorization: Bearer sk_abc123xyz" \
  http://localhost:8000/api/snippets
```

### Missing Header

```bash
curl http://localhost:8000/api/snippets
# 401: Missing authorization header
```

### Invalid Format

```bash
curl -H "Authorization: sk_abc123xyz" \
  http://localhost:8000/api/snippets
# 401: Invalid authorization format
```

### Invalid Key

```bash
curl -H "Authorization: Bearer invalid_key" \
  http://localhost:8000/api/snippets
# 401: Invalid API key
```

## Key Takeaways

1. **Custom extractors** - Implement FromRequestParts for auth
2. **bcrypt.verify** - Don't hash incoming keys, verify against stored hash
3. **Key prefix** - Use for database lookup, verify full key
4. **Generic errors** - Don't reveal why auth failed
5. **Type safety** - Handler can't run without valid auth
6. **Performance** - bcrypt is slow, consider caching

## Next Steps

Read `06-ERROR-HANDLING.md` to understand how errors flow through the application.
