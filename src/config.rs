use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub exchange: ExchangeConfig,
    pub strategy: StrategyConfig,
    pub portfolio: PortfolioConfig,
    pub monitoring: MonitoringConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExchangeConfig {
    pub api_url: String,
    pub ws_url: String,
    pub vault_address: String,
    pub private_key: String,
    pub request_timeout_ms: u64,
    pub connection_pool_size: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StrategyConfig {
    pub asset_id: u32,           // HYPE coin id on Hyperliquid
    pub entry_edge_threshold_bps: f64,  // e.g., 20 bps
    pub exit_edge_threshold_bps: f64,   // e.g., 1 bps
    pub max_leverage: f64,              // e.g., 3.0
    pub min_position_size_usdc: f64,    // e.g., 10
    pub max_position_size_usdc: f64,    // e.g., 100
    pub max_open_positions: u32,        // e.g., 5
    pub alo_timeout_secs: u64,          // e.g., 1800 (30 min)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortfolioConfig {
    pub max_account_risk_percent: f64,  // e.g., 5%
    pub stop_loss_percent: f64,         // e.g., -5%
    pub initial_balance_usdc: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonitoringConfig {
    pub log_level: String,              // e.g., "info", "debug"
    pub metrics_interval_secs: u64,
    pub alert_on_rejection_count: u32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            exchange: ExchangeConfig {
                api_url: "https://api.hyperliquid.xyz".to_string(),
                ws_url: "wss://api.hyperliquid.xyz".to_string(),
                vault_address: "0x0".to_string(),
                private_key: String::new(),
                request_timeout_ms: 5000,
                connection_pool_size: 10,
            },
            strategy: StrategyConfig {
                asset_id: 1,  // HYPE
                entry_edge_threshold_bps: 20.0,
                exit_edge_threshold_bps: 1.0,
                max_leverage: 3.0,
                min_position_size_usdc: 10.0,
                max_position_size_usdc: 100.0,
                max_open_positions: 5,
                alo_timeout_secs: 1800,
            },
            portfolio: PortfolioConfig {
                max_account_risk_percent: 5.0,
                stop_loss_percent: -5.0,
                initial_balance_usdc: 200.0,
            },
            monitoring: MonitoringConfig {
                log_level: "info".to_string(),
                metrics_interval_secs: 60,
                alert_on_rejection_count: 10,
            },
        }
    }
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        dotenv::dotenv().ok();
        let config = config::Config::builder()
            .add_source(config::File::with_name("config/default").required(false))
            .add_source(config::File::with_name("config/local").required(false))
            .add_source(config::environment::Environment::with_prefix("BOT"))
            .build()?;

        Ok(config.try_deserialize()?)
    }
}
