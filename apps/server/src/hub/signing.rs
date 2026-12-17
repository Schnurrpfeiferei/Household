//! Ed25519 keys and signatures of Hub calls. The instance keeps the secret
//! key; the Hub stores only the public one, so a leak of the Hub's database
//! lets nobody speak for an instance.

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

use crate::protocol::hub::signed_text;

/// The lower-case hex SHA-256 of `bytes`.
pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// A new key pair: the secret key and the public key, each 32 bytes in base64.
pub fn new_key_pair() -> Option<(Zeroizing<String>, String)> {
    let mut seed = Zeroizing::new([0_u8; 32]);
    getrandom::fill(seed.as_mut()).ok()?;
    let key = SigningKey::from_bytes(&seed);
    let public = BASE64.encode(key.verifying_key().as_bytes());
    Some((Zeroizing::new(BASE64.encode(seed.as_ref())), public))
}

fn signing_key(secret: &str) -> Option<SigningKey> {
    let bytes = Zeroizing::new(BASE64.decode(secret).ok()?);
    let seed: Zeroizing<[u8; 32]> = Zeroizing::new(bytes.as_slice().try_into().ok()?);
    Some(SigningKey::from_bytes(&seed))
}

/// The public key of a secret key, in base64.
pub fn public_key_of(secret: &str) -> Option<String> {
    signing_key(secret).map(|key| BASE64.encode(key.verifying_key().as_bytes()))
}

fn verifying_key(public: &str) -> Option<VerifyingKey> {
    let bytes: [u8; 32] = BASE64.decode(public).ok()?.try_into().ok()?;
    VerifyingKey::from_bytes(&bytes).ok()
}

/// Whether `public` is an Ed25519 public key in base64.
pub fn valid_public_key(public: &str) -> bool {
    verifying_key(public).is_some()
}

/// The signature of a call, in base64.
pub fn sign(secret: &str, method: &str, time_ms: u64, nonce: &str, body: &[u8]) -> Option<String> {
    let key = signing_key(secret)?;
    let text = signed_text(method, time_ms, nonce, &sha256_hex(body));
    Some(BASE64.encode(key.sign(text.as_bytes()).to_bytes()))
}

/// Whether `signature` is the signature of this call by the owner of `public`.
pub fn verify(
    public: &str,
    method: &str,
    time_ms: u64,
    nonce: &str,
    body: &[u8],
    signature: &str,
) -> bool {
    let Some(key) = verifying_key(public) else {
        return false;
    };
    let Ok(bytes) = BASE64.decode(signature) else {
        return false;
    };
    let Ok(signature) = Signature::from_slice(&bytes) else {
        return false;
    };
    let text = signed_text(method, time_ms, nonce, &sha256_hex(body));
    key.verify_strict(text.as_bytes(), &signature).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_signature_holds_only_for_its_call() {
        let (secret, public) = new_key_pair().unwrap();
        assert_eq!(public_key_of(&secret).unwrap(), public);
        assert!(valid_public_key(&public));
        let sig = sign(&secret, "status", 1000, "n1", b"{}").unwrap();
        assert!(verify(&public, "status", 1000, "n1", b"{}", &sig));
        assert!(!verify(&public, "verify", 1000, "n1", b"{}", &sig));
        assert!(!verify(&public, "status", 1001, "n1", b"{}", &sig));
        assert!(!verify(&public, "status", 1000, "n2", b"{}", &sig));
        assert!(!verify(&public, "status", 1000, "n1", b"{ }", &sig));
        let (_, other) = new_key_pair().unwrap();
        assert!(!verify(&other, "status", 1000, "n1", b"{}", &sig));
        assert!(!verify(&public, "status", 1000, "n1", b"{}", "nonsense"));
    }

    #[test]
    fn keys_that_are_not_keys_are_refused() {
        assert!(!valid_public_key("abc"));
        assert!(!valid_public_key(""));
        assert!(sign("abc", "status", 1, "n", b"").is_none());
    }
}
