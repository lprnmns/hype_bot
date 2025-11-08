# Hyperliquid HYPE/USDC Perp-Spot Arbitraj Botu - Mimarı & Plan

## 📋 Proje Özeti

**Hedef**: Hyperliquid üzerinde HYPE/USDC paritesinde perp-spot arbitrajı ile pasif gelir elde etmek.
- **Minimum Bakiye**: 100-300 USDC ile çalışabilir
- **Strateji**: Perp-spot bps (basis points) edge'lerini trade etme
- **Hedef Gecikme**: <100ms order latency
- **Deployment**: 2 çekirdek, 16GB RAM, Mumbai server

---

## 🎯 Arbitraj Mekanizması

### 1. Edge Tanımı
```
Edge (bps) = ((Perp Price - Spot Price) / Spot Price) * 10000
```

### 2. Position Açılış (Short Perp + Long Spot)
```
Trigger: |Edge| > 20 bps (ayarlanabilir)

Order Type: IOC (Immediate or Cancel)
  - Perp: 2x-3x leverage ile SHORT
  - Spot: 2xy, 3xy kadar LONG
  
Örnek (20 bps):
  - Perp: $10k short @ 2x (20k exposure)
  - Spot: $10k long HYPE
  - Expected Profit: ~$20-30 (20 bps * $10k)
```

### 3. Position Kapatış (Edge → 0)
```
Trigger: |Edge| < 1 bps

First Attempt: ALO (At Limit Order)
  - 30 dakika timeout
  - Daha düşük işlem ücreti
  
Fallback: IOC
  - 30dk sonrası otomatik IOC ile kapatış
  - Zamanlamayı kaçırmamak için
```

---

## 🏗️ Tech Stack Seçimleri

### Dil: **Rust** ✅ (Best Choice)

**Neden Rust:**
- ✅ Sıfır overhead abstraction
- ✅ Bellek yönetimi (no GC pauses)
- ✅ Async/await ile native concurrency
- ✅ Hyperliquid API için Rust kütüphaneleri var
- ✅ 2 çekirdek sistemde optimum performance
- ⚠️ Öğrenme eğrisi var ama production için ideal

**Alternatifleri:**
- Go: daha kolay öğrenilir, GC minor pause'lar (uygun)
- C++: çok düşük level, kompleks (overengineering)
- Python: çok yavaş, thread GIL (uygun değil)

### Async Runtime: **Tokio**
```
- Multi-threaded runtime
- 2 çekirdekte optimal work-stealing
- WebSocket + HTTP client desteği
```

### HTTP Client: **Reqwest** (async)
- Connection pooling
- Automatic retry logic
- Minimal overhead

### WebSocket: **Tokio-tungstenite**
- Native Rust WebSocket
- Minimal latency

### Database: **In-Memory + Redis** (Fallback)
```
Primary: Tokio channels + Arc<Mutex<>> state management
  - Zero disk I/O latency
  - Fast state updates

Backup: Redis (optional, for multi-instance sync)
  - Distributed state sharing
  - Persistent recovery
```

### Crypto/Hash: **sha2, ed25519-dalek**
- Hyperliquid auth imzası için

### Logging: **Tracing + Tokio-console**
- Real-time performance monitoring
- Minimal overhead

---

## 📊 Sistem Mimarisi

```
┌─────────────────────────────────────────────────────┐
│         HYPERLIQUID ARBITRAJ BOTU (Rust)            │
├─────────────────────────────────────────────────────┤
│                                                       │
│  ┌──────────────────────────────────────────────┐   │
│  │       WebSocket Market Data Stream            │   │
│  │  (Real-time HYPE/USDC perp & spot prices)   │   │
│  └──────────┬───────────────────────────────────┘   │
│             │                                        │
│  ┌──────────▼───────────────────────────────────┐   │
│  │   Market Data Processor (Tokio channels)     │   │
│  │  - Price updates → Edge calculation          │   │
│  │  - Shared state Arc<DashMap>                │   │
│  └──────────┬───────────────────────────────────┘   │
│             │                                        │
│  ┌──────────▼───────────────────────────────────┐   │
│  │    Arbitraj Strategy Engine                   │   │
│  │  - Edge threshold monitoring                 │   │
│  │  - Risk management (max positions)           │   │
│  │  - Position sizing logic                     │   │
│  └──────────┬───────────────────────────────────┘   │
│             │                                        │
│  ┌──────────▼───────────────────────────────────┐   │
│  │    Order Execution Layer                      │   │
│  │  - IOC (entry) / ALO (exit) ordering         │   │
│  │  - Hyperliquid REST API                      │   │
│  │  - Connection pooling + retry logic          │   │
│  └──────────┬───────────────────────────────────┘   │
│             │                                        │
│  ┌──────────▼───────────────────────────────────┐   │
│  │    Portfolio Manager                          │   │
│  │  - Open positions tracking                   │   │
│  │  - PnL calculation                           │   │
│  │  - Exit signals                              │   │
│  └──────────────────────────────────────────────┘   │
│                                                       │
│  ┌──────────────────────────────────────────────┐   │
│  │    Monitoring & Analytics                    │   │
│  │  - Trade statistics (latency, PnL)           │   │
│  │  - Rejected orders tracking                  │   │
│  │  - Performance metrics                       │   │
│  └──────────────────────────────────────────────┘   │
│                                                       │
└─────────────────────────────────────────────────────┘
```

---

## ⚡ Latency Optimizasyonları

### 1. **Data Flow Optimization**
```rust
// ✅ WebSocket direkt channel'a
ws_stream → Arc<DashMap> (wait-free reads)

// ✅ Edge calculation (inline, no alloc)
(perp_price - spot_price) / spot_price * 10000

// ✅ Order submission (connection pool)
Reqwest persistent client (TCP reuse)
```

### 2. **Memory Layout**
```rust
// ✅ Stack allocation for hot path
struct Edge {
    value: f64,           // 8 bytes
    timestamp: u64,       // 8 bytes
    source: MarketSource, // 1 byte
} // = 24 bytes, CPU cache friendly

// ✅ Avoid allocations in hot loop
Use pre-allocated buffers
Arc<parking_lot::Mutex> for state (faster than std::Mutex)
```

### 3. **Thread Placement**
```
2 çekirdek sistemde optimal layout:
├─ Core 0: WebSocket reader + Market processor
└─ Core 1: Strategy engine + Order executor

(Tokio work-stealing, minimal context switching)
```

---

## 🔐 Hyperliquid Integration

### REST API Endpoints (Order Submission)

```
POST /exchange/v1/order
Content: {
  "action": "order",
  "vaultAddress": "0x...",
  "orderType": "limit" | "ioc",
  "orders": [{
    "asset": 1,        # HYPE coin id
    "isBuy": true/false,
    "limitPrice": "...",
    "sz": "...",       # position size
    "reduceOnly": false
  }],
  "signature": "..."   # Ed25519
}
```

### WebSocket Events

```
Subscribe: {"method":"subscribe","subscription":{"type":"trades","coin":"HYPE"}}

Response pattern:
{
  "channel": "trades",
  "data": {
    "coin": "HYPE",
    "time": 1234567890000,
    "px": "1.234",
    "sz": "100",
    "side": "B"
  }
}
```

---

## 📈 Risk Management

### Position Limits
```
Max Open Positions: 5 concurrent
Max Position Size: 10% of account balance
Max Leverage: 3x
Stop Loss: -5% per position
```

### Order Rejection Handling
```
Circuit breaker:
- >10 consecutive rejections → pause 5 seconds
- Check margin requirements before order
- Monitor account status real-time
```

---

## 🚀 Performance Targets

| Metrik | Target | Notes |
|--------|--------|-------|
| WebSocket latency | <10ms | Perp & Spot feeds |
| Edge detection | <5ms | Real-time calculation |
| Order submission | <50ms | IOC entry |
| Entry-to-exit cycle | <100ms | Under 20 bps edge |
| Memory usage | <500MB | Light footprint |
| CPU per core | <60% avg | Headroom for spikes |
| Processes/sec | >100 | Edge checks |

---

## 📁 Project Structure

```
hyperliquid-arbitraj-bot/
├── Cargo.toml              # Rust dependencies
├── src/
│   ├── main.rs            # Entry point
│   ├── lib.rs             # Library exports
│   ├── config.rs          # Configuration
│   ├── market/
│   │   ├── mod.rs
│   │   ├── websocket.rs   # WS data stream
│   │   └── price_cache.rs # Real-time prices
│   ├── strategy/
│   │   ├── mod.rs
│   │   ├── arbitrage.rs   # Edge calculation
│   │   └── signals.rs     # Trade signals
│   ├── exchange/
│   │   ├── mod.rs
│   │   ├── client.rs      # Hyperliquid API
│   │   └── orders.rs      # Order types
│   ├── portfolio/
│   │   ├── mod.rs
│   │   ├── position.rs    # Position tracking
│   │   └── pnl.rs         # Profit/Loss calc
│   ├── monitoring/
│   │   ├── mod.rs
│   │   ├── metrics.rs     # Performance stats
│   │   └── logger.rs      # Structured logging
│   └── utils/
│       ├── mod.rs
│       └── auth.rs        # Hyperliquid signatures
├── tests/
│   ├── integration_tests.rs
│   └── backtester.rs      # Simulations
├── config/
│   ├── mainnet.toml
│   ├── testnet.toml
│   └── backtest.toml
├── docker/
│   └── Dockerfile         # Production deployment
├── scripts/
│   ├── deploy.sh
│   └── monitor.sh
└── README.md
```

---

## 🔧 Cargo.toml (Main Dependencies)

```toml
[package]
name = "hyperliquid-arbitraj"
version = "0.1.0"
edition = "2021"

[dependencies]
# Async runtime
tokio = { version = "1.35", features = ["full"] }

# HTTP & WebSocket
reqwest = { version = "0.11", features = ["json"] }
tokio-tungstenite = "0.21"

# Serialization
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"

# Crypto (Hyperliquid auth)
ed25519-dalek = "2.1"
sha2 = "0.10"

# Data structures
dashmap = "5.5"        # Lock-free concurrent map
parking_lot = "0.12"   # Faster Mutex

# Logging
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }

# Time
chrono = "0.4"

# Configuration
config = "0.13"

# Error handling
anyhow = "1.0"
thiserror = "1.0"

[dev-dependencies]
tokio-test = "0.4"
criterion = "0.5"  # Benchmarking

[profile.release]
opt-level = 3
lto = true
codegen-units = 1
strip = true
```

---

## 🎓 Execution Strategy (Kodlama Sırasında)

### Faz 1: Core Infrastructure (1-2 gün)
```
✓ Project setup + dependencies
✓ Hyperliquid auth + REST client
✓ WebSocket market feed
✓ Price cache (Arc<DashMap>)
```

### Faz 2: Strategy Engine (1-2 gün)
```
✓ Edge calculation
✓ Entry/exit signals
✓ Position tracking
✓ Risk management
```

### Faz 3: Order Execution (1 gün)
```
✓ IOC order submission (entry)
✓ ALO order submission (exit)
✓ Timeout logic (30dk → IOC fallback)
✓ Rejection handling
```

### Faz 4: Monitoring & Testing (1 gün)
```
✓ Performance metrics
✓ Backtesting framework
✓ Simulated trading
✓ Logging + alerting
```

### Faz 5: Deployment (1 gün)
```
✓ Docker containerization
✓ Local testing
✓ Mumbai VM deployment
✓ Live monitoring
```

---

## ⚠️ Potensyal Zorluklar & Çözümler

| Zorluk | Çözüm |
|--------|-------|
| High frequency rejections | Pre-flight margin check, circuit breaker |
| Network latency spikes | Fallback to higher IOC price, position size reduce |
| Exchange rate slippage | Widen ALO price range, smaller initial position |
| Timezone coordination (Mumbai) | UTC timestamps, log all trades |
| 2 core CPU bottleneck | Async I/O focused, avoid busy-wait loops |
| Cold start delays | Cache state on restart, warm-up period |

---

## 📊 Success Metrics

```
✅ Consistent entry latency: <50ms
✅ Rejection rate: <2%
✅ Monthly ROI: 5-15% (100-300 USDC account)
✅ Win rate: >70% trades
✅ Uptime: >99% (excluding maintenance)
✅ Memory stability: no leaks after 1 week
```

---

## 🚢 Next Steps

1. **Rust project scaffold** oluştur
2. **Hyperliquid API docs** kaydet (sık reference)
3. **WebSocket connector** implement et
4. **Paper trading** ile test et
5. **Performance benchmark** yap
6. **Live trading** (small size ile başla)

---

Bu strateji ile, properly optimized bir bot ile **$200-400/ay passive income** hedeflenmektedir (100-300 USDC accountla, 20-50 bps ortamda 50+ trade/gün).

**Sorularınız?** 🚀
