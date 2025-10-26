# SnipKit Backend - Learning Documentation

## Overview

This directory contains detailed educational documentation explaining every aspect of the SnipKit backend implementation in Rust.

## Documentation Structure

Read these documents in order for the best learning experience:

### 1. [Architecture Overview](./01-ARCHITECTURE-OVERVIEW.md)
**Start here!** Understand the big picture before diving into details.

**Topics covered:**
- High-level system architecture
- Project structure and organization
- Key technologies (Axum, SQLx, Tokio)
- Core concepts and design patterns
- Request flow through the system

**Time to read:** 15-20 minutes

---

### 2. [Main Application](./02-MAIN-APPLICATION.md)
Deep dive into `main.rs` - the entry point of the application.

**Topics covered:**
- Module system and imports
- Application state management
- Async runtime with Tokio
- Database connection pooling
- Middleware configuration
- Router setup and route definitions
- Server startup process

**Time to read:** 30-40 minutes

---

### 3. [Models](./03-MODELS.md)
Understanding data structures and type safety.

**Topics covered:**
- Rust traits and derives
- User, Snippet, and ApiKey models
- Request and response types
- Option types for nullable fields
- DateTime handling with chrono
- Validation with validator crate
- Type safety benefits

**Time to read:** 25-35 minutes

---

### 4. [Handlers](./04-HANDLERS.md)
API endpoint logic and business rules.

**Topics covered:**
- Handler function anatomy
- Axum extractors (State, Path, Json, Auth)
- Create snippet endpoint (detailed walkthrough)
- Get, list, and delete operations
- Database queries with SQLx
- Error handling with `?` operator
- Security considerations
- Performance patterns

**Time to read:** 40-50 minutes

---

### 5. [Middleware](./05-MIDDLEWARE.md)
Authentication system deep dive.

**Topics covered:**
- What is middleware
- Custom extractor pattern
- FromRequestParts trait
- API key authentication flow
- bcrypt for password hashing
- **Security issue and fix** (important!)
- Performance considerations
- Testing authentication

**Time to read:** 30-40 minutes

---

### 6. [Error Handling](./06-ERROR-HANDLING.md)
How errors flow through the application.

**Topics covered:**
- AppError enum and variants
- thiserror derive macro
- Automatic error conversion with `#[from]`
- IntoResponse trait for HTTP responses
- The `?` operator in detail
- Error conversion patterns
- Security: hiding sensitive information
- Best practices and common pitfalls

**Time to read:** 25-35 minutes

---

### 7. [Configuration and Utilities](./07-CONFIG-AND-UTILS.md)
Environment variables and helper functions.

**Topics covered:**
- Config struct and loading
- Environment variable patterns
- Required vs optional configuration
- Type-safe parsing
- nanoid for ID generation
- Security considerations
- Testing configuration
- Production checklist

**Time to read:** 20-30 minutes

---

## Total Learning Time

**Estimated total:** 3-4 hours for complete understanding

**Quick overview:** 30-45 minutes (skim each document)

## Learning Approach

### For Beginners

1. Read documents in order
2. Don't skip the examples
3. Try to understand concepts before moving on
4. Refer back to earlier sections when needed
5. Take breaks between documents

### For Experienced Developers

1. Start with Architecture Overview
2. Skim documents for new concepts
3. Focus on Rust-specific patterns
4. Pay attention to security sections
5. Review error handling and middleware

### For Rust Learners

1. Read all documents thoroughly
2. Pay special attention to:
   - Traits and derives
   - Option and Result types
   - The `?` operator
   - Async/await
   - Ownership and borrowing
3. Try modifying the code
4. Write tests to verify understanding

## Key Concepts to Master

### Rust Fundamentals
- [ ] Ownership, borrowing, and lifetimes
- [ ] Option and Result types
- [ ] Pattern matching
- [ ] Traits and implementations
- [ ] Async/await and futures

### Web Development
- [ ] HTTP methods and status codes
- [ ] RESTful API design
- [ ] Authentication and authorization
- [ ] CORS and security headers
- [ ] Error responses

### Axum Framework
- [ ] Router and routing
- [ ] Extractors (State, Path, Json, etc.)
- [ ] Middleware layers
- [ ] Custom extractors
- [ ] Response types

### Database
- [ ] SQLx and compile-time checking
- [ ] Connection pooling
- [ ] Parameterized queries
- [ ] Migrations
- [ ] Foreign keys and constraints

### Security
- [ ] API key authentication
- [ ] Password hashing with bcrypt
- [ ] SQL injection prevention
- [ ] Rate limiting
- [ ] Hiding sensitive information

## Code Examples

Each document includes:
- ✅ Real code from the project
- ✅ Line-by-line explanations
- ✅ Common patterns and idioms
- ✅ Best practices
- ✅ Common pitfalls to avoid
- ✅ Testing examples

## Hands-On Practice

After reading the documentation:

### 1. Run the Application
```bash
cd backend
docker-compose up -d  # Start PostgreSQL
cp .env.example .env  # Configure environment
cargo run             # Start server
```

### 2. Test Endpoints
```bash
# Health check
curl http://localhost:8000/health

# Create snippet (need API key)
curl -X POST http://localhost:8000/api/snippets \
  -H "Authorization: Bearer YOUR_KEY" \
  -H "Content-Type: application/json" \
  -d '{"code":"console.log(\"hi\")","language":"javascript"}'

# Get snippet
curl http://localhost:8000/api/snippets/SNIPPET_ID
```

### 3. Make Changes

Try these exercises:

**Easy:**
- [ ] Add a new field to Snippet model
- [ ] Change the default port
- [ ] Add a new error variant
- [ ] Modify the health check response

**Medium:**
- [ ] Add pagination to list endpoint
- [ ] Implement snippet search
- [ ] Add rate limiting
- [ ] Create a new endpoint

**Hard:**
- [ ] Add user registration
- [ ] Implement password-protected snippets
- [ ] Add snippet editing
- [ ] Create an admin dashboard

### 4. Write Tests

```rust
#[tokio::test]
async fn test_create_snippet() {
    let state = setup_test_state().await;
    let auth = create_test_user().await;
    
    let payload = CreateSnippetRequest {
        code: "test".to_string(),
        language: "rust".to_string(),
        title: None,
        is_public: Some(true),
        expires_in_hours: None,
    };
    
    let result = create_snippet(
        State(state),
        auth,
        Json(payload)
    ).await;
    
    assert!(result.is_ok());
}
```

## Additional Resources

### Rust Learning
- [The Rust Book](https://doc.rust-lang.org/book/)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
- [Async Book](https://rust-lang.github.io/async-book/)

### Axum
- [Axum Documentation](https://docs.rs/axum/)
- [Axum Examples](https://github.com/tokio-rs/axum/tree/main/examples)

### SQLx
- [SQLx Documentation](https://docs.rs/sqlx/)
- [SQLx GitHub](https://github.com/launchbadge/sqlx)

### PostgreSQL
- [PostgreSQL Tutorial](https://www.postgresqltutorial.com/)
- [PostgreSQL Documentation](https://www.postgresql.org/docs/)

## Getting Help

### Common Issues

**Compilation errors:**
- Check Rust version: `rustc --version` (need 1.70+)
- Update dependencies: `cargo update`
- Clean build: `cargo clean && cargo build`

**Database errors:**
- Check PostgreSQL is running: `docker-compose ps`
- Verify DATABASE_URL in .env
- Run migrations: `sqlx migrate run`

**Runtime errors:**
- Check logs for detailed errors
- Verify environment variables
- Test database connection

### Where to Ask

- Rust Discord: https://discord.gg/rust-lang
- Axum Discussions: https://github.com/tokio-rs/axum/discussions
- Stack Overflow: Tag with `rust`, `axum`, `sqlx`

## Contributing

Found an error or want to improve the documentation?

1. Fix the issue
2. Test your changes
3. Submit a pull request

## Summary

These documents provide a comprehensive guide to understanding the SnipKit backend. By the end, you should understand:

- ✅ How Rust web applications are structured
- ✅ How Axum handles HTTP requests
- ✅ How to work with databases using SQLx
- ✅ How authentication and authorization work
- ✅ How to handle errors properly
- ✅ How to write secure, performant APIs

**Happy learning!** 🦀🚀
