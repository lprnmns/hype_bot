# 🤖 Hyperliquid HYPE/USDC Perp-Spot Arbitraj Botu

Ultra-low latency arbitrage trading bot for Hyperliquid HYPE/USDC perpetual-spot spreads.

## 🎯 Stratejisi

- **Arbitraj Tipi**: Perp-Spot Edge Trading
- **Çift Pozisyon**: Perp'de SHORT (2-3x), Spot'ta LONG
- **Giriş Trigger**: Edge > 20 bps
- **Çıkış Trigger**: Edge < 1 bps
- **Min Bakiye**: 100-300 USDC

## 🏗️ Tech Stack

| Component | Teknoloji | Sebep |
|-----------|-----------|-------|
| **Dil** | Rust | Zero-overhead, <100ms latency |
| **Async Runtime** | Tokio | Multi-threaded, work-stealing scheduler |
| **HTTP Client** | Reqwest | Connection pooling, minimal overhead |
| **WebSocket** | Tokio-tungstenite | Native Rust, low-latency |
| **Data Structures** | DashMap | Lock-free concurrent maps |
| **Crypto** | Ed25519-dalek | Hyperliquid order signing |

## 📋 Proje Yapısı

```
src/
├── main.rs              # Entry point
├── lib.rs              # Library exports
├── config.rs           # Configuration management
├── market/
│   ├── price_cache.rs  # Real-time price cache (Arc<DashMap>)
│   └── websocket.rs    # WebSocket market feed
├── exchange/
│   ├── client.rs       # Hyperliquid API client
│   └── orders.rs       # Order types & structures
├── strategy/
│   ├── arbitrage.rs    # Edge calculation & signals
│   └── signals.rs      # Trade signal generation
├── portfolio/
│   ├── position.rs     # Position tracking
│   └── pnl.rs          # P&L calculations
├── monitoring/
│   ├── metrics.rs      # Performance metrics
│   └── logger.rs       # Structured logging
└── utils/
    ├── auth.rs         # Hyperliquid auth signing
    └── errors.rs       # Error types
```

## ⚡ Latency Optimizasyonları

### 1. **Data Flow**
```
WebSocket → Channel → Arc<DashMap> (wait-free reads)
                    ↓
              Edge Calculation (inline, 5ms)
                    ↓
            Order Submission (50ms target)
```

### 2. **Memory Layout**
- Stack allocation for hot path
- Pre-allocated buffers (no GC pauses)
- `parking_lot::Mutex` (faster than std::Mutex)

### 3. **CPU Usage**
- 2 core optimal: 1 core for I/O, 1 core for trading logic
- Tokio work-stealing minimizes context switches

## 🚀 Kullanım

### Local Development

```bash
# 1. Dependencies kurulumu
rustup update

# 2. Config ayarları
cp config/default.toml .env.toml

# 3. Build
cargo build --release

# 4. Run
BOT_EXCHANGE__PRIVATE_KEY=your_key_hex \
BOT_PORTFOLIO__INITIAL_BALANCE_USDC=200 \
cargo run --release
```

### Docker Deployment (Mumbai VM)

```bash
# 1. Docker image build
docker build -f docker/Dockerfile -t hyperliquid-arbitraj .

# 2. Run container
docker run -d \
  -e BOT_EXCHANGE__PRIVATE_KEY=$PRIV_KEY \
  -e BOT_PORTFOLIO__INITIAL_BALANCE_USDC=300 \
  -e RUST_LOG=info \
  --name arbitraj-bot \
  hyperliquid-arbitraj
```

## 🔧 Konfigürasyon

### `config/default.toml`

```toml
[strategy]
entry_edge_threshold_bps = 20.0   # Giriş eşiği
exit_edge_threshold_bps = 1.0     # Çıkış eşiği
max_leverage = 3.0
max_position_size_usdc = 100.0

[portfolio]
initial_balance_usdc = 200.0
max_account_risk_percent = 5.0
```

## 📊 Order Execution Flow

### Entry (IOC - Immediate or Cancel)
```
Edge > 20 bps detected
    ↓
[Perp SHORT @ 2x] [Spot LONG]  (simultaneous IOC)
    ↓
Position opened, tracking begins
```

### Exit (ALO → IOC Fallback)
```
Edge < 1 bps detected
    ↓
[ALO for 30 minutes]
    ↓
If not filled → [IOC cancel both positions]
```

## 📈 Performance Targets

| Metrik | Target |
|--------|--------|
| Entry latency | <50ms |
| Exit latency | <100ms |
| Price update rate | >100/sec |
| Rejection rate | <2% |
| Memory usage | <500MB |
| CPU (per core) | <60% |
| Monthly ROI | 5-15% |

## 🔐 Security

- Private key stored in environment variables (not in code)
- Ed25519 order signing
- Rate limiting built-in
- Circuit breaker on consecutive rejections

## 🧪 Testing

```bash
# Run unit tests
cargo test

# Benchmark edge calculation
cargo bench --bench edge_calculation

# Full test suite with logging
RUST_LOG=debug cargo test -- --nocapture
```

## 📡 Monitoring

### Metrics
```bash
# Real-time stats
watch -n 1 'cargo run --release -- --metrics'
```

- Total trades
- Success rate
- Rejection rate
- Unrealized P&L
- Open positions

### Logs
```
[2024-01-15 14:23:45.123] INFO  Market | Edge calculated: 25.5 bps
[2024-01-15 14:23:45.145] INFO  Strategy | Trade signal: Entry
[2024-01-15 14:23:45.195] INFO  Exchange | Orders submitted successfully
[2024-01-15 14:23:55.234] INFO  Strategy | Trade signal: Exit
```

## 🐛 Troubleshooting

### High Rejection Rate
```
→ Check account margin
→ Verify balance is sufficient
→ Enable circuit breaker mode
```

### Latency Spikes
```
→ Check network to Mumbai
→ Reduce position size (lower margin pressure)
→ Monitor WebSocket connection health
```

### Position Not Filling
```
→ Widen limit price range by 0.5%
→ Check ALO timeout setting (default: 30min)
→ Enable IOC fallback after timeout
```

## 📚 References

- [Hyperliquid API Docs](https://hyperliquid-testnet.gitbook.io/hyperliquid-api-documentation)
- [Tokio Documentation](https://tokio.rs/)
- [Rust Performance Book](https://nnethercote.github.io/perf-book/)

## 📄 License

Proprietary - For personal use only

## 🤝 Contributing

This is a personal trading bot. Modifications for production should:
1. Include comprehensive risk management
2. Have thorough backtesting
3. Be deployed with position limits
4. Include circuit breakers for anomalies

---

**Last Updated**: 2024-01-15  
**Status**: Development / Ready for testnet  
**Author**: Arbitraj Trading Team  
