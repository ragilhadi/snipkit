-- Enable required extensions
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";
CREATE EXTENSION IF NOT EXISTS "pgcrypto";

-- Users table (for dashboard authentication)
CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    email VARCHAR(255) NOT NULL UNIQUE,
    name VARCHAR(255),
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    last_login_at TIMESTAMP WITH TIME ZONE
);

CREATE INDEX idx_users_email ON users(email);

-- API Keys table
CREATE TABLE api_keys (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    key_hash VARCHAR(255) NOT NULL UNIQUE,
    key_prefix VARCHAR(10) NOT NULL,
    name VARCHAR(100) NOT NULL DEFAULT 'Default Key',
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    last_used_at TIMESTAMP WITH TIME ZONE,
    rate_limit_per_day INTEGER DEFAULT 50,
    is_active BOOLEAN DEFAULT true,
    
    CONSTRAINT unique_user_key_name UNIQUE(user_id, name)
);

CREATE INDEX idx_api_keys_hash ON api_keys(key_hash);
CREATE INDEX idx_api_keys_user ON api_keys(user_id);
CREATE INDEX idx_api_keys_active ON api_keys(is_active) WHERE is_active = true;

-- Snippets table
CREATE TABLE snippets (
    id VARCHAR(12) PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    api_key_id UUID NOT NULL REFERENCES api_keys(id) ON DELETE CASCADE,
    
    title VARCHAR(255),
    code TEXT NOT NULL,
    language VARCHAR(50) NOT NULL,
    
    is_public BOOLEAN DEFAULT true,
    password_hash VARCHAR(255),
    
    expires_at TIMESTAMP WITH TIME ZONE,
    view_count INTEGER DEFAULT 0,
    
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    
    file_size INTEGER,
    line_count INTEGER
);

CREATE INDEX idx_snippets_user ON snippets(user_id);
CREATE INDEX idx_snippets_api_key ON snippets(api_key_id);
CREATE INDEX idx_snippets_expires ON snippets(expires_at) WHERE expires_at IS NOT NULL;
CREATE INDEX idx_snippets_created ON snippets(created_at DESC);
CREATE INDEX idx_snippets_language ON snippets(language);
CREATE INDEX idx_snippets_public ON snippets(is_public) WHERE is_public = true;

-- Device authorization flow (for CLI login)
CREATE TABLE device_codes (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    device_code VARCHAR(100) NOT NULL UNIQUE,
    user_code VARCHAR(10) NOT NULL UNIQUE,
    user_id UUID REFERENCES users(id) ON DELETE CASCADE,
    
    expires_at TIMESTAMP WITH TIME ZONE NOT NULL,
    authorized_at TIMESTAMP WITH TIME ZONE,
    
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

CREATE INDEX idx_device_codes_device ON device_codes(device_code);
CREATE INDEX idx_device_codes_user_code ON device_codes(user_code);
CREATE INDEX idx_device_codes_expires ON device_codes(expires_at);

-- Snippet views tracking (optional analytics)
CREATE TABLE snippet_views (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    snippet_id VARCHAR(12) NOT NULL REFERENCES snippets(id) ON DELETE CASCADE,
    viewed_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    ip_hash VARCHAR(64),
    user_agent TEXT,
    referer TEXT
);

CREATE INDEX idx_snippet_views_snippet ON snippet_views(snippet_id);
CREATE INDEX idx_snippet_views_date ON snippet_views(viewed_at);

-- Rate limiting (alternative to Redis)
CREATE TABLE rate_limits (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    api_key_id UUID NOT NULL REFERENCES api_keys(id) ON DELETE CASCADE,
    date DATE NOT NULL,
    request_count INTEGER DEFAULT 0,
    
    CONSTRAINT unique_key_date UNIQUE(api_key_id, date)
);

CREATE INDEX idx_rate_limits_key_date ON rate_limits(api_key_id, date);
