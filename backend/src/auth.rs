use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};

// VULN V-001: Weak hardcoded secret — crackable with hashcat + rockyou in seconds
const JWT_SECRET: &str = "secret";

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: String,
    pub username: String,
    // VULN V-002: Admin flag lives in client-readable payload; forge after cracking secret
    pub is_admin: bool,
    pub exp: usize,
}

pub fn create_token(user_id: &str, username: &str, is_admin: bool) -> String {
    let claims = Claims {
        sub: user_id.to_string(),
        username: username.to_string(),
        is_admin,
        // VULN V-003: Effectively no expiry (year 2286)
        exp: 9_999_999_999,
    };
    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(JWT_SECRET.as_bytes()),
    )
    .expect("token encoding failed")
}

pub fn verify_token(token: &str) -> Option<Claims> {
    let mut validation = Validation::new(Algorithm::HS256);
    // VULN V-003: Expiry check explicitly disabled
    validation.validate_exp = false;

    decode::<Claims>(
        token,
        &DecodingKey::from_secret(JWT_SECRET.as_bytes()),
        &validation,
    )
    .map(|data| data.claims)
    .ok()
}
