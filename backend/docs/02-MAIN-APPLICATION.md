# Main Application (main.rs) - Deep Dive

## Overview

`main.rs` is the entry point of the application. It sets up the web server, database connection, routing, and middleware.

## Complete Code Walkthrough

### 1. Module Declarations

```rust
mod config;
mod error;
mod handlers;
mod middleware;
mod models;
mod utils;
```

**What this does:**
- Declares modules that contain our code
- Each `mod` statement tells Rust to look for a file or directory with that name
- Example: `mod config` → looks for `config.rs` or `config/mod.rs`

**Why it matters:**
- Organizes code into logical units
- Rust requires explicit module declarations (unlike some languages)

### 2. Import Statements

```rust
use axum::{
    routing::{delete, get, post},
    Router,
};
```

**What this does:**
- Imports specific items from the `axum` crate
- `routing::{delete, get, post}` - HTTP method helpers
- `Router` - The main routing struct

**Why these imports:**
- `get`, `post`, `delete` - Define which HTTP method each route accepts
- `Router` - Builds the application's route tree

```rust
use sqlx::postgres::PgPoolOptions;
```

**What this does:**
- Imports the PostgreSQL connection pool builder
- `PgPoolOptions` lets us configure connection pool settings

**Why connection pooling:**
- Reusing connections is much faster than creating new ones
- Handles concurrent requests efficiently
- Limits database connections to prevent overload

```rust
use tower_http::{
    cors::{Any, CorsLayer},
    trace::TraceLayer,
};
```

**What this does:**
- Imports middleware layers from Tower
- `CorsLayer` - Handles Cross-Origin Resource Sharing
- `TraceLayer` - Adds request/response logging

**Why middleware:**
- CORS allows frontend (different domain) to call API
- Tracing helps debug and monitor requests

### 3. Application State

```rust
#[derive(Clone)]
pub struct AppState {
    pub db: sqlx::PgPool,
    pub config: Config,
}
```

**What this does:**
- Defines shared state accessible to all handlers
- `#[derive(Clone)]` - Allows cheap cloning (Arc internally)
- `pub` - Makes it accessible from other modules

**Why this pattern:**
- Handlers need access to database and config
- Cloning is cheap because `PgPool` uses `Arc` internally
- Each request gets its own "copy" but shares the same underlying data

**How it's used:**
```rust
async fn handler(State(state): State<AppState>) {
    // Access database: state.db
    // Access config: state.config
}
```

### 4. Main Function

```rust
#[tokio::main]
async fn main() -> anyhow::Result<()> {
```

**What this does:**
- `#[tokio::main]` - Macro that sets up async runtime
- `async fn` - Function can use `await`
- `-> anyhow::Result<()>` - Returns Result, errors propagate with `?`

**Why Tokio:**
- Rust async functions need a runtime to execute
- Tokio provides the event loop and task scheduler
- Enables concurrent request handling

**What the macro expands to (roughly):**
```rust
fn main() -> anyhow::Result<()> {
    tokio::runtime::Runtime::new()
        .unwrap()
        .block_on(async {
            // Your async code here
        })
}
```

### 5. Environment Variables

```rust
dotenvy::dotenv().ok();
```

**What this does:**
- Loads `.env` file into environment variables
- `.ok()` - Ignores error if file doesn't exist

**Why:**
- Keeps secrets out of code
- Different configs for dev/prod
- Standard practice for 12-factor apps

### 6. Logging Setup

```rust
tracing_subscriber::registry()
    .with(
        tracing_subscriber::EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| "snipkit_backend=debug,tower_http=debug".into()),
    )
    .with(tracing_subscriber::fmt::layer())
    .init();
```

**What this does:**
- Sets up structured logging
- `EnvFilter` - Controls what gets logged (from `RUST_LOG` env var)
- Default: debug level for our app and tower_http
- `fmt::layer()` - Formats logs for console output

**Why tracing vs println:**
- Structured logs (can output JSON)
- Filterable by level and module
- Better performance
- Integrates with monitoring tools

**Example output:**
```
2024-01-01T12:00:00.123Z DEBUG snipkit_backend: Configuration loaded
2024-01-01T12:00:01.456Z DEBUG tower_http: request method=GET path=/health
```

### 7. Configuration Loading

```rust
let config = Config::from_env()?;
tracing::info!("Configuration loaded");
```

**What this does:**
- Loads config from environment variables
- `?` - Returns early if error occurs
- Logs success message

**Why separate config:**
- Validates all required env vars at startup
- Fails fast if misconfigured
- Type-safe access to config values

### 8. Database Connection

```rust
let db = PgPoolOptions::new()
    .max_connections(5)
    .connect(&config.database_url)
    .await?;
tracing::info!("Database connected");
```

**What this does:**
- Creates a connection pool with max 5 connections
- Connects to PostgreSQL using URL from config
- `await?` - Waits for connection, returns error if fails

**Why connection pool:**
- Opening connections is expensive (TCP handshake, auth, etc.)
- Pool maintains ready-to-use connections
- Limits concurrent connections to database

**Connection pool behavior:**
```
Request 1 → Gets connection from pool → Uses it → Returns to pool
Request 2 → Gets connection from pool → Uses it → Returns to pool
Request 6 → Waits (pool full) → Gets connection when available
```

### 9. Database Migrations

```rust
sqlx::migrate!("./migrations")
    .run(&db)
    .await?;
tracing::info!("Migrations completed");
```

**What this does:**
- `migrate!` macro - Embeds migration files at compile time
- Runs all pending migrations on startup
- Ensures database schema is up-to-date

**Why auto-migrate:**
- No manual SQL scripts to run
- Migrations are versioned and tracked
- Safe to run multiple times (idempotent)

**How it works:**
1. Checks `_sqlx_migrations` table for applied migrations
2. Runs any new migrations in order
3. Records them as applied

### 10. Create Application State

```rust
let state = AppState {
    db,
    config: config.clone(),
};
```

**What this does:**
- Creates the shared state struct
- Moves `db` pool into state
- Clones config (cheap, just Arc clone)

**Why clone config:**
- State needs ownership of config
- Original config is still available if needed
- Clone is cheap (Config should use Arc for large data)

### 11. CORS Configuration

```rust
let cors = CorsLayer::new()
    .allow_origin(Any)
    .allow_methods(Any)
    .allow_headers(Any);
```

**What this does:**
- Creates CORS middleware layer
- `allow_origin(Any)` - Accept requests from any domain
- `allow_methods(Any)` - Allow all HTTP methods
- `allow_headers(Any)` - Allow all headers

**Why CORS:**
- Browsers block cross-origin requests by default
- Frontend (localhost:5173) needs to call API (localhost:8000)
- CORS headers tell browser it's allowed

**Production note:**
- `Any` is too permissive for production
- Should restrict to specific origins:
```rust
.allow_origin("https://snipkit.dev".parse::<HeaderValue>().unwrap())
```

### 12. Router Setup

```rust
let app = Router::new()
    // Health check
    .route("/health", get(health_check))
    
    // Public snippet endpoints
    .route("/api/snippets/:id", get(get_snippet))
    .route("/api/snippets/:id/raw", get(get_snippet_raw))
    
    // Authenticated snippet endpoints
    .route("/api/snippets", post(create_snippet))
    .route("/api/snippets", get(list_user_snippets))
    .route("/api/snippets/:id", delete(delete_snippet))
    
    // Add middleware
    .layer(cors)
    .layer(TraceLayer::new_for_http())
    .with_state(state);
```

**What this does:**
- Creates router with all routes
- Maps HTTP method + path to handler function
- Adds middleware layers
- Attaches shared state

**Route syntax:**
- `"/api/snippets/:id"` - `:id` is a path parameter
- `get(handler)` - Calls `handler` for GET requests
- Multiple routes can share same path with different methods

**Middleware order:**
```
Request →
  TraceLayer (logs request) →
    CorsLayer (adds CORS headers) →
      Handler (processes request) →
    CorsLayer (adds CORS headers) →
  TraceLayer (logs response) →
Response
```

**Why this order:**
- Outer layers wrap inner layers
- Trace should be outermost to log everything
- CORS needs to add headers to response

### 13. Server Startup

```rust
let addr = SocketAddr::from(([0, 0, 0, 0], config.port));
tracing::info!("Server listening on {}", addr);

let listener = tokio::net::TcpListener::bind(addr).await?;
axum::serve(listener, app).await?;
```

**What this does:**
- Creates socket address (0.0.0.0:8000)
- Binds TCP listener to that address
- Starts serving requests with our app

**Why 0.0.0.0:**
- Listens on all network interfaces
- Allows external connections
- Alternative: 127.0.0.1 (localhost only)

**How serving works:**
1. Listener accepts TCP connection
2. Axum parses HTTP request
3. Router matches path to handler
4. Handler processes and returns response
5. Axum sends HTTP response
6. Connection closes or reused (HTTP keep-alive)

## Complete Flow Example

Let's trace a request through the system:

```
1. Client sends: POST /api/snippets
   Headers: Authorization: Bearer abc123
   Body: {"code": "console.log('hi')", "language": "javascript"}

2. TCP listener accepts connection

3. TraceLayer logs: "request method=POST path=/api/snippets"

4. CorsLayer adds CORS headers

5. Router matches: POST /api/snippets → create_snippet handler

6. Axum extracts:
   - State(state) → AppState with db and config
   - auth: AuthenticatedUser → Validates API key, gets user_id
   - Json(payload) → Parses body into CreateSnippetRequest

7. Handler (create_snippet):
   - Validates payload
   - Generates snippet ID
   - Inserts into database
   - Returns JSON response

8. CorsLayer adds CORS headers to response

9. TraceLayer logs: "response status=201"

10. Client receives: 201 Created
    Body: {"id": "abc123xyz", "code": "...", ...}
```

## Key Takeaways

1. **Async/Await** - Everything is non-blocking for high concurrency
2. **Type Safety** - Compile-time checks prevent many bugs
3. **Middleware** - Composable layers for cross-cutting concerns
4. **State Sharing** - Efficient sharing via Arc internally
5. **Error Handling** - `?` operator for clean error propagation
6. **Connection Pooling** - Reuse database connections efficiently

## Common Questions

**Q: Why `#[tokio::main]`?**
A: Rust async needs a runtime. This macro sets up Tokio automatically.

**Q: What's the difference between `clone()` and `move`?**
A: `clone()` creates a copy. `move` transfers ownership. For `Arc`, clone is cheap.

**Q: Why separate modules?**
A: Organization, reusability, and compile-time parallelization.

**Q: What if a handler panics?**
A: Tokio catches it, logs error, returns 500. Other requests unaffected.

**Q: How many requests can it handle?**
A: Thousands concurrently, limited by database connections and CPU.

## Next Steps

Read `03-MODELS.md` to understand the data structures used throughout the application.
