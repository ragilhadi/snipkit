# SnipKit Backend Architecture Overview

## Introduction

This document explains the architecture and design patterns used in the SnipKit backend, built with Rust and Axum.

## High-Level Architecture

```
┌─────────────────────────────────────────────────────────┐
│                     HTTP Requests                        │
└─────────────────────┬───────────────────────────────────┘
                      │
                      ▼
┌─────────────────────────────────────────────────────────┐
│                   Axum Router                            │
│  - Routes HTTP requests to handlers                      │
│  - Applies middleware (CORS, tracing, auth)              │
└─────────────────────┬───────────────────────────────────┘
                      │
                      ▼
┌─────────────────────────────────────────────────────────┐
│                  Middleware Layer                        │
│  - Authentication (API key validation)                   │
│  - CORS (Cross-Origin Resource Sharing)                  │
│  - Tracing (Logging and debugging)                       │
└─────────────────────┬───────────────────────────────────┘
                      │
                      ▼
┌─────────────────────────────────────────────────────────┐
│                    Handlers                              │
│  - Business logic for each endpoint                      │
│  - Validate input, call database, return response        │
└─────────────────────┬───────────────────────────────────┘
                      │
                      ▼
┌─────────────────────────────────────────────────────────┐
│                  Database (SQLx)                         │
│  - PostgreSQL connection pool                            │
│  - Execute SQL queries                                   │
│  - Map results to Rust structs                           │
└─────────────────────────────────────────────────────────┘
```

## Project Structure

```
backend/
├── src/
│   ├── main.rs              # Application entry point
│   ├── config.rs            # Configuration management
│   ├── error.rs             # Error types and handling
│   │
│   ├── models/              # Data structures
│   │   ├── mod.rs           # Module exports
│   │   ├── user.rs          # User model
│   │   ├── snippet.rs       # Snippet model
│   │   └── api_key.rs       # API key model
│   │
│   ├── handlers/            # HTTP request handlers
│   │   ├── mod.rs           # Module exports
│   │   ├── health.rs        # Health check endpoint
│   │   └── snippets.rs      # Snippet CRUD operations
│   │
│   ├── middleware/          # Request/response middleware
│   │   ├── mod.rs           # Module exports
│   │   └── auth.rs          # Authentication middleware
│   │
│   └── utils/               # Utility functions
│       └── mod.rs           # ID generation, etc.
│
├── migrations/              # Database migrations
│   └── 20240101000000_initial_schema.sql
│
├── Cargo.toml              # Dependencies and metadata
├── .env.example            # Environment variables template
└── docker-compose.yml      # PostgreSQL setup
```

## Key Technologies

### 1. **Axum** - Web Framework
- Modern, ergonomic web framework built on Tokio
- Type-safe routing and extractors
- Excellent performance and low overhead
- Built on top of Tower middleware

### 2. **SQLx** - Database Library
- Compile-time checked SQL queries
- Async/await support
- Connection pooling
- Automatic migrations

### 3. **Tokio** - Async Runtime
- Powers all async operations
- Handles concurrent requests efficiently
- Non-blocking I/O

### 4. **Tower** - Middleware Framework
- Composable middleware layers
- CORS, tracing, compression, etc.

## Core Concepts

### 1. Request Flow

```
Client Request
    ↓
Router matches path
    ↓
Middleware processes request (auth, logging)
    ↓
Handler executes business logic
    ↓
Database query (if needed)
    ↓
Handler returns response
    ↓
Middleware processes response
    ↓
Client receives response
```

### 2. State Management

The application uses `AppState` to share resources across handlers:

```rust
#[derive(Clone)]
pub struct AppState {
    pub db: sqlx::PgPool,      // Database connection pool
    pub config: Config,         // Application configuration
}
```

This state is:
- Cloned for each request (cheap because it contains Arc internally)
- Passed to handlers via `State` extractor
- Provides access to database and config

### 3. Error Handling

All errors are converted to `AppError` type:
- Database errors → 500 Internal Server Error
- Not found → 404 Not Found
- Unauthorized → 401 Unauthorized
- Validation errors → 400 Bad Request

Errors automatically convert to JSON responses.

### 4. Authentication

API key authentication using extractors:
1. Client sends `Authorization: Bearer <API_KEY>` header
2. Middleware extracts and validates the key
3. If valid, creates `AuthenticatedUser` struct
4. Handler receives authenticated user info

### 5. Database Models

Models serve dual purposes:
1. **Database mapping** - SQLx maps rows to structs
2. **API contracts** - Serialized to JSON for responses

## Design Patterns

### 1. **Extractor Pattern**
Axum uses extractors to parse request data:
- `State<AppState>` - Access shared state
- `Path<String>` - Extract URL parameters
- `Json<T>` - Parse JSON body
- `AuthenticatedUser` - Custom auth extractor

### 2. **Repository Pattern**
Database queries are in handlers (simple approach):
- Direct SQL queries using SQLx
- Type-safe with compile-time checking
- Could be extracted to repository layer for larger apps

### 3. **Error Conversion**
Using `?` operator with `Result<T, AppError>`:
- Automatically converts errors
- Propagates up to error handler
- Returns appropriate HTTP status

### 4. **Middleware Composition**
Layers are composed in order:
```rust
Router::new()
    .route("/api/snippets", post(create_snippet))
    .layer(cors)           // Applied last (outermost)
    .layer(trace)          // Applied first (innermost)
```

## Security Considerations

1. **API Key Hashing** - Keys are hashed with bcrypt before storage
2. **SQL Injection Prevention** - SQLx parameterized queries
3. **CORS Configuration** - Controlled cross-origin access
4. **Rate Limiting** - Database-backed rate limits (future)
5. **Input Validation** - Using validator crate

## Performance Optimizations

1. **Connection Pooling** - Reuse database connections
2. **Async/Await** - Non-blocking I/O for high concurrency
3. **Compile-time Checks** - SQLx verifies queries at compile time
4. **Zero-copy Parsing** - Efficient request parsing

## Next Steps for Learning

1. Read `02-MAIN-APPLICATION.md` - Understand the entry point
2. Read `03-MODELS.md` - Learn about data structures
3. Read `04-HANDLERS.md` - See how endpoints work
4. Read `05-MIDDLEWARE.md` - Understand authentication
5. Read `06-ERROR-HANDLING.md` - Learn error management

## Common Patterns You'll See

### Pattern 1: Handler Function Signature
```rust
pub async fn handler_name(
    State(state): State<AppState>,     // Shared state
    auth: AuthenticatedUser,            // Auth (if needed)
    Path(id): Path<String>,             // URL params
    Json(payload): Json<RequestType>,   // Request body
) -> Result<Json<ResponseType>> {
    // Handler logic
}
```

### Pattern 2: Database Query
```rust
let result = sqlx::query_as::<_, ModelType>(
    "SELECT * FROM table WHERE id = $1"
)
.bind(&id)
.fetch_one(&state.db)
.await?;
```

### Pattern 3: Error Handling
```rust
let item = query_result
    .ok_or_else(|| AppError::NotFound("Item not found".to_string()))?;
```

This overview provides the foundation for understanding the rest of the codebase!
