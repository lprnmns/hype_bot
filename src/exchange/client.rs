use reqwest::Client;
use serde_json::json;
use std::sync::Arc;
use std::time::Duration;
use tracing::{debug, info, warn};

use super::orders::{Order, OrderResponse};
use crate::config::ExchangeConfig;
use crate::utils::{BotError, BotResult, HyperliquidAuth};

pub struct ExchangeClient {
    client: Client,
    config: ExchangeConfig,
    auth: Arc<HyperliquidAuth>,
}

impl ExchangeClient {
    pub fn new(config: ExchangeConfig) -> BotResult<Self> {
        let auth = HyperliquidAuth::new(&config.private_key)?;

        let client = Client::builder()
            .timeout(Duration::from_millis(config.request_timeout_ms))
            .pool_max_idle_per_host(config.connection_pool_size)
            .build()
            .map_err(|e| BotError::ExchangeError(e.to_string()))?;

        Ok(Self {
            client,
            config,
            auth: Arc::new(auth),
        })
    }

    pub async fn submit_orders(&self, orders: Vec<Order>) -> BotResult<OrderResponse> {
        let request = self.auth.create_order_request(
            orders
                .iter()
                .map(|o| {
                    json!({
                        "asset": o.asset,
                        "isBuy": o.is_buy,
                        "limitPrice": o.limit_price,
                        "sz": o.sz,
                        "reduceOnly": o.reduce_only.unwrap_or(false),
                        "orderType": o.order_type.clone().unwrap_or_else(|| "limit".to_string())
                    })
                })
                .collect(),
        )?;

        debug!("Submitting orders: {:?}", orders);

        let response = self
            .client
            .post(format!("{}/exchange/v1/order", self.config.api_url))
            .json(&request)
            .send()
            .await
            .map_err(|e| BotError::ExchangeError(format!("Request failed: {}", e)))?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response
                .text()
                .await
                .unwrap_or_else(|_| "unknown error".to_string());
            return Err(BotError::ExchangeError(format!(
                "HTTP {}: {}",
                status, text
            )));
        }

        let order_response: OrderResponse = response
            .json()
            .await
            .map_err(|e| BotError::ExchangeError(format!("Failed to parse response: {}", e)))?;

        if order_response.status != "ok" {
            warn!(
                "Order rejection: {}",
                order_response.error.clone().unwrap_or_default()
            );
            return Err(BotError::OrderRejected(
                order_response.error.unwrap_or_else(|| "Unknown error".to_string()),
            ));
        }

        info!("Orders submitted successfully");
        Ok(order_response)
    }

    pub async fn get_account_balance(&self) -> BotResult<f64> {
        let response = self
            .client
            .get(format!("{}/exchange/v1/account", self.config.api_url))
            .send()
            .await
            .map_err(|e| BotError::ExchangeError(e.to_string()))?;

        let data: serde_json::Value = response
            .json()
            .await
            .map_err(|e| BotError::ExchangeError(e.to_string()))?;

        let balance = data["balance"]
            .as_str()
            .and_then(|s| s.parse::<f64>().ok())
            .ok_or_else(|| BotError::MarketDataError("Invalid balance response".to_string()))?;

        Ok(balance)
    }

    pub async fn get_open_positions(&self) -> BotResult<Vec<serde_json::Value>> {
        let response = self
            .client
            .get(format!(
                "{}/exchange/v1/positions",
                self.config.api_url
            ))
            .send()
            .await
            .map_err(|e| BotError::ExchangeError(e.to_string()))?;

        let positions: Vec<serde_json::Value> = response
            .json()
            .await
            .map_err(|e| BotError::ExchangeError(e.to_string()))?;

        Ok(positions)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_client_creation() {
        let config = ExchangeConfig {
            api_url: "https://api.hyperliquid.xyz".to_string(),
            ws_url: "wss://api.hyperliquid.xyz".to_string(),
            vault_address: "0x0".to_string(),
            private_key: "0".repeat(64),
            request_timeout_ms: 5000,
            connection_pool_size: 10,
        };

        let client = ExchangeClient::new(config);
        assert!(client.is_ok());
    }
}
