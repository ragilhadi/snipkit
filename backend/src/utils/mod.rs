use nanoid::nanoid;

pub fn generate_snippet_id() -> String {
    // Generate a 12-character ID using nanoid
    nanoid!(12)
}

pub fn generate_api_key() -> String {
    // Generate a 32-character API key
    nanoid!(32)
}
