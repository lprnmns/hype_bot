use hyperliquid_arbitraj::config::Config;
use hyperliquid_arbitraj::exchange::ExchangeClient;
use hyperliquid_arbitraj::market::PriceCache;
use hyperliquid_arbitraj::monitoring::init_logging;
use hyperliquid_arbitraj::portfolio::Portfolio;
use hyperliquid_arbitraj::strategy::ArbitrageEngine;
use std::sync::Arc;
use tokio::sync::mpsc;
use tracing::{error, info, warn};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = Config::from_env().unwrap_or_default();

    init_logging(&config.monitoring.log_level);
    info!("🤖 Hyperliquid Arbitraj Bot starting...");
    info!("Config: {:?}", config);

    let price_cache = PriceCache::new();
    let portfolio = Portfolio::new(config.portfolio.initial_balance_usdc);
    let arbitrage_engine = ArbitrageEngine::new(config.strategy.clone(), price_cache.clone());

    let exchange_client = match ExchangeClient::new(config.exchange) {
        Ok(client) => client,
        Err(e) => {
            error!("Failed to initialize exchange client: {}", e);
            return Err(e.into());
        }
    };

    let (tx, _rx) = mpsc::unbounded_channel();

    info!("✅ Bot initialized successfully");
    info!("Initial balance: ${}", config.portfolio.initial_balance_usdc);
    info!("Entry threshold: {} bps", config.strategy.entry_edge_threshold_bps);
    info!("Exit threshold: {} bps", config.strategy.exit_edge_threshold_bps);

    tokio::signal::ctrl_c().await?;
    info!("🛑 Bot shutting down...");

    Ok(())
}
