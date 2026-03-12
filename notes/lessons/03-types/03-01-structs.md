# 阶段3 第1课：结构体（Struct）

## 概述

Struct 是 Rust 中定义自定义类型的主要方式，类似 Java 的 class（无继承）和 Go 的 struct。Rust 的 struct 通过与所有权系统的结合，在方法调用时提供了更精确的控制。

## 核心对比

| 特性 | Java | Go | Rust |
|------|------|----|------|
| 定义 | `class` | `struct` | `struct` |
| 继承 | `extends` | 无（组合） | 无（组合 + Trait） |
| 方法定义 | 在 class 内部 | `func (s *S) method()` | `impl S { fn method(&self) }` |
| 构造 | `new ClassName()` | `S{field: val}` | `S { field: val }`（无 new 关键字） |
| 默认可见性 | package-private | 首字母大写=公开 | **私有**（`pub` 显式公开） |
| null/零值 | null | 零值自动初始化 | **无零值，所有字段必须初始化** |

**关键差异**：Rust 没有 null，没有零值，创建结构体时**每个字段都必须赋值**。这从根本上消除了空指针问题。

## 三种 Struct 形式

### 1. 命名字段结构体（最常用）

```rust
struct Order {
    id: u64,
    price: f64,
    quantity: f64,
    side: String,
}

// 实例化——所有字段必须赋值
let order = Order {
    id: 1,
    price: 50000.0,
    quantity: 0.5,
    side: "buy".to_string(),
};
```

类似 Go 的 struct literal，但 Rust **不允许省略字段**（Go 会用零值填充）。

### 2. 元组结构体（Newtype Pattern）

```rust
struct Price(f64);
struct Quantity(f64);
struct OrderId(u64);
```

用途：**类型安全包装**。在 Java/Go 里 price 和 quantity 都是 `double`/`float64`，容易传错参数。元组结构体让编译器帮你检查：

```rust
fn calculate_total(price: Price, qty: Quantity) -> f64 { ... }

// 编译错误！类型不匹配
// calculate_total(Quantity(0.5), Price(50000.0));
```

### 3. 单元结构体

```rust
struct Placeholder;
```

没有字段，通常用于 Trait 实现的标记类型。后面学 Trait 时会用到。

## impl 块：关联函数与方法

Rust 把方法定义放在独立的 `impl` 块中（不在 struct 定义内部）：

```rust
impl Order {
    // 关联函数（无 self），用 :: 调用
    // 类似 Java 的 static method
    fn new(id: u64, price: f64) -> Self {
        Order { id, price, quantity: 0.0, side: String::new() }
    }

    // 方法（有 self），用 . 调用
    fn total(&self) -> f64 {
        self.price * self.quantity
    }
}

// 调用：
let order = Order::new(1, 50000.0);   // :: 调用关联函数
let t = order.total();                 // .  调用方法
```

**Go 对比**：

```go
// Go 的方法定义
func (o *Order) Total() float64 {
    return o.Price * o.Quantity
}

// Rust 的方法定义
impl Order {
    fn total(&self) -> f64 {
        self.price * self.quantity
    }
}
```

结构很相似，但 Rust 把所有方法集中在 `impl` 块中。

## self 的三种形式（核心重点）

这是 Rust struct 最重要的特点，直接对应阶段2学的所有权系统：

| 形式 | 含义 | 调用后原变量 | 使用场景 |
|------|------|-------------|----------|
| `&self` | 不可变借用（只读） | 仍可用 | 查询、获取信息 |
| `&mut self` | 可变借用（可修改） | 仍可用 | 修改自身状态 |
| `self` | 获取所有权（消费） | **不可用！被 move 了** | 转换、Builder 模式 |

```rust
impl Order {
    fn total(&self) -> f64 { ... }           // 只读
    fn update_price(&mut self, p: f64) { ... } // 修改
    fn into_filled(self) -> FilledOrder { ... } // 消费，调用后 order 不可用
}
```

### Go 对比

```go
func (o Order) Total() float64 { ... }    // 值接收器（复制）
func (o *Order) UpdatePrice(p float64) { ... } // 指针接收器（修改）
// Go 没有 "消费所有权" 的概念
```

## 结构体更新语法（`..` 展开）

类似 JavaScript 的展开运算符：

```rust
let config = OrderConfig {
    max_quantity: 1000.0,
    min_quantity: 0.001,
    maker_fee: 0.0002,
    taker_fee: 0.0005,
};

// 只修改费率，其他字段从 config 复制
let vip_config = OrderConfig {
    maker_fee: 0.0001,
    taker_fee: 0.0003,
    ..config    // 其余字段来自 config
};
```

**注意**：`..config` 会 **move** config 中的非 Copy 字段（如 String）。如果所有字段都是 Copy 类型（数字、bool），则 config 仍可用。

## derive 宏：自动实现常用 Trait

```rust
#[derive(Debug, Clone, PartialEq)]
struct Order {
    id: u64,
    price: f64,
}
```

| derive | 功能 | Java 对比 | Go 对比 |
|--------|------|----------|---------|
| `Debug` | `println!("{:?}", x)` 打印调试信息 | `toString()` | `fmt.Sprintf("%+v", x)` |
| `Clone` | `.clone()` 深拷贝 | `.clone()` | 手动复制 |
| `Copy` | 赋值时自动复制（仅简单类型） | 基本类型自动 | 值类型自动 |
| `PartialEq` | `==` 比较 | `.equals()` | 手动 `==` 或 reflect |
| `Hash` | 可作为 HashMap 的 key | `hashCode()` | 手动实现 |
| `Default` | `Default::default()` 默认值 | 无 | 零值 |

## 多个 impl 块

Rust 允许对同一个 struct 写多个 `impl` 块，适合按功能分组：

```rust
// 基本操作
impl Account {
    fn new(id: &str) -> Self { ... }
    fn balance(&self) -> f64 { ... }
}

// 交易操作
impl Account {
    fn freeze(&mut self, amount: f64) -> bool { ... }
    fn settle(&mut self, amount: f64) -> bool { ... }
}
```

在实际项目中，不同 Trait 的实现通常也分到不同的 `impl` 块。

## Builder 模式（链式调用）

利用 `self`（消费所有权）实现链式调用：

```rust
let order = OrderBuilder::new("BTC/USDT")
    .price(50000.0)
    .quantity(0.5)
    .side("buy")
    .build();
```

每个方法签名是 `fn price(mut self, val: f64) -> Self`，消费旧的 self，返回修改后的新 self。这比 Java 的 Builder 更安全——编译器保证你不会在 build 后再次使用 builder。

## 可见性

```rust
// lib.rs
pub struct Order {       // struct 公开
    pub id: u64,         // 字段公开
    price: f64,          // 字段私有！外部无法直接访问
}

impl Order {
    pub fn new() -> Self { ... }  // 方法公开
    fn validate(&self) { ... }    // 方法私有
}
```

**与 Go 对比**：Go 用大写首字母控制可见性，Rust 用 `pub` 关键字。Rust 的 struct 字段**默认全部私有**，需要逐个标记 `pub`。

## 要点总结

1. **三种 struct 形式**：命名字段（最常用）、元组（newtype）、单元（标记）
2. **impl 块**：关联函数（`Self::new()`）和方法（`self.method()`）
3. **self 三种形式**：`&self`（只读）、`&mut self`（修改）、`self`（消费）——直接对应所有权
4. **无 null、无零值**：所有字段必须初始化，从根本上避免空指针
5. **derive 宏**：快速获得 Debug、Clone、PartialEq 等能力
6. **结构体更新语法**：`..other` 展开复制其余字段
7. **Newtype Pattern**：用元组结构体包装基本类型，获得编译期类型安全
