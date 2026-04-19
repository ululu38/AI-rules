// application/auth_service.rs
//
// Issues two kinds of tokens:
//  1. static_token  – HMAC(device_id_hex + JWT_SECRET), permanent, 1 per device
//  2. user_token    – Standard JWT for frontend users

use anyhow::Result;
use hmac::{Hmac, Mac};
use sha2::Sha256;
use hex;
use jsonwebtoken::{encode, decode, Header, Algorithm, EncodingKey, DecodingKey, Validation};
use serde::{Deserialize, Serialize};
use chrono::{Utc, Duration};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize)]
pub struct UserClaims {
    pub sub:     String,   // user uuid
    pub exp:     usize,
}

fn secret() -> String {
    std::env::var("JWT_SECRET").unwrap_or("changeme".into())
}

/// Permanent device token: HMAC-SHA256(device_id_hex + secret)
pub fn make_static_token(device_id_hex: &str) -> String {
    type HmacSha256 = Hmac<Sha256>;
    let mut mac = HmacSha256::new_from_slice(secret().as_bytes())
        .expect("HMAC key error");
    mac.update(device_id_hex.as_bytes());
    hex::encode(mac.finalize().into_bytes())
}

pub fn verify_static_token(device_id_hex: &str, token: &str) -> bool {
    make_static_token(device_id_hex) == token
}

/// User JWT (7 days)
pub fn make_user_token(user_id: Uuid) -> Result<String> {
    let exp = (Utc::now() + Duration::days(7)).timestamp() as usize;
    let claims = UserClaims { sub: user_id.to_string(), exp };
    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret().as_bytes()),
    )?;
    Ok(token)
}

pub fn verify_user_token(token: &str) -> Result<UserClaims> {
    let data = decode::<UserClaims>(
        token,
        &DecodingKey::from_secret(secret().as_bytes()),
        &Validation::new(Algorithm::HS256),
    )?;
    Ok(data.claims)
}
