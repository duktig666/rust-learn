// ============================================================================
// 阶段3 练习2：枚举（Enum）、Option、match
// ============================================================================
// 核心概念：
// - 枚举定义：无数据、元组、结构体三种变体
// - Option<T>：Rust 的 null 替代方案
// - match 穷举匹配（编译器强制）
// - if let 简写
// - 枚举 + impl = 方法（像 struct 一样）
//
// Java 对比：enum ≈ sealed interface + record（Java 17+）
// Go 对比：无直接对应，通常用 interface{} + type switch
// ============================================================================

// ---------- 练习 1: 基本枚举 ----------

/// 订单方向——最简单的枚举，类似 Go 的 const iota
#[derive(Debug, Clone, Copy, PartialEq)]
enum Side {
    Buy,
    Sell,
}

/// 订单类型——带关联数据的枚举变体
#[derive(Debug, Clone, PartialEq)]
enum OrderType {
    Market,                          // 市价单——无额外数据
    Limit { price: f64 },            // 限价单——需要价格
    StopLoss { trigger: f64 },       // 止损单——需要触发价
    StopLimit { trigger: f64, price: f64 }, // 止损限价——两个价格
}

impl OrderType {
    // TODO: 实现 description 方法
    // Market -> "市价单"
    // Limit -> "限价单 @ {price}"
    // StopLoss -> "止损单 @ {trigger}"
    // StopLimit -> "止损限价单 触发:{trigger} 限价:{price}"
    fn description(&self) -> String {
        match self {
            OrderType::Market => "市价单".to_string(),
            OrderType::Limit { price } => format!("限价单 @ {}", price),
            OrderType::StopLoss { trigger } => format!("止损单 @ {}", trigger),
            OrderType::StopLimit { trigger, price } => {
                format!("止损限价单 触发:{} 限价:{}", trigger, price)
            }
        }
    }

    // TODO: 实现 is_market 方法
    fn is_market(&self) -> bool {
        matches!(self, OrderType::Market)
    }

    // TODO: 实现 limit_price 方法
    // 返回 Option<f64>：如果是 Limit 或 StopLimit 则返回 Some(price)，否则 None
    fn limit_price(&self) -> Option<f64> {
        match self {
            OrderType::Limit { price } => Some(*price),
            OrderType::StopLimit { price, .. } => Some(*price),
            _ => None,
        }
    }
}

// ---------- 练习 2: 订单事件（丰富的枚举变体） ----------

/// DEX 中的订单事件——每种事件携带不同的数据
#[derive(Debug, Clone, PartialEq)]
enum OrderEvent {
    /// 订单创建
    Created {
        order_id: u64,
        side: Side,
        order_type: OrderType,
        quantity: f64,
    },
    /// 部分成交
    PartialFill {
        order_id: u64,
        filled_qty: f64,
        fill_price: f64,
        remaining: f64,
    },
    /// 完全成交
    FullFill {
        order_id: u64,
        fill_price: f64,
    },
    /// 取消
    Cancelled {
        order_id: u64,
        reason: String,
    },
}

impl OrderEvent {
    // TODO: 实现 order_id 方法
    // 每种事件都包含 order_id，提取出来
    fn order_id(&self) -> u64 {
        match self {
            OrderEvent::Created { order_id, .. } => *order_id,
            OrderEvent::PartialFill { order_id, .. } => *order_id,
            OrderEvent::FullFill { order_id, .. } => *order_id,
            OrderEvent::Cancelled { order_id, .. } => *order_id,
        }
    }

    // TODO: 实现 is_terminal 方法
    // FullFill 和 Cancelled 是终态事件
    fn is_terminal(&self) -> bool {
        matches!(self, OrderEvent::FullFill { .. } | OrderEvent::Cancelled { .. })
    }

    // TODO: 实现 filled_quantity 方法
    // PartialFill 返回 filled_qty，FullFill 返回 None（因为全部成交，不需要部分数量）
    // 其他返回 None
    fn filled_quantity(&self) -> Option<f64> {
        match self {
            OrderEvent::PartialFill { filled_qty, .. } => Some(*filled_qty),
            _ => None,
        }
    }
}

// ---------- 练习 3: Option<T> 实战 ----------

/// 简易订单簿——用 Option 表达可能不存在的值
#[derive(Debug)]
struct SimpleOrderBook {
    best_bid: Option<f64>,  // 最佳买价，可能为空（无买单）
    best_ask: Option<f64>,  // 最佳卖价，可能为空（无卖单）
}

impl SimpleOrderBook {
    fn new() -> Self {
        SimpleOrderBook {
            best_bid: None,
            best_ask: None,
        }
    }

    fn with_prices(bid: f64, ask: f64) -> Self {
        SimpleOrderBook {
            best_bid: Some(bid),
            best_ask: Some(ask),
        }
    }

    // TODO: 实现 spread 方法
    // 只有 bid 和 ask 都有值时才能计算价差
    // 返回 Option<f64>
    // 提示：可用 match、if let、或 Option 的组合方法
    fn spread(&self) -> Option<f64> {
        match (self.best_bid, self.best_ask) {
            (Some(bid), Some(ask)) => Some(ask - bid),
            _ => None,
        }
    }

    // TODO: 实现 mid_price 方法
    // (bid + ask) / 2，同样需要两者都有值
    fn mid_price(&self) -> Option<f64> {
        match (self.best_bid, self.best_ask) {
            (Some(bid), Some(ask)) => Some((bid + ask) / 2.0),
            _ => None,
        }
    }

    // TODO: 实现 update_bid 方法
    // 只有新 bid < best_ask 时才更新（防止交叉），返回是否更新成功
    // 如果没有 ask，直接更新
    fn update_bid(&mut self, new_bid: f64) -> bool {
        match self.best_ask {
            Some(ask) if new_bid >= ask => false,  // 交叉，拒绝
            _ => {
                self.best_bid = Some(new_bid);
                true
            }
        }
    }
}

// ---------- 练习 4: Option 的链式方法 ----------

/// 用户持仓信息
#[derive(Debug, Clone)]
struct Position {
    symbol: String,
    size: f64,       // 正=多仓，负=空仓，0=无仓位
    entry_price: f64,
}

impl Position {
    fn new(symbol: &str, size: f64, entry_price: f64) -> Self {
        Position {
            symbol: symbol.to_string(),
            size,
            entry_price,
        }
    }
}

/// 模拟查找仓位
fn find_position(positions: &[Position], symbol: &str) -> Option<&Position> {
    positions.iter().find(|p| p.symbol == symbol)
}

// TODO: 实现 unrealized_pnl 函数
// 1. 查找仓位（可能不存在 → None）
// 2. 计算未实现盈亏：size * (current_price - entry_price)
// 提示：用 Option 的 .map() 方法链式转换
fn unrealized_pnl(positions: &[Position], symbol: &str, current_price: f64) -> Option<f64> {
    find_position(positions, symbol)
        .map(|pos| pos.size * (current_price - pos.entry_price))
}

// TODO: 实现 position_value 函数
// 查找仓位，计算仓位价值（|size| * current_price）
// 如果仓位不存在，返回默认值 0.0
// 提示：用 .map().unwrap_or()
fn position_value(positions: &[Position], symbol: &str, current_price: f64) -> f64 {
    find_position(positions, symbol)
        .map(|pos| pos.size.abs() * current_price)
        .unwrap_or(0.0)
}

// ---------- 练习 5: 用枚举建模状态机 ----------

/// 订单状态——状态机
/// New → Active → (PartiallyFilled →)* Filled
///                                  ↘ Cancelled
#[derive(Debug, Clone, PartialEq)]
enum OrderStatus {
    New,
    Active,
    PartiallyFilled { filled_so_far: f64 },
    Filled,
    Cancelled { reason: String },
}

impl OrderStatus {
    // TODO: 实现 can_cancel 方法
    // 只有 New、Active、PartiallyFilled 可以取消
    fn can_cancel(&self) -> bool {
        matches!(
            self,
            OrderStatus::New | OrderStatus::Active | OrderStatus::PartiallyFilled { .. }
        )
    }

    // TODO: 实现 transition 方法
    // 接受一个事件，返回新状态（如果转换合法）
    // Active + fill(qty, total_qty) →
    //   if qty >= total_qty → Filled
    //   else → PartiallyFilled
    // 用 match 同时匹配 self 和 event
    fn apply_fill(self, filled_qty: f64, total_qty: f64) -> Option<OrderStatus> {
        match self {
            OrderStatus::Active | OrderStatus::PartiallyFilled { .. } => {
                let total_filled = match &self {
                    OrderStatus::PartiallyFilled { filled_so_far } => {
                        filled_so_far + filled_qty
                    }
                    _ => filled_qty,
                };
                if total_filled >= total_qty {
                    Some(OrderStatus::Filled)
                } else {
                    Some(OrderStatus::PartiallyFilled {
                        filled_so_far: total_filled,
                    })
                }
            }
            _ => None, // 非法状态转换
        }
    }

    fn cancel(self, reason: &str) -> Option<OrderStatus> {
        if self.can_cancel() {
            Some(OrderStatus::Cancelled {
                reason: reason.to_string(),
            })
        } else {
            None
        }
    }

    // TODO: 实现 summary 方法
    // 返回人类可读的状态描述
    fn summary(&self) -> String {
        match self {
            OrderStatus::New => "新建".to_string(),
            OrderStatus::Active => "活跃".to_string(),
            OrderStatus::PartiallyFilled { filled_so_far } => {
                format!("部分成交 (已成交: {})", filled_so_far)
            }
            OrderStatus::Filled => "完全成交".to_string(),
            OrderStatus::Cancelled { reason } => format!("已取消: {}", reason),
        }
    }
}

// ============================================================================
// 测试
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    // --- OrderType 测试 ---
    #[test]
    fn test_order_type_description() {
        assert_eq!(OrderType::Market.description(), "市价单");
        assert_eq!(
            OrderType::Limit { price: 50000.0 }.description(),
            "限价单 @ 50000"
        );
        assert_eq!(
            OrderType::StopLimit {
                trigger: 49000.0,
                price: 48500.0
            }
            .description(),
            "止损限价单 触发:49000 限价:48500"
        );
    }

    #[test]
    fn test_order_type_is_market() {
        assert!(OrderType::Market.is_market());
        assert!(!OrderType::Limit { price: 100.0 }.is_market());
    }

    #[test]
    fn test_order_type_limit_price() {
        assert_eq!(OrderType::Market.limit_price(), None);
        assert_eq!(OrderType::Limit { price: 50000.0 }.limit_price(), Some(50000.0));
        assert_eq!(
            OrderType::StopLimit {
                trigger: 49000.0,
                price: 48500.0
            }
            .limit_price(),
            Some(48500.0)
        );
    }

    // --- OrderEvent 测试 ---
    #[test]
    fn test_event_order_id() {
        let event = OrderEvent::Created {
            order_id: 42,
            side: Side::Buy,
            order_type: OrderType::Market,
            quantity: 1.0,
        };
        assert_eq!(event.order_id(), 42);

        let event2 = OrderEvent::Cancelled {
            order_id: 99,
            reason: "user request".to_string(),
        };
        assert_eq!(event2.order_id(), 99);
    }

    #[test]
    fn test_event_is_terminal() {
        let fill = OrderEvent::FullFill {
            order_id: 1,
            fill_price: 50000.0,
        };
        assert!(fill.is_terminal());

        let partial = OrderEvent::PartialFill {
            order_id: 1,
            filled_qty: 0.3,
            fill_price: 50000.0,
            remaining: 0.7,
        };
        assert!(!partial.is_terminal());
    }

    #[test]
    fn test_event_filled_quantity() {
        let partial = OrderEvent::PartialFill {
            order_id: 1,
            filled_qty: 0.3,
            fill_price: 50000.0,
            remaining: 0.7,
        };
        assert_eq!(partial.filled_quantity(), Some(0.3));

        let created = OrderEvent::Created {
            order_id: 1,
            side: Side::Buy,
            order_type: OrderType::Market,
            quantity: 1.0,
        };
        assert_eq!(created.filled_quantity(), None);
    }

    // --- SimpleOrderBook 测试 ---
    #[test]
    fn test_order_book_empty() {
        let book = SimpleOrderBook::new();
        assert_eq!(book.spread(), None);
        assert_eq!(book.mid_price(), None);
    }

    #[test]
    fn test_order_book_spread() {
        let book = SimpleOrderBook::with_prices(49900.0, 50100.0);
        assert_eq!(book.spread(), Some(200.0));
        assert_eq!(book.mid_price(), Some(50000.0));
    }

    #[test]
    fn test_order_book_update_bid() {
        let mut book = SimpleOrderBook::with_prices(49900.0, 50100.0);
        assert!(book.update_bid(50000.0));  // 50000 < 50100, OK
        assert!(!book.update_bid(50100.0)); // 50100 >= 50100, 拒绝
        assert!(!book.update_bid(50200.0)); // 50200 >= 50100, 拒绝
    }

    #[test]
    fn test_order_book_update_bid_no_ask() {
        let mut book = SimpleOrderBook::new();
        assert!(book.update_bid(50000.0)); // 没有 ask，直接更新
    }

    // --- Option 链式方法测试 ---
    #[test]
    fn test_unrealized_pnl() {
        let positions = vec![
            Position::new("BTC/USDT", 0.5, 50000.0),
            Position::new("ETH/USDT", -2.0, 3000.0),
        ];

        // 多仓盈利
        assert_eq!(
            unrealized_pnl(&positions, "BTC/USDT", 55000.0),
            Some(2500.0) // 0.5 * (55000 - 50000)
        );

        // 空仓盈利（价格下跌）
        assert_eq!(
            unrealized_pnl(&positions, "ETH/USDT", 2800.0),
            Some(400.0) // -2.0 * (2800 - 3000) = 400
        );

        // 不存在的仓位
        assert_eq!(unrealized_pnl(&positions, "SOL/USDT", 100.0), None);
    }

    #[test]
    fn test_position_value() {
        let positions = vec![Position::new("BTC/USDT", 0.5, 50000.0)];

        assert_eq!(position_value(&positions, "BTC/USDT", 55000.0), 27500.0);
        assert_eq!(position_value(&positions, "SOL/USDT", 100.0), 0.0); // 默认 0
    }

    // --- 状态机测试 ---
    #[test]
    fn test_status_can_cancel() {
        assert!(OrderStatus::New.can_cancel());
        assert!(OrderStatus::Active.can_cancel());
        assert!(OrderStatus::PartiallyFilled { filled_so_far: 0.5 }.can_cancel());
        assert!(!OrderStatus::Filled.can_cancel());
        assert!(!OrderStatus::Cancelled {
            reason: "test".to_string()
        }
        .can_cancel());
    }

    #[test]
    fn test_status_fill_transition() {
        let status = OrderStatus::Active;

        // 部分成交
        let status = status.apply_fill(0.3, 1.0).unwrap();
        assert_eq!(
            status,
            OrderStatus::PartiallyFilled { filled_so_far: 0.3 }
        );

        // 再次部分成交 → 完全成交
        let status = status.apply_fill(0.7, 1.0).unwrap();
        assert_eq!(status, OrderStatus::Filled);
    }

    #[test]
    fn test_status_cancel() {
        let status = OrderStatus::Active;
        let cancelled = status.cancel("user request").unwrap();
        assert_eq!(
            cancelled,
            OrderStatus::Cancelled {
                reason: "user request".to_string()
            }
        );
    }

    #[test]
    fn test_status_cannot_fill_after_cancel() {
        let status = OrderStatus::Cancelled {
            reason: "test".to_string(),
        };
        assert_eq!(status.apply_fill(0.5, 1.0), None);
    }

    #[test]
    fn test_status_summary() {
        assert_eq!(OrderStatus::New.summary(), "新建");
        assert_eq!(OrderStatus::Filled.summary(), "完全成交");
        assert_eq!(
            OrderStatus::PartiallyFilled { filled_so_far: 0.3 }.summary(),
            "部分成交 (已成交: 0.3)"
        );
    }
}

// ============================================================================
// main 函数
// ============================================================================

fn main() {
    println!("=== 阶段3 练习2：枚举 ===\n");

    // 1. 订单类型
    let types = vec![
        OrderType::Market,
        OrderType::Limit { price: 50000.0 },
        OrderType::StopLoss { trigger: 48000.0 },
        OrderType::StopLimit {
            trigger: 48000.0,
            price: 47500.0,
        },
    ];
    for ot in &types {
        println!("  {} (限价: {:?})", ot.description(), ot.limit_price());
    }

    // 2. 订单事件
    println!("\n--- 订单事件 ---");
    let events = vec![
        OrderEvent::Created {
            order_id: 1,
            side: Side::Buy,
            order_type: OrderType::Limit { price: 50000.0 },
            quantity: 1.0,
        },
        OrderEvent::PartialFill {
            order_id: 1,
            filled_qty: 0.3,
            fill_price: 50000.0,
            remaining: 0.7,
        },
        OrderEvent::FullFill {
            order_id: 1,
            fill_price: 50000.0,
        },
    ];
    for event in &events {
        println!(
            "  订单#{}: {:?} (终态: {})",
            event.order_id(),
            event,
            event.is_terminal()
        );
    }

    // 3. Option 与订单簿
    println!("\n--- 订单簿 ---");
    let book = SimpleOrderBook::with_prices(49900.0, 50100.0);
    println!("  价差: {:?}", book.spread());
    println!("  中间价: {:?}", book.mid_price());

    let empty_book = SimpleOrderBook::new();
    println!("  空订单簿价差: {:?}", empty_book.spread());

    // 4. Option 链式方法
    println!("\n--- 持仓盈亏 ---");
    let positions = vec![
        Position::new("BTC/USDT", 0.5, 50000.0),
        Position::new("ETH/USDT", -2.0, 3000.0),
    ];
    println!(
        "  BTC 未实现盈亏: {:?}",
        unrealized_pnl(&positions, "BTC/USDT", 55000.0)
    );
    println!(
        "  SOL 仓位价值: {}",
        position_value(&positions, "SOL/USDT", 100.0)
    );

    // 5. 状态机
    println!("\n--- 订单状态机 ---");
    let status = OrderStatus::Active;
    println!("  {}", status.summary());

    let status = status.apply_fill(0.3, 1.0).unwrap();
    println!("  → {}", status.summary());

    let status = status.apply_fill(0.7, 1.0).unwrap();
    println!("  → {}", status.summary());
}
