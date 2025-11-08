use thiserror::Error;

#[derive(Error, Debug)]
pub enum BotError {
    #[error("Exchange API error: {0}")]
    ExchangeError(String),

    #[error("Order rejection: {0}")]
    OrderRejected(String),

    #[error("WebSocket error: {0}")]
    WebSocketError(String),

    #[error("Configuration error: {0}")]
    ConfigError(String),

    #[error("Position sizing error: {0}")]
    PositionSizingError(String),

    #[error("Market data error: {0}")]
    MarketDataError(String),

    #[error("Auth error: {0}")]
    AuthError(String),

    #[error("Timeout: {0}")]
    Timeout(String),

    #[error("Invalid input: {0}")]
    InvalidInput(String),
}

pub type BotResult<T> = Result<T, BotError>;
