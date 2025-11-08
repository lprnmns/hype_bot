use ed25519_dalek::{SigningKey, SignedMessage};
use hex::FromHex;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::str::FromStr;

use super::errors::{BotError, BotResult};

pub struct HyperliquidAuth {
    signing_key: SigningKey,
}

impl HyperliquidAuth {
    pub fn new(private_key_hex: &str) -> BotResult<Self> {
        let private_key_bytes = Vec::from_hex(private_key_hex)
            .map_err(|_| BotError::AuthError("Invalid hex private key".to_string()))?;

        if private_key_bytes.len() != 32 {
            return Err(BotError::AuthError(
                "Private key must be 32 bytes".to_string(),
            ));
        }

        let mut key_bytes = [0u8; 32];
        key_bytes.copy_from_slice(&private_key_bytes);

        let signing_key = SigningKey::from_bytes(&key_bytes);
        Ok(Self { signing_key })
    }

    pub fn get_vault_address(&self) -> String {
        let public_key = self.signing_key.verifying_key();
        let public_bytes = public_key.as_bytes();
        format!("0x{}", hex::encode(public_bytes))
    }

    pub fn sign_order_payload(&self, payload: &serde_json::Value) -> BotResult<String> {
        let payload_str = serde_json::to_string(payload)
            .map_err(|e| BotError::AuthError(format!("Failed to serialize payload: {}", e)))?;

        let mut hasher = Sha256::new();
        hasher.update(payload_str.as_bytes());
        let hash = hasher.finalize();

        let signature = self.signing_key.sign(&hash);
        Ok(hex::encode(signature.to_bytes()))
    }

    pub fn create_order_request(
        &self,
        orders: Vec<serde_json::Value>,
    ) -> BotResult<serde_json::Value> {
        let payload = json!({
            "action": "order",
            "vaultAddress": self.get_vault_address(),
            "orders": orders,
        });

        let signature = self.sign_order_payload(&payload)?;

        Ok(json!({
            "action": "order",
            "vaultAddress": self.get_vault_address(),
            "orders": orders,
            "signature": signature,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_private_key() {
        let key_hex = "0".repeat(64);
        let auth = HyperliquidAuth::new(&key_hex);
        assert!(auth.is_ok());
    }

    #[test]
    fn test_invalid_private_key() {
        let auth = HyperliquidAuth::new("invalid");
        assert!(auth.is_err());
    }
}
