// domain/value_objects.rs
//
// device_id is entered by user as 8-digit hex (32-bit uint).
// First 8 bits (upper byte) = type_id.
//   0x01 = Hub
//   0x02 = Switch
//   0x03 = Solenoid
//
// Topic counter: base62 string, when all base62 chars exhausted prefix with ศ

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeviceType {
    Hub      = 0x01,
    Switch   = 0x02,
    Solenoid = 0x03,
    Unknown,
}

impl From<u8> for DeviceType {
    fn from(v: u8) -> Self {
        match v {
            0x01 => DeviceType::Hub,
            0x02 => DeviceType::Switch,
            0x03 => DeviceType::Solenoid,
            _    => DeviceType::Unknown,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceId {
    /// Raw 8-digit uppercase hex, e.g. "1244ACBD"
    pub hex: String,
    /// Parsed 32-bit integer
    pub raw: u32,
    /// Upper 8 bits = type_id
    pub type_id: DeviceType,
}

#[derive(Debug, Error)]
pub enum DeviceIdError {
    #[error("device_id must be exactly 8 hex digits")]
    InvalidLength,
    #[error("device_id contains non-hex characters: {0}")]
    ParseError(String),
}

impl DeviceId {
    pub fn from_hex(hex: &str) -> Result<Self, DeviceIdError> {
        let s = hex.trim().to_uppercase();
        if s.len() != 8 {
            return Err(DeviceIdError::InvalidLength);
        }
        let raw = u32::from_str_radix(&s, 16)
            .map_err(|e| DeviceIdError::ParseError(e.to_string()))?;
        let type_byte = (raw >> 24) as u8;
        Ok(Self { hex: s, raw, type_id: DeviceType::from(type_byte) })
    }

    /// Returns binary string representation (32 bits)
    pub fn to_bin_str(&self) -> String {
        format!("{:032b}", self.raw)
    }
}

// ── Topic generation ──────────────────────────────────────────────────────────
const BASE62: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
const BASE62_MAX: u64 = 62_u64.pow(8); // 8-char topic space ~ 218 trillion

/// Convert a monotone counter to a base62 topic.
/// When counter >= BASE62_MAX, prefix with ศ and reset cycle.
pub fn counter_to_topic(counter: u64) -> String {
    let cycle    = counter / BASE62_MAX;
    let position = counter % BASE62_MAX;
    let prefix   = if cycle == 0 { String::new() } else { "ศ".repeat(cycle as usize) };
    let mut n    = position;
    let mut chars = Vec::with_capacity(8);
    for _ in 0..8 {
        chars.push(BASE62[(n % 62) as usize] as char);
        n /= 62;
    }
    chars.reverse();
    format!("{}{}", prefix, chars.iter().collect::<String>())
}
