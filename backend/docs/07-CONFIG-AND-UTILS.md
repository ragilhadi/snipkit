# Configuration and Utilities - Deep Dive

## Configuration (config.rs)

### Overview

Configuration management loads settings from environment variables and validates them at startup.

### The Config Struct

```rust
#[derive(Clone, Debug)]
pub struct Config {
    pub database_url: String,
    pub port: u16,
    pub host: String,
    pub jwt_secret: String,
    pub frontend_url: String,
    pub cors_origins: Vec<String>,
    pub max_snippet_size: usize,
    pub default_rate_limit: i32,
}
```

**Derive traits:**
- `Clone` - Can be copied (cheap, just strings and numbers)
- `Debug` - Can print for debugging (but be careful with secrets!)

**Field types:**

1. **`String`** - Owned, heap-allocated
   - `database_url`, `host`, `jwt_secret`, `frontend_url`
   - Can be any length
   - UTF-8 encoded

2. **`u16`** - Unsigned 16-bit integer
   - `port` - Range: 0-65535
   - Perfect for port numbers
   - Smaller than `i32` or `usize`

3. **`Vec<String>`** - Dynamic array of strings
   - `cors_origins` - Multiple allowed origins
   - Can grow/shrink
   - Heap allocated

4. **`usize`** - Pointer-sized unsigned integer
   - `max_snippet_size` - Byte count
   - Platform-dependent (32 or 64 bit)
   - Used for sizes and indices

5. **`i32`** - Signed 32-bit integer
   - `default_rate_limit` - Count
   - Matches PostgreSQL INTEGER type

### Loading Configuration

```rust
impl Config {
    pub fn from_env() -> Result<Self, anyhow::Error> {
        Ok(Config {
            database_url: env::var("DATABASE_URL")
                .expect("DATABASE_URL must be set"),
            port: env::var("PORT")
                .unwrap_or_else(|_| "8000".to_string())
                .parse()?,
            // ... more fields
        })
    }
}
```

### Pattern 1: Required Environment Variable

```rust
database_url: env::var("DATABASE_URL")
    .expect("DATABASE_URL must be set"),
```

**How it works:**
1. `env::var("DATABASE_URL")` - Returns `Result<String, VarError>`
2. `.expect("...")` - Unwraps or panics with message
3. Panic = program crashes immediately

**When to use:**
- Critical configuration
- App can't run without it
- Fail fast at startup

**Example:**
```bash
# Missing DATABASE_URL
$ cargo run
thread 'main' panicked at 'DATABASE_URL must be set'
```

### Pattern 2: Optional with Default

```rust
port: env::var("PORT")
    .unwrap_or_else(|_| "8000".to_string())
    .parse()?,
```

**How it works:**
1. `env::var("PORT")` - Returns `Result<String, VarError>`
2. `.unwrap_or_else(|_| "8000".to_string())` - Use default if missing
3. `.parse()?` - Convert string to `u16`, propagate error if invalid

**Why `unwrap_or_else` vs `unwrap_or`:**
```rust
// unwrap_or - Always evaluates default
.unwrap_or("8000".to_string())  // Allocates even if not needed

// unwrap_or_else - Lazy evaluation
.unwrap_or_else(|_| "8000".to_string())  // Only allocates if needed
```

**Parsing:**
```rust
"8000".parse::<u16>()  // Ok(8000)
"abc".parse::<u16>()   // Err(ParseIntError)
"70000".parse::<u16>() // Err (out of range)
```

### Pattern 3: Parsing with Error Propagation

```rust
max_snippet_size: env::var("MAX_SNIPPET_SIZE")
    .unwrap_or_else(|_| "1048576".to_string())
    .parse()?,
```

**The `?` operator:**
- If parse succeeds: unwraps value
- If parse fails: returns error from function
- Error type: `anyhow::Error` (from function signature)

**Type inference:**
```rust
// Rust infers type from struct field
pub max_snippet_size: usize,

// So .parse() knows to parse as usize
.parse()?  // parse::<usize>()
```

### Pattern 4: Splitting Strings

```rust
cors_origins: env::var("CORS_ORIGINS")
    .unwrap_or_else(|_| "http://localhost:5173".to_string())
    .split(',')
    .map(|s| s.trim().to_string())
    .collect(),
```

**Step by step:**

1. **Get env var or default**
   ```rust
   "http://localhost:5173,http://localhost:5174"
   ```

2. **`.split(',')`** - Split by comma
   ```rust
   ["http://localhost:5173", "http://localhost:5174"]
   ```
   - Returns iterator
   - Lazy (doesn't allocate yet)

3. **`.map(|s| s.trim().to_string())`** - Transform each
   ```rust
   |s| s.trim()           // Remove whitespace
       .to_string()       // Convert &str to String
   ```
   - `trim()` removes leading/trailing whitespace
   - `to_string()` creates owned String

4. **`.collect()`** - Collect into Vec
   ```rust
   Vec<String>
   ```
   - Type inferred from struct field
   - Allocates and fills vector

**Why this pattern:**
- Allows comma-separated values in env var
- Handles spaces: `"url1, url2, url3"`
- Flexible configuration

## Utilities (utils/mod.rs)

### ID Generation

```rust
use nanoid::nanoid;

pub fn generate_snippet_id() -> String {
    nanoid!(12)
}

pub fn generate_api_key() -> String {
    nanoid!(32)
}
```

### What is nanoid?

**nanoid** is a tiny, secure, URL-friendly unique string ID generator.

**Characteristics:**
- URL-safe characters: `A-Za-z0-9_-`
- Cryptographically secure random
- Collision-resistant
- Compact (shorter than UUID)

**Example outputs:**
```rust
nanoid!(12)  // "V1StGXR8_Z5j"
nanoid!(32)  // "YpQtN9XH3uBJNbeM1QYhGK9jQ5X6"
```

### Why nanoid over UUID?

**UUID:**
```
550e8400-e29b-41d4-a716-446655440000  // 36 characters
```

**nanoid:**
```
V1StGXR8_Z5j  // 12 characters
```

**Advantages:**
- Shorter URLs: `snipkit.dev/V1StGXR8_Z5j`
- Still collision-resistant
- URL-safe (no special encoding needed)
- Faster to generate

**Collision probability:**
- 12 characters: ~1 million IDs needed for 1% collision chance
- 32 characters: Astronomically unlikely

### Usage in Application

**Snippet IDs:**
```rust
let id = generate_snippet_id();  // "V1StGXR8_Z5j"
// Used in URLs: https://snipkit.dev/V1StGXR8_Z5j
```

**API Keys:**
```rust
let key = generate_api_key();  // "YpQtN9XH3uBJNbeM1QYhGK9jQ5X6"
// Longer for security
// Prefix added: "sk_YpQtN9XH3uBJNbeM1QYhGK9jQ5X6"
```

### Security Considerations

**Cryptographically secure:**
- Uses OS random number generator
- Unpredictable
- Can't guess next ID

**URL-safe:**
- No special characters
- No encoding needed
- Works in all contexts

**Collision-resistant:**
- Probability decreases exponentially with length
- 12 chars sufficient for millions of snippets
- 32 chars sufficient for billions of keys

## Environment Variables Best Practices

### 1. Use .env for Development

```bash
# .env (not committed to git)
DATABASE_URL=postgres://localhost/snipkit_dev
JWT_SECRET=dev-secret-change-in-production
PORT=8000
```

**Why:**
- Easy local development
- Different per developer
- Secrets not in code

### 2. Use .env.example for Documentation

```bash
# .env.example (committed to git)
DATABASE_URL=postgres://user:password@localhost:5432/snipkit_db
JWT_SECRET=your-secret-key-change-this-in-production
PORT=8000
```

**Why:**
- Shows required variables
- Documents format
- No actual secrets

### 3. Validate at Startup

```rust
pub fn from_env() -> Result<Self, anyhow::Error> {
    // Fails immediately if config invalid
    // Better than failing during first request
}
```

**Why:**
- Fail fast
- Clear error messages
- Prevents runtime surprises

### 4. Type-Safe Configuration

```rust
// Good: Type-safe
pub port: u16,

// Bad: Stringly-typed
pub port: String,
```

**Why:**
- Compiler catches errors
- Can't use invalid values
- Self-documenting

## Configuration Patterns

### Pattern 1: Required vs Optional

```rust
// Required - panic if missing
.expect("MUST be set")

// Optional - use default
.unwrap_or_else(|_| "default".to_string())
```

### Pattern 2: Parsing with Validation

```rust
port: env::var("PORT")
    .unwrap_or_else(|_| "8000".to_string())
    .parse()
    .map_err(|_| anyhow::anyhow!("Invalid PORT"))?,
```

**Custom error message:**
- More helpful than default parse error
- Tells user which variable is wrong

### Pattern 3: Computed Values

```rust
impl Config {
    pub fn database_pool_size(&self) -> u32 {
        if self.is_production() {
            20
        } else {
            5
        }
    }
    
    pub fn is_production(&self) -> bool {
        env::var("ENVIRONMENT")
            .unwrap_or_default()
            == "production"
    }
}
```

**Why:**
- Derive settings from environment
- Keep logic in one place
- Easy to change

## Testing Configuration

### Unit Test Example

```rust
#[test]
fn test_config_parsing() {
    env::set_var("DATABASE_URL", "postgres://localhost/test");
    env::set_var("PORT", "3000");
    
    let config = Config::from_env().unwrap();
    
    assert_eq!(config.port, 3000);
    assert_eq!(config.database_url, "postgres://localhost/test");
}
```

### Test Missing Required Variable

```rust
#[test]
#[should_panic(expected = "DATABASE_URL must be set")]
fn test_missing_database_url() {
    env::remove_var("DATABASE_URL");
    Config::from_env().unwrap();
}
```

### Test Invalid Value

```rust
#[test]
fn test_invalid_port() {
    env::set_var("PORT", "invalid");
    
    let result = Config::from_env();
    assert!(result.is_err());
}
```

## Common Pitfalls

### Pitfall 1: Secrets in Debug Output

```rust
// Bad: Prints JWT_SECRET
println!("{:?}", config);

// Good: Don't derive Debug, or implement custom
impl Debug for Config {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.debug_struct("Config")
            .field("port", &self.port)
            .field("jwt_secret", &"***")  // Redacted
            .finish()
    }
}
```

### Pitfall 2: Not Validating Early

```rust
// Bad: Validate on first use
fn handler(state: State<AppState>) {
    let max_size = state.config.max_snippet_size;
    if max_size == 0 {
        panic!("Invalid config!");
    }
}

// Good: Validate at startup
impl Config {
    pub fn from_env() -> Result<Self, anyhow::Error> {
        let config = /* ... */;
        
        if config.max_snippet_size == 0 {
            return Err(anyhow::anyhow!("max_snippet_size must be > 0"));
        }
        
        Ok(config)
    }
}
```

### Pitfall 3: Hardcoded Values

```rust
// Bad: Hardcoded
const MAX_SIZE: usize = 1048576;

// Good: Configurable
pub max_snippet_size: usize,
```

**Why:**
- Different environments need different values
- Can't change without recompiling
- Not flexible

## Key Takeaways

### Configuration

1. **Load from environment** - 12-factor app pattern
2. **Validate at startup** - Fail fast with clear errors
3. **Type-safe** - Use appropriate types, not strings
4. **Required vs optional** - Use `expect` vs `unwrap_or_else`
5. **Document with .env.example** - Show required variables

### Utilities

1. **nanoid for IDs** - Short, secure, URL-safe
2. **Different lengths** - 12 for snippets, 32 for keys
3. **Cryptographically secure** - Can't predict or guess
4. **Collision-resistant** - Safe for millions of IDs

## Production Checklist

- [ ] All required env vars documented in .env.example
- [ ] Secrets not in code or version control
- [ ] Configuration validated at startup
- [ ] Appropriate defaults for optional values
- [ ] Secrets redacted in logs
- [ ] Different configs for dev/staging/prod
- [ ] Environment-specific settings (pool size, timeouts)

## Next Steps

You've now completed all the core backend documentation! You understand:

1. ✅ Architecture and patterns
2. ✅ Application entry point
3. ✅ Data models and types
4. ✅ API handlers and logic
5. ✅ Authentication middleware
6. ✅ Error handling
7. ✅ Configuration and utilities

**To continue learning:**
- Try running the application
- Make changes and see what breaks
- Add new endpoints
- Write tests
- Deploy to production
- Monitor and debug issues

**Additional topics to explore:**
- Database migrations (see migrations/ folder)
- Testing strategies
- Performance optimization
- Deployment with Docker
- Monitoring and observability
