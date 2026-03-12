// ============================================================================
// 阶段3 练习1：结构体（Struct）
// ============================================================================
// 核心概念：
// - 命名字段结构体、元组结构体、单元结构体
// - impl 块：关联函数 vs 方法
// - &self, &mut self, self 三种接收器（对应所有权系统）
// - derive 宏：Debug, Clone, PartialEq
// - 结构体更新语法（.. 展开）
//
// Java 对比：struct ≈ class（无继承），impl ≈ 方法定义
// Go 对比：struct 几乎一样，impl 替代 receiver method
// ============================================================================

// ---------- 练习 1: 定义和实例化 ----------

/// DEX 场景：定义一个交易对（TradingPair）结构体
#[derive(Debug, Clone, PartialEq)]
struct TradingPair {
    base: String,   // 基础货币，如 "BTC"
    quote: String,  // 计价货币，如 "USDT"
    active: bool,   // 是否激活
}

/// 练习1a: 实现 TradingPair 的关联函数和方法
impl TradingPair {
    // TODO: 实现 new 关联函数
    // 接收 base 和 quote (都是 &str 类型)，active 默认为 true
    // 提示：用 .to_string() 把 &str 转成 String
    fn new(base: &str, quote: &str) -> Self {
        TradingPair {
            base: base.to_string(),
            quote: quote.to_string(),
            active: true,
        }
    }

    // TODO: 实现 symbol 方法，返回 "BTC/USDT" 格式
    // 提示：用 format!() 宏
    fn symbol(&self) -> String {
        format!("{}/{}", self.base, self.quote)
    }

    // TODO: 实现 deactivate 方法，将 active 设为 false
    // 思考：应该用 &self 还是 &mut self ？
    fn deactivate(&mut self) {
        self.active = false;
    }

    // TODO: 实现 is_active 方法
    fn is_active(&self) -> bool {
        self.active
    }
}

// ---------- 练习 2: 结构体更新语法 ----------

#[derive(Debug, Clone, PartialEq)]
struct OrderConfig {
    max_quantity: f64,
    min_quantity: f64,
    tick_size: f64,     // 价格最小变动单位
    lot_size: f64,      // 数量最小变动单位
    maker_fee: f64,     // maker 手续费率
    taker_fee: f64,     // taker 手续费率
}

impl OrderConfig {
    /// 默认配置
    fn default() -> Self {
        OrderConfig {
            max_quantity: 1000.0,
            min_quantity: 0.001,
            tick_size: 0.01,
            lot_size: 0.001,
            maker_fee: 0.0002,
            taker_fee: 0.0005,
        }
    }

    // TODO: 实现 with_fees 方法
    // 使用结构体更新语法 (..) 创建一个只修改费率的新配置
    // 提示：OrderConfig { maker_fee, taker_fee, ..self }
    // 思考：为什么这里用 self 而不是 &self ？（因为要消费旧值创建新值）
    fn with_fees(self, maker_fee: f64, taker_fee: f64) -> Self {
        OrderConfig {
            maker_fee,
            taker_fee,
            ..self
        }
    }
}

// ---------- 练习 3: 元组结构体 (Newtype Pattern) ----------

/// 元组结构体用于类型安全的包装
/// 防止把 Price 和 Quantity 搞混（Java/Go 里都是 double/float64，容易混淆）
#[derive(Debug, Clone, Copy, PartialEq)]
struct Price(f64);

#[derive(Debug, Clone, Copy, PartialEq)]
struct Quantity(f64);

impl Price {
    fn new(value: f64) -> Self {
        Price(value)
    }

    fn value(&self) -> f64 {
        self.0  // 用 .0 访问元组结构体的第一个字段
    }
}

impl Quantity {
    fn new(value: f64) -> Self {
        Quantity(value)
    }

    fn value(&self) -> f64 {
        self.0
    }
}

// TODO: 实现 calculate_total 函数
// 用 Price 和 Quantity 类型作为参数，返回 f64
// 这样编译器会阻止你传错参数顺序！
fn calculate_total(price: Price, quantity: Quantity) -> f64 {
    price.value() * quantity.value()
}

// ---------- 练习 4: 方法与所有权 ----------

#[derive(Debug)]
struct OrderBuilder {
    pair: String,
    price: Option<f64>,
    quantity: Option<f64>,
    side: Option<String>,
}

#[derive(Debug, PartialEq)]
struct BuiltOrder {
    pair: String,
    price: f64,
    quantity: f64,
    side: String,
}

/// Builder 模式：链式调用，每个方法消费 self 返回新 self
/// 类似 Java 的 Builder pattern，但 Rust 的所有权让这更安全
impl OrderBuilder {
    fn new(pair: &str) -> Self {
        OrderBuilder {
            pair: pair.to_string(),
            price: None,
            quantity: None,
            side: None,
        }
    }

    // TODO: 实现 price 方法（链式调用，消费 self）
    fn price(mut self, price: f64) -> Self {
        self.price = Some(price);
        self
    }

    // TODO: 实现 quantity 方法（链式调用）
    fn quantity(mut self, quantity: f64) -> Self {
        self.quantity = Some(quantity);
        self
    }

    // TODO: 实现 side 方法（链式调用）
    fn side(mut self, side: &str) -> Self {
        self.side = Some(side.to_string());
        self
    }

    // TODO: 实现 build 方法
    // 如果 price/quantity/side 都设置了，返回 Some(BuiltOrder)
    // 否则返回 None
    // 提示：用 if let 或 match 检查 Option
    fn build(self) -> Option<BuiltOrder> {
        match (self.price, self.quantity, self.side) {
            (Some(price), Some(quantity), Some(side)) => Some(BuiltOrder {
                pair: self.pair,
                price,
                quantity,
                side,
            }),
            _ => None,
        }
    }
}

// ---------- 练习 5: 多个 impl 块与方法组织 ----------

#[derive(Debug, Clone)]
struct Account {
    id: String,
    balance: f64,
    frozen: f64,     // 冻结金额（挂单占用）
}

// Rust 允许多个 impl 块，适合按功能分组
// 实际项目中，不同 trait 的实现也会分成多个 impl 块

/// 基本操作
impl Account {
    fn new(id: &str, balance: f64) -> Self {
        Account {
            id: id.to_string(),
            balance,
            frozen: 0.0,
        }
    }

    fn available(&self) -> f64 {
        self.balance - self.frozen
    }
}

/// 交易操作
impl Account {
    // TODO: 实现 freeze 方法
    // 冻结指定金额（从可用余额中冻结）
    // 如果可用余额不足，返回 false
    fn freeze(&mut self, amount: f64) -> bool {
        if self.available() >= amount {
            self.frozen += amount;
            true
        } else {
            false
        }
    }

    // TODO: 实现 unfreeze 方法
    // 解冻指定金额
    fn unfreeze(&mut self, amount: f64) {
        self.frozen -= amount;
        if self.frozen < 0.0 {
            self.frozen = 0.0;
        }
    }

    // TODO: 实现 settle 方法
    // 结算：从冻结金额中扣除（订单成交后）
    // 返回是否成功
    fn settle(&mut self, amount: f64) -> bool {
        if self.frozen >= amount {
            self.frozen -= amount;
            self.balance -= amount;
            true
        } else {
            false
        }
    }
}

// ============================================================================
// 测试
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    // --- TradingPair 测试 ---
    #[test]
    fn test_trading_pair_new() {
        let pair = TradingPair::new("BTC", "USDT");
        assert_eq!(pair.base, "BTC");
        assert_eq!(pair.quote, "USDT");
        assert!(pair.is_active());
    }

    #[test]
    fn test_trading_pair_symbol() {
        let pair = TradingPair::new("ETH", "USDT");
        assert_eq!(pair.symbol(), "ETH/USDT");
    }

    #[test]
    fn test_trading_pair_deactivate() {
        let mut pair = TradingPair::new("BTC", "USDT");
        assert!(pair.is_active());
        pair.deactivate();
        assert!(!pair.is_active());
    }

    // --- OrderConfig 测试 ---
    #[test]
    fn test_config_update_syntax() {
        let config = OrderConfig::default();
        let vip_config = config.with_fees(0.0001, 0.0003);
        assert_eq!(vip_config.maker_fee, 0.0001);
        assert_eq!(vip_config.taker_fee, 0.0003);
        // 其他字段不变
        assert_eq!(vip_config.max_quantity, 1000.0);
        assert_eq!(vip_config.tick_size, 0.01);
    }

    // --- 元组结构体测试 ---
    #[test]
    fn test_newtype_pattern() {
        let price = Price::new(50000.0);
        let qty = Quantity::new(0.5);
        let total = calculate_total(price, qty);
        assert_eq!(total, 25000.0);
    }

    #[test]
    fn test_newtype_prevents_mixup() {
        // 编译器会阻止这种错误：
        // calculate_total(Quantity::new(0.5), Price::new(50000.0));
        // 上面这行如果取消注释会编译错误！类型不匹配！
        // 而 Java/Go 用 double/float64 就无法防止参数顺序错误
        let price = Price::new(100.0);
        let qty = Quantity::new(10.0);
        assert_eq!(calculate_total(price, qty), 1000.0);
    }

    // --- Builder 模式测试 ---
    #[test]
    fn test_builder_complete() {
        let order = OrderBuilder::new("BTC/USDT")
            .price(50000.0)
            .quantity(0.5)
            .side("buy")
            .build();

        assert_eq!(order, Some(BuiltOrder {
            pair: "BTC/USDT".to_string(),
            price: 50000.0,
            quantity: 0.5,
            side: "buy".to_string(),
        }));
    }

    #[test]
    fn test_builder_incomplete() {
        let order = OrderBuilder::new("BTC/USDT")
            .price(50000.0)
            // 缺少 quantity 和 side
            .build();
        assert_eq!(order, None);
    }

    // --- Account 测试 ---
    #[test]
    fn test_account_basic() {
        let account = Account::new("user1", 10000.0);
        assert_eq!(account.available(), 10000.0);
    }

    #[test]
    fn test_account_freeze_unfreeze() {
        let mut account = Account::new("user1", 10000.0);

        assert!(account.freeze(3000.0));
        assert_eq!(account.available(), 7000.0);
        assert_eq!(account.balance, 10000.0); // 总余额不变

        account.unfreeze(1000.0);
        assert_eq!(account.available(), 8000.0);
    }

    #[test]
    fn test_account_freeze_insufficient() {
        let mut account = Account::new("user1", 1000.0);
        assert!(account.freeze(800.0));
        assert!(!account.freeze(300.0)); // 可用余额只有 200，冻结 300 失败
    }

    #[test]
    fn test_account_settle() {
        let mut account = Account::new("user1", 10000.0);
        account.freeze(5000.0);

        assert!(account.settle(3000.0)); // 从冻结中扣除 3000
        assert_eq!(account.balance, 7000.0);   // 总余额减少
        assert_eq!(account.frozen, 2000.0);    // 冻结减少
        assert_eq!(account.available(), 5000.0); // 7000 - 2000
    }
}

// ============================================================================
// main 函数：运行演示
// ============================================================================

fn main() {
    println!("=== 阶段3 练习1：结构体 ===\n");

    // 1. 基本结构体
    let mut pair = TradingPair::new("BTC", "USDT");
    println!("交易对: {} (活跃: {})", pair.symbol(), pair.is_active());
    pair.deactivate();
    println!("停用后: {} (活跃: {})", pair.symbol(), pair.is_active());

    // 2. 结构体更新语法
    let config = OrderConfig::default();
    println!("\n默认费率: maker={}, taker={}", config.maker_fee, config.taker_fee);
    let vip = config.with_fees(0.0001, 0.0003);
    println!("VIP费率: maker={}, taker={}", vip.maker_fee, vip.taker_fee);

    // 3. Newtype Pattern
    let price = Price::new(50000.0);
    let qty = Quantity::new(0.5);
    println!("\n价格: {:?}, 数量: {:?}", price, qty);
    println!("总金额: {}", calculate_total(price, qty));

    // 4. Builder 模式
    let order = OrderBuilder::new("BTC/USDT")
        .price(50000.0)
        .quantity(0.5)
        .side("buy")
        .build();
    println!("\n构建的订单: {:?}", order);

    // 5. 账户操作
    let mut account = Account::new("trader1", 100000.0);
    println!("\n账户可用: {}", account.available());
    account.freeze(30000.0);
    println!("冻结 30000 后可用: {}", account.available());
    account.settle(20000.0);
    println!("结算 20000 后余额: {}, 冻结: {}, 可用: {}",
        account.balance, account.frozen, account.available());
}