use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Side {
    #[serde(rename = "buy")]
    Buy,
    #[serde(rename = "sell")]
    Sell,
}

impl Side {
    pub fn is_buy(&self) -> bool {
        matches!(self, Side::Buy)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OrderType {
    #[serde(rename = "limit")]
    Limit,
    #[serde(rename = "ioc")]
    IOC,
    #[serde(rename = "alo")]
    ALO,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Order {
    pub asset: u32,
    #[serde(rename = "isBuy")]
    pub is_buy: bool,
    #[serde(rename = "limitPrice")]
    pub limit_price: String,
    pub sz: String,
    pub reduce_only: Option<bool>,
    pub order_type: Option<String>,
}

impl Order {
    pub fn new(asset: u32, side: Side, limit_price: f64, size: f64) -> Self {
        Self {
            asset,
            is_buy: side.is_buy(),
            limit_price: limit_price.to_string(),
            sz: size.to_string(),
            reduce_only: None,
            order_type: None,
        }
    }

    pub fn with_reduce_only(mut self, reduce_only: bool) -> Self {
        self.reduce_only = Some(reduce_only);
        self
    }

    pub fn with_order_type(mut self, order_type: OrderType) -> Self {
        self.order_type = Some(match order_type {
            OrderType::Limit => "limit",
            OrderType::IOC => "ioc",
            OrderType::ALO => "alo",
        }.to_string());
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderResponse {
    pub status: String,
    pub response: Option<OrderResponseData>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderResponseData {
    pub statuses: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_order_creation() {
        let order = Order::new(1, Side::Buy, 100.5, 10.0);
        assert!(order.is_buy);
        assert_eq!(order.asset, 1);
    }

    #[test]
    fn test_order_builder() {
        let order = Order::new(1, Side::Sell, 100.0, 5.0)
            .with_reduce_only(true)
            .with_order_type(OrderType::IOC);

        assert!(!order.is_buy);
        assert_eq!(order.reduce_only, Some(true));
        assert_eq!(order.order_type, Some("ioc".to_string()));
    }
}
