# awesome-uk-fintech-oss

Open-source libraries and infrastructure across UK Open Banking (OBIE / PSD2), double-entry ledgers, and London-engineered low-latency trading systems (LMAX Disruptor, Aeron, SBE, ArcticDB, order book simulators).

Also includes a small integer-tick price-time priority Limit Order Book benchmark in [`src/main.rs`](src/main.rs).

![Categories](assets/uk-fintech-radar.svg)

## Order book microbenchmark (`src/main.rs`)

Prices are represented as `i64` basis-point/pence ticks rather than binary floats:

```text
=== UK FinTech Reference: Fixed-Point Price-Time Priority LOB Benchmark ===
Processed 200000 orders -> 152622 fills (1030528 lots) in 19.68 ms
Throughput: 10.16 million orders/sec (98.4 ns/order) | Best Bid/Ask: Some(9998) / Some(10004)
```

## London-Born Lock-Free & Ultra-Low-Latency Messaging

| Project | Status | Stack / License | Tags | Notes |
| :--- | :---: | :---: | :--- | :--- |
| [LMAX Disruptor](https://github.com/LMAX-Exchange/disruptor) | `mature` | `Java` / `Apache-2.0` | `London-HQ` `Lock-Free` `Mechanical-Sympathy` | Pioneering lock-free inter-thread ring buffer engineered at LMAX Exchange (London) processing 25M+ msgs/sec with cache-line padding. |
| [Aeron](https://github.com/aeron-io/aeron) | `active` | `C++/Java` / `Apache-2.0` | `London-Lineage` `UDP-Unicast/Multicast` `IPC-Shared-Memory` | Deterministic sub-microsecond IPC and reliable UDP transport + Raft cluster engine founded by Real Logic veterans in London. |
| [Simple Binary Encoding (SBE)](https://github.com/aeron-io/simple-binary-encoding) | `active` | `Rust/C++/Java` / `Apache-2.0` | `FIX-Binary` `Zero-Copy` `Zero-Alloc` | OSI Layer-6 FIX financial message codec generating zero-allocation flyweight structs in Rust, C++, and Java. |
| [rtrb](https://github.com/mgeier/rtrb) | `active` | `Rust` / `MIT` | `Wait-Free-SPSC` `Zero-Alloc` `Cache-Aligned` | Wait-free single-producer single-consumer ring buffer in pure safe Rust ideal for market-data feed handlers. |

## UK Hedge Fund, Quant Research & Time-Series Engines

| Project | Status | Stack / License | Tags | Notes |
| :--- | :---: | :---: | :--- | :--- |
| [ArcticDB (Man Group)](https://github.com/man-group/ArcticDB) | `active` | `C++/Python` / `BSL-1.1/Open` | `London-HQ` `Tick-Storage` `Bitemporal` | High-throughput serverless DataFrame and tick time-series database engineered by Man Group in London. |
| [NautilusTrader](https://github.com/nautechsystems/nautilus_trader) | `active` | `Rust/Python` / `LGPL-3.0` | `Event-Driven-LOB` `Rust-Core` `FIX/WebSocket` | Rust-core event-driven algorithmic trading and L2/L3 order-book backtesting engine with nanosecond clock resolution. |
| [Barter-rs](https://github.com/barter-rs/barter-rs) | `active` | `Rust` / `MIT` | `UK-OSS` `Async-Tokio` `Execution-Engine` | Modular Rust algorithmic trading, live market-data streaming, and portfolio risk execution ecosystem. |
| [HftBacktest](https://github.com/nkaz001/hftbacktest) | `active` | `Rust/Python` / `MIT` | `L2/L3-Queue-Position` `Market-Making` `Latency-Modeling` | Full L2/L3 limit order book queue-position and feed/order latency market-making simulator written in Rust. |
| [QuantLib](https://github.com/lballabio/QuantLib) | `mature` | `C++` / `BSD-3-Clause` | `SONIA-OIS` `Yield-Curves` `Derivatives` | Industry-standard quantitative derivatives pricing library with full UK SONIA OIS discounting and gilts conventions. |

## UK Open Banking (OBIE), FCA PSD2 & Payment Rails

| Project | Status | Stack / License | Tags | Notes |
| :--- | :---: | :---: | :--- | :--- |
| [UK Open Banking Read/Write API Specs](https://github.com/OpenBankingUK/read-write-api-specs) | `active` | `OpenAPI` / `MIT` | `FCA-Mandated` `UK-OBIE` `VRP/Sweeping` | Official Open Banking Limited (UK) OpenAPI specifications for Account Information (AISP), Payment Initiation (PISP), and Variable Recurring Payments (VRP). |
| [TrueLayer Request Signing](https://github.com/TrueLayer/truelayer-signing) | `active` | `Rust/TypeScript` / `MIT` | `London-HQ` `JWS-ES512` `Non-Repudiation` | London-headquartered TrueLayer's RFC 7515 detached JWS (`ES512`) payload signing libraries in Rust for UK/EU payment initiation. |

## Double-Entry Core Banking & Deterministic Ledgers

| Project | Status | Stack / License | Tags | Notes |
| :--- | :---: | :---: | :--- | :--- |
| [Formance Ledger](https://github.com/formancehq/ledger) | `active` | `Go` / `MIT` | `Double-Entry` `Numscript-DSL` `Immutable-Audit` | Programmable double-entry accounting ledger with a dedicated DSL (`Numscript`) for multi-party settlement and escrow flows. |
| [TigerBeetle](https://github.com/tigerbeetle/tigerbeetle) | `active` | `Zig` / `Apache-2.0` | `1M-TPS` `io_uring` `Viewstamped-Replication` | Deterministic financial accounting database delivering 1M+ double-entry transfers/sec with strict serializability and io_uring storage. |
| [rust_decimal](https://github.com/paupino/rust-decimal) | `mature` | `Rust` / `MIT` | `96-Bit-Mantissa` `Bankers-Rounding` `Zero-FP-Drift` | 128-bit fixed-precision decimal arithmetic eliminating IEEE-754 binary floating-point rounding bugs in GBP/pence settlement. |

## London-Engineered Financial Data Infrastructure

| Project | Status | Stack / License | Tags | Notes |
| :--- | :---: | :---: | :--- | :--- |
| [QuestDB](https://github.com/questdb/questdb) | `active` | `Java/C++/Rust` / `Apache-2.0` | `London-Founded` `ASOF-JOIN` `SIMD-Columnar` | London-founded time-series SQL engine featuring SIMD-vectorized aggregations and sub-millisecond `ASOF JOIN` for FX/equity ticks. |
| [Polars](https://github.com/pola-rs/polars) | `active` | `Rust/Python` / `MIT` | `Apache-Arrow` `Out-of-Core` `Lazy-Optimizer` | Multithreaded Apache Arrow query engine widely adopted across London systematic funds to replace single-core pandas pipelines. |

## Running locally

```bash
cargo test --release && cargo run --release
python3 tools/rigor_compiler.py --check
```

## License

MIT
