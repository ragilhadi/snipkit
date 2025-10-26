# SnipKit Backend

Rust backend API for SnipKit - Fast, private code snippet sharing.

## Tech Stack

- **Framework**: Axum
- **Database**: PostgreSQL
- **Language**: Rust
- **ORM**: SQLx

## Features

- ✅ Create, view, list, and delete snippets
- ✅ API key authentication
- ✅ Rate limiting
- ✅ Auto-expiration
- ✅ Public/private snippets
- ✅ Syntax highlighting support
- ✅ View tracking

## Prerequisites

- Rust 1.70+
- PostgreSQL 14+
- Docker (optional)

## Quick Start

### 1. Start PostgreSQL

Using Docker:
```bash
docker-compose up -d
```

Or use your local PostgreSQL installation.

### 2. Set up environment

```bash
cp .env.example .env
# Edit .env with your configuration
```

### 3. Run migrations

Migrations run automatically on startup, or manually:
```bash
cargo install sqlx-cli
sqlx migrate run
```

### 4. Run the server

```bash
cargo run
```

The API will be available at `http://localhost:8000`

## API Endpoints

### Public Endpoints

- `GET /health` - Health check
- `GET /api/snippets/:id` - Get snippet (JSON)
- `GET /api/snippets/:id/raw` - Get raw code

### Authenticated Endpoints

Require `Authorization: Bearer <API_KEY>` header:

- `POST /api/snippets` - Create snippet
- `GET /api/snippets` - List user's snippets
- `DELETE /api/snippets/:id` - Delete snippet

## Create Snippet Example

```bash
curl -X POST http://localhost:8000/api/snippets \
  -H "Authorization: Bearer YOUR_API_KEY" \
  -H "Content-Type: application/json" \
  -d '{
    "code": "console.log(\"Hello World\");",
    "language": "javascript",
    "title": "Hello World",
    "is_public": true,
    "expires_in_hours": 24
  }'
```

## Development

### Run tests
```bash
cargo test
```

### Format code
```bash
cargo fmt
```

### Lint
```bash
cargo clippy
```

## Project Structure

```
backend/
├── src/
│   ├── main.rs           # Application entry point
│   ├── config.rs         # Configuration
│   ├── error.rs          # Error handling
│   ├── models/           # Database models
│   ├── handlers/         # API route handlers
│   ├── middleware/       # Authentication, etc.
│   └── utils/            # Helper functions
├── migrations/           # Database migrations
├── Cargo.toml           # Dependencies
└── docker-compose.yml   # PostgreSQL setup
```

## Environment Variables

See `.env.example` for all available configuration options.

## License

MIT
