use futures::stream::StreamExt;
use serde::{Deserialize, Serialize};
use tokio::sync::mpsc;
use tokio_tungstenite::{connect_async, tungstenite::Message};
use tracing::{error, info, warn};

use super::Price;
use crate::utils::BotResult;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TradeData {
    pub coin: String,
    pub px: String,
    pub sz: String,
    pub side: String,
    pub time: u64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WebSocketMessage {
    pub channel: String,
    pub data: TradeData,
}

pub struct MarketFeed {
    ws_url: String,
    tx: mpsc::UnboundedSender<(String, Price)>,
}

impl MarketFeed {
    pub fn new(ws_url: String, tx: mpsc::UnboundedSender<(String, Price)>) -> Self {
        Self { ws_url, tx }
    }

    pub async fn connect(&self, coin: &str) -> BotResult<()> {
        let url = url::Url::parse(&self.ws_url)
            .map_err(|e| crate::utils::BotError::WebSocketError(e.to_string()))?;

        let (ws_stream, _) = connect_async(url)
            .await
            .map_err(|e| crate::utils::BotError::WebSocketError(e.to_string()))?;

        info!("WebSocket connected: {}", self.ws_url);

        let subscription = serde_json::json!({
            "method": "subscribe",
            "subscription": {
                "type": "trades",
                "coin": coin
            }
        });

        let message = Message::Text(subscription.to_string());

        let (_, mut read) = ws_stream.split();

        while let Some(msg) = read.next().await {
            match msg {
                Ok(Message::Text(text)) => {
                    if let Err(e) = self.process_message(&text) {
                        warn!("Failed to process message: {}", e);
                    }
                }
                Ok(Message::Close(_)) => {
                    info!("WebSocket closed");
                    break;
                }
                Err(e) => {
                    error!("WebSocket error: {}", e);
                    break;
                }
                _ => {}
            }
        }

        Ok(())
    }

    fn process_message(&self, text: &str) -> BotResult<()> {
        if let Ok(msg) = serde_json::from_str::<WebSocketMessage>(text) {
            if let Ok(price) = msg.data.px.parse::<f64>() {
                let price_data = Price {
                    value: price,
                    timestamp_ms: msg.data.time,
                };
                let _ = self.tx.send((msg.data.coin.clone(), price_data));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_trade_data_parsing() {
        let json = r#"{
            "channel": "trades",
            "data": {
                "coin": "HYPE",
                "px": "1.234",
                "sz": "100",
                "side": "B",
                "time": 1234567890
            }
        }"#;

        let msg: WebSocketMessage = serde_json::from_str(json).unwrap();
        assert_eq!(msg.data.coin, "HYPE");
        assert_eq!(msg.data.px, "1.234");
    }
}
