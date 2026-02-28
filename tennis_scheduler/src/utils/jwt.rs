use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation, errors::Error as JwtError};
use serde::{Deserialize, Serialize};
use std::env;

// Define claims structure for JWT
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: String,        // Subject (player_id)
    pub name: String,       // Player name
    pub email: String,      // Player email
    pub role: String,       // Player role
    pub exp: i64,           // Expiration time
    pub iat: i64,           // Issued at
}

// JWT configuration
pub struct JwtConfig {
    pub secret: String,
    pub expiration: i64, // in seconds
}

impl JwtConfig {
    pub fn from_env() -> Self {
        let secret = env::var("JWT_SECRET").unwrap_or_else(|_| "tennis_scheduler_secret_key_change_in_production".to_string());
        let expiration = env::var("JWT_EXPIRATION")
            .unwrap_or_else(|_| "86400".to_string()) // 24 hours default
            .parse::<i64>()
            .unwrap_or(86400);

        JwtConfig { secret, expiration }
    }
}

// Generate JWT token
pub fn generate_token(player_id: i32, name: &str, email: &str, role: &str) -> Result<String, JwtError> {
    let config = JwtConfig::from_env();
    let now = Utc::now();
    let expires_at = now + Duration::seconds(config.expiration);
    
    let claims = Claims {
        sub: player_id.to_string(),
        name: name.to_string(),
        email: email.to_string(),
        role: role.to_string(),
        exp: expires_at.timestamp(),
        iat: now.timestamp(),
    };

    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(config.secret.as_bytes()),
    )
}

// Validate JWT token
pub fn validate_token(token: &str) -> Result<Claims, JwtError> {
    let config = JwtConfig::from_env();
    
    let token_data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(config.secret.as_bytes()),
        &Validation::default(),
    )?;
    
    Ok(token_data.claims)
} 