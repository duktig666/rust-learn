# 阶段3 第2课：枚举（Enum）、Option、match

## 概述

Rust 的 enum 是**代数数据类型（ADT）**，远超 Java/Go 的枚举。每个变体可以携带不同类型和数量的数据，配合 `match` 穷举匹配，构成 Rust 类型系统的核心支柱。

## 核心对比

| 特性 | Java | Go | Rust |
|------|------|----|------|
| 枚举定义 | `enum` 常量集合 | `const` + `iota` | 每个变体可携带不同数据 |
| 空值表达 | `null` | `nil` | `Option<T>` |
| 空值安全 | NPE 运行时崩溃 | nil panic 运行时崩溃 | **编译期强制处理** |
| 模式匹配 | `switch`（弱） | `switch` | `match`（穷举，编译器检查） |
| 类型层次 | interface + class 继承 | interface | enum 变体 |

**一句话**：Java/Go 需要 `interface + 多个 class/struct` 表达的东西，Rust 用一个 `enum` 搞定，而且编译器保证你处理了所有情况。

## 枚举的三种变体形式

```rust
enum OrderType {
    Market,                                  // 1. 无数据变体（类似传统枚举）
    Limit { price: f64 },                    // 2. 结构体变体（命名字段）
    StopLimit { trigger: f64, price: f64 },  // 3. 结构体变体（多字段）
}

enum Message {
    Quit,                   // 无数据
    Text(String),           // 元组变体（单字段）
    Move { x: i32, y: i32 }, // 结构体变体
    Color(u8, u8, u8),      // 元组变体（多字段）
}
```

### Java 等价物

```java
// Rust 的一个 enum 在 Java 里需要这样：
sealed interface OrderType permits Market, Limit, StopLimit {}
record Market() implements OrderType {}
record Limit(double price) implements OrderType {}
record StopLimit(double trigger, double price) implements OrderType {}
```

### Go 等价物

```go
// Go 没有原生支持，通常用 interface + type assertion
type OrderType interface { orderType() }
type Market struct{}
type Limit struct{ Price float64 }
// 编译器不检查是否处理了所有类型...
```

## match 穷举匹配

Rust 的 `match` **必须覆盖所有可能**，遗漏会编译错误：

```rust
fn describe(order_type: &OrderType) -> String {
    match order_type {
        OrderType::Market => "市价单".to_string(),
        OrderType::Limit { price } => format!("限价单 @ {}", price),
        OrderType::StopLimit { trigger, price } => {
            format!("止损限价 触发:{} 限价:{}", trigger, price)
        }
        // 如果少写一个变体 → 编译错误！
    }
}
```

### match 的解构能力

```rust
match event {
    // 解构结构体变体，绑定字段到局部变量
    OrderEvent::Created { order_id, side, .. } => {
        // order_id 和 side 可直接使用
        // .. 忽略其余字段
    }
    // 用 | 匹配多个变体
    OrderEvent::FullFill { .. } | OrderEvent::Cancelled { .. } => {
        println!("终态事件");
    }
    // _ 通配符匹配剩余所有
    _ => {}
}
```

### matches! 宏

简单的布尔匹配可以用 `matches!` 宏简化：

```rust
// 冗长写法
fn is_terminal(event: &OrderEvent) -> bool {
    match event {
        OrderEvent::FullFill { .. } | OrderEvent::Cancelled { .. } => true,
        _ => false,
    }
}

// 简洁写法
fn is_terminal(event: &OrderEvent) -> bool {
    matches!(event, OrderEvent::FullFill { .. } | OrderEvent::Cancelled { .. })
}
```

## Option\<T\>——消灭 null

Rust 标准库中最重要的枚举：

```rust
enum Option<T> {
    Some(T),    // 有值
    None,       // 无值
}
```

### 为什么比 null/nil 好？

```java
// Java：编译通过，运行时爆炸
String name = null;
int len = name.length();  // NullPointerException!

// Go：编译通过，运行时 panic
var s *string = nil
fmt.Println(*s)  // panic: nil pointer dereference
```

```rust
// Rust：编译就不让过
let name: Option<String> = None;
// name.len();  // 编译错误！Option<String> 没有 len() 方法
// 必须先处理 None 的情况：
if let Some(n) = name {
    println!("{}", n.len());
}
```

### Option 的常用方法

```rust
let price: Option<f64> = Some(50000.0);

// 1. unwrap——有值就取出，None 则 panic（谨慎使用！）
let p = price.unwrap();

// 2. unwrap_or——None 时用默认值
let p = price.unwrap_or(0.0);

// 3. map——转换内部值（None 保持 None）
let doubled = price.map(|p| p * 2.0);  // Some(100000.0)

// 4. and_then——链式 Option 操作（flatMap）
let result = price
    .and_then(|p| if p > 0.0 { Some(p) } else { None });

// 5. is_some / is_none
if price.is_some() { ... }
```

### Option 链式操作对比

```rust
// 不好：嵌套 match
fn get_pnl(positions: &[Position], symbol: &str, price: f64) -> Option<f64> {
    match find_position(positions, symbol) {
        Some(pos) => Some(pos.size * (price - pos.entry_price)),
        None => None,
    }
}

// 好：链式 map
fn get_pnl(positions: &[Position], symbol: &str, price: f64) -> Option<f64> {
    find_position(positions, symbol)
        .map(|pos| pos.size * (price - pos.entry_price))
}
```

这类似 Java Stream 的 `Optional.map()`，但在 Rust 中是**所有可能为空的值**的标准处理方式。

## if let 与 while let

当只关心一个变体时，`if let` 比 `match` 简洁：

```rust
// match 写法（略显冗余）
match order_type.limit_price() {
    Some(price) => println!("限价: {}", price),
    None => {}
}

// if let 简写
if let Some(price) = order_type.limit_price() {
    println!("限价: {}", price);
}

// 带 else
if let Some(price) = order_type.limit_price() {
    println!("限价: {}", price);
} else {
    println!("无限价");
}
```

## 枚举实现方法

枚举和 struct 一样可以有 `impl` 块：

```rust
impl OrderType {
    fn is_market(&self) -> bool {
        matches!(self, OrderType::Market)
    }

    fn limit_price(&self) -> Option<f64> {
        match self {
            OrderType::Limit { price } => Some(*price),
            OrderType::StopLimit { price, .. } => Some(*price),
            _ => None,
        }
    }
}
```

## 用枚举建模状态机

枚举天然适合状态机——每个状态就是一个变体，状态转换通过消费 `self` 返回新状态：

```
New → Active → PartiallyFilled → Filled
                    ↘ Cancelled
```

```rust
enum OrderStatus {
    New,
    Active,
    PartiallyFilled { filled_so_far: f64 },
    Filled,
    Cancelled { reason: String },
}

impl OrderStatus {
    // 消费旧状态，返回新状态
    fn apply_fill(self, qty: f64, total: f64) -> Option<OrderStatus> {
        match self {
            OrderStatus::Active => { /* 转换到新状态 */ }
            _ => None,  // 非法转换
        }
    }
}
```

使用 `self`（而非 `&self`）消费旧状态，确保状态转换后旧状态不可再用——编译器帮你防止状态机 bug。

## 要点总结

1. **Rust enum ≠ Java/Go enum**：每个变体可携带不同数据，是完整的代数数据类型
2. **Option\<T\> 取代 null**：编译器强制处理空值，消灭 NPE
3. **match 穷举**：遗漏变体 = 编译错误，不可能忘记处理某个分支
4. **matches! 宏**：简单布尔匹配的快捷方式
5. **if let**：只关心一个变体时的简洁写法
6. **Option 链式方法**：`.map()`, `.and_then()`, `.unwrap_or()` 避免嵌套 match
7. **枚举 + 状态机**：消费 self 的状态转换，编译器防止非法状态使用