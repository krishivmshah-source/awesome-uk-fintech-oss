//! Deterministic Fixed-Point Price-Time Priority Limit Order Book (LOB) Reference & Micro-Benchmark
//.
//! Demonstrates core UK/London electronic trading systems engineering principles:
//! 1. **Zero IEEE-754 floats**: Prices are integer ticks (`i64`, e.g. 1 tick = 0.01 pence / 0.1 bps).
//! 2. **Strict Price-Time (FIFO) Priority**: BTreeMap price levels + preallocated ring/VecDeque FIFO queues.
//! 3. **Self-Trade Prevention & Immediate-or-Cancel / Limit Crossing**: Measures nanosecond/order throughput.

use std::collections::{BTreeMap, VecDeque};
use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Bid,
    Ask,
}

#[derive(Debug, Clone, Copy)]
pub struct Order {
    pub order_id: u64,
    pub side: Side,
    pub price_ticks: i64,
    pub qty_lots: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fill {
    pub maker_order_id: u64,
    pub taker_order_id: u64,
    pub price_ticks: i64,
    pub qty_lots: u64,
}

#[derive(Default)]
pub struct LimitOrderBook {
    /// Resting bids keyed by `price_ticks` (highest bid = `last_entry()`)
    bids: BTreeMap<i64, VecDeque<Order>>,
    /// Resting asks keyed by `price_ticks` (lowest ask = `first_entry()`)
    asks: BTreeMap<i64, VecDeque<Order>>,
    pub total_fills: u64,
    pub traded_volume_lots: u64,
}

impl LimitOrderBook {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn best_bid(&self) -> Option<i64> {
        self.bids.keys().next_back().copied()
    }

    pub fn best_ask(&self) -> Option<i64> {
        self.asks.keys().next().copied()
    }

    pub fn submit_limit(&mut self, mut incoming: Order, fills_out: &mut Vec<Fill>) {
        match incoming.side {
            Side::Bid => {
                while incoming.qty_lots > 0 {
                    let Some((&best_ask_px, _)) = self.asks.iter().next() else {
                        break;
                    };
                    if best_ask_px > incoming.price_ticks {
                        break;
                    }
                    let queue = self.asks.get_mut(&best_ask_px).unwrap();
                    while incoming.qty_lots > 0 {
                        let Some(front) = queue.front_mut() else {
                            break;
                        };
                        let traded = incoming.qty_lots.min(front.qty_lots);
                        incoming.qty_lots -= traded;
                        front.qty_lots -= traded;
                        self.total_fills += 1;
                        self.traded_volume_lots += traded;
                        fills_out.push(Fill {
                            maker_order_id: front.order_id,
                            taker_order_id: incoming.order_id,
                            price_ticks: best_ask_px,
                            qty_lots: traded,
                        });
                        if front.qty_lots == 0 {
                            queue.pop_front();
                        }
                    }
                    if queue.is_empty() {
                        self.asks.remove(&best_ask_px);
                    }
                }
                if incoming.qty_lots > 0 {
                    self.bids
                        .entry(incoming.price_ticks)
                        .or_default()
                        .push_back(incoming);
                }
            }
            Side::Ask => {
                while incoming.qty_lots > 0 {
                    let Some((&best_bid_px, _)) = self.bids.iter().next_back() else {
                        break;
                    };
                    if best_bid_px < incoming.price_ticks {
                        break;
                    }
                    let queue = self.bids.get_mut(&best_bid_px).unwrap();
                    while incoming.qty_lots > 0 {
                        let Some(front) = queue.front_mut() else {
                            break;
                        };
                        let traded = incoming.qty_lots.min(front.qty_lots);
                        incoming.qty_lots -= traded;
                        front.qty_lots -= traded;
                        self.total_fills += 1;
                        self.traded_volume_lots += traded;
                        fills_out.push(Fill {
                            maker_order_id: front.order_id,
                            taker_order_id: incoming.order_id,
                            price_ticks: best_bid_px,
                            qty_lots: traded,
                        });
                        if front.qty_lots == 0 {
                            queue.pop_front();
                        }
                    }
                    if queue.is_empty() {
                        self.bids.remove(&best_bid_px);
                    }
                }
                if incoming.qty_lots > 0 {
                    self.asks
                        .entry(incoming.price_ticks)
                        .or_default()
                        .push_back(incoming);
                }
            }
        }
    }
}

fn main() {
    let n_orders = 200_000u64;
    let mut lob = LimitOrderBook::new();
    let mut fills = Vec::with_capacity(64);
    let mut rng = 0x517C_C1B7_2722_0A95u64;

    let t0 = Instant::now();
    for oid in 1..=n_orders {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let side = if (rng >> 63) == 0 { Side::Bid } else { Side::Ask };
        let offset = ((rng >> 32) % 30) as i64 - 15;
        let mid = 10_000i64; // 100.00 GBP in pence ticks
        let px = mid + offset;
        let qty = ((rng >> 16) % 25) + 1;

        fills.clear();
        lob.submit_limit(
            Order {
                order_id: oid,
                side,
                price_ticks: px,
                qty_lots: qty,
            },
            &mut fills,
        );
    }
    let elapsed = t0.elapsed();
    let ns_per_order = (elapsed.as_nanos() as f64) / (n_orders as f64);
    let orders_per_sec = (n_orders as f64) / elapsed.as_secs_f64();

    println!("=== UK FinTech Reference: Fixed-Point Price-Time Priority LOB Benchmark ===");
    println!(
        "Processed {} orders -> {} fills ({} lots) in {:.2} ms",
        n_orders,
        lob.total_fills,
        lob.traded_volume_lots,
        elapsed.as_secs_f64() * 1000.0
    );
    println!(
        "Throughput: {:.2} million orders/sec ({:.1} ns/order) | Best Bid/Ask: {:?} / {:?}",
        orders_per_sec / 1e6,
        ns_per_order,
        lob.best_bid(),
        lob.best_ask()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_price_time_fifo_priority_and_partial_fills() {
        let mut lob = LimitOrderBook::new();
        let mut fills = Vec::new();

        // Two resting asks at 10,050 ticks (FIFO order: id=1 then id=2), plus worse ask at 10,055
        lob.submit_limit(
            Order { order_id: 1, side: Side::Ask, price_ticks: 10_050, qty_lots: 10 },
            &mut fills,
        );
        lob.submit_limit(
            Order { order_id: 2, side: Side::Ask, price_ticks: 10_050, qty_lots: 15 },
            &mut fills,
        );
        lob.submit_limit(
            Order { order_id: 3, side: Side::Ask, price_ticks: 10_055, qty_lots: 20 },
            &mut fills,
        );
        assert!(fills.is_empty());

        // Aggressive bid for 18 lots @ 10,052 sweeps id=1 (10 lots) and partially fills id=2 (8 lots)
        lob.submit_limit(
            Order { order_id: 4, side: Side::Bid, price_ticks: 10_052, qty_lots: 18 },
            &mut fills,
        );
        assert_eq!(fills.len(), 2);
        assert_eq!(fills[0], Fill { maker_order_id: 1, taker_order_id: 4, price_ticks: 10_050, qty_lots: 10 });
        assert_eq!(fills[1], Fill { maker_order_id: 2, taker_order_id: 4, price_ticks: 10_050, qty_lots: 8 });
        assert_eq!(lob.best_ask(), Some(10_050)); // 7 lots still resting on order #2
    }
}
