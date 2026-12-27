//! RFC 7519 HS256 JSON Web Token encoding and verification.
//!
//! Uses constant-time HMAC-SHA256 verification and strict header (`alg: "HS256"`)
//! plus expiration (`exp`) checking with zero external JWT crate dependencies.

use std::fmt;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use hmac::{Hmac, KeyInit, Mac};
use serde::{Deserialize, Serialize};
use sha2::Sha256;

/// Standard JWT claims issued by Taoh's JWT authentication helpers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JwtClaims {
    /// Subject identifier (typically the authenticated user ID).
    pub sub: String,
    /// Expiration timestamp in Unix seconds.
    pub exp: u64,
    /// Issued-at timestamp in Unix seconds.
    pub iat: u64,
    /// Token purpose (`"access"` or `"refresh"`).
    pub token_type: String,
    /// Unique token identifier.
    pub jti: String,
    /// Optional role names attached to the subject.
    #[serde(default)]
    pub roles: Vec<String>,
}

/// Errors returned while encoding or verifying a JWT.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JwtError {
    /// The secret key was empty.
    EmptySecret,
    /// The token did not have three dot-separated segments.
    InvalidFormat,
    /// The JWT header could not be decoded or did not use `HS256`.
    InvalidHeader,
    /// The HMAC-SHA256 signature did not match.
    InvalidSignature,
    /// The claims payload could not be decoded as JSON.
    InvalidClaims,
    /// The token's `exp` timestamp is in the past.
    Expired,
    /// The token's `token_type` did not match the expected type.
    InvalidTokenType,
}

impl fmt::Display for JwtError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptySecret => f.write_str("JWT secret key must not be empty"),
            Self::InvalidFormat => f.write_str("invalid JWT format"),
            Self::InvalidHeader => f.write_str("invalid or unsupported JWT header"),
            Self::InvalidSignature => f.write_str("invalid JWT signature"),
            Self::InvalidClaims => f.write_str("invalid JWT claims payload"),
            Self::Expired => f.write_str("JWT token has expired"),
            Self::InvalidTokenType => f.write_str("unexpected JWT token type"),
        }
    }
}

impl std::error::Error for JwtError {}

#[derive(Serialize, Deserialize)]
struct JwtHeader {
    alg: String,
    typ: String,
}

fn sign_input(secret: &[u8], signing_input: &str) -> Result<Vec<u8>, JwtError> {
    let mut mac = Hmac::<Sha256>::new_from_slice(secret).map_err(|_| JwtError::EmptySecret)?;
    mac.update(signing_input.as_bytes());
    Ok(mac.finalize().into_bytes().to_vec())
}

/// Encodes `claims` into an HS256 JWT signed with `secret`.
///
/// # Errors
///
/// Returns [`JwtError::EmptySecret`] if `secret` is empty or [`JwtError::InvalidClaims`]
/// if serialization fails.
pub fn encode_hs256(claims: &JwtClaims, secret: &[u8]) -> Result<String, JwtError> {
    if secret.is_empty() {
        return Err(JwtError::EmptySecret);
    }

    let header = JwtHeader {
        alg: "HS256".to_owned(),
        typ: "JWT".to_owned(),
    };
    let header_json = serde_json::to_vec(&header).map_err(|_| JwtError::InvalidHeader)?;
    let claims_json = serde_json::to_vec(claims).map_err(|_| JwtError::InvalidClaims)?;

    let header_b64 = URL_SAFE_NO_PAD.encode(header_json);
    let claims_b64 = URL_SAFE_NO_PAD.encode(claims_json);
    let signing_input = format!("{header_b64}.{claims_b64}");

    let signature = sign_input(secret, &signing_input)?;
    let sig_b64 = URL_SAFE_NO_PAD.encode(signature);

    Ok(format!("{signing_input}.{sig_b64}"))
}

/// Verifies an HS256 JWT's header, constant-time HMAC-SHA256 signature, and expiration
/// against `now_unix_secs`.
///
/// # Errors
///
/// Returns a [`JwtError`] when the token is malformed, uses a different algorithm,
/// has an invalid signature, or has expired.
pub fn decode_hs256(token: &str, secret: &[u8], now_unix_secs: u64) -> Result<JwtClaims, JwtError> {
    if secret.is_empty() {
        return Err(JwtError::EmptySecret);
    }

    let mut parts = token.split('.');
    let (Some(header_b64), Some(claims_b64), Some(sig_b64), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(JwtError::InvalidFormat);
    };

    let header_bytes = URL_SAFE_NO_PAD
        .decode(header_b64)
        .map_err(|_| JwtError::InvalidHeader)?;
    let header: JwtHeader = serde_json::from_slice(&header_bytes).map_err(|_| JwtError::InvalidHeader)?;
    if header.alg != "HS256" {
        return Err(JwtError::InvalidHeader);
    }

    let provided_sig = URL_SAFE_NO_PAD
        .decode(sig_b64)
        .map_err(|_| JwtError::InvalidSignature)?;
    let signing_input = format!("{header_b64}.{claims_b64}");
    let mut mac = Hmac::<Sha256>::new_from_slice(secret).map_err(|_| JwtError::EmptySecret)?;
    mac.update(signing_input.as_bytes());
    mac.verify_slice(&provided_sig)
        .map_err(|_| JwtError::InvalidSignature)?;

    let claims_bytes = URL_SAFE_NO_PAD
        .decode(claims_b64)
        .map_err(|_| JwtError::InvalidClaims)?;
    let claims: JwtClaims = serde_json::from_slice(&claims_bytes).map_err(|_| JwtError::InvalidClaims)?;

    if claims.exp <= now_unix_secs {
        return Err(JwtError::Expired);
    }

    Ok(claims)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_claims(exp: u64) -> JwtClaims {
        JwtClaims {
            sub: "42".to_owned(),
            exp,
            iat: 1_700_000_000,
            token_type: "access".to_owned(),
            jti: "tok-123".to_owned(),
            roles: vec!["admin".to_owned()],
        }
    }

    #[test]
    fn encodes_and_verifies_valid_hs256_token() {
        let secret = b"super-secret-jwt-key-for-tests";
        let claims = sample_claims(1_800_000_000);
        let token = encode_hs256(&claims, secret).unwrap();

        let decoded = decode_hs256(&token, secret, 1_750_000_000).unwrap();
        assert_eq!(decoded, claims);
    }

    #[test]
    fn rejects_tampered_and_expired_tokens() {
        let secret = b"super-secret-jwt-key-for-tests";
        let claims = sample_claims(1_700_000_100);
        let token = encode_hs256(&claims, secret).unwrap();

        assert_eq!(
            decode_hs256(&token, b"wrong-secret", 1_700_000_010),
            Err(JwtError::InvalidSignature)
        );
        assert_eq!(
            decode_hs256(&token, secret, 1_700_000_100),
            Err(JwtError::Expired)
        );
        assert_eq!(
            decode_hs256("not.a.valid.jwt", secret, 1_700_000_010),
            Err(JwtError::InvalidFormat)
        );
    }
}
