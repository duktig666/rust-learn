# 阶段1 · 第1课：变量与可变性

> 练习代码: `exercises/01-basics/01_variables.rs`

## 核心差异

```
Java:   int x = 5;    x = 10;   // 随便改
Go:     x := 5;       x = 10;   // 随便改
Rust:   let x = 5;    x = 10;   // ❌ 编译错误！默认不可变
        let mut x = 5; x = 10;  // ✅ 需要 mut 显式声明
```

Rust 的设计哲学：**默认不可变（immutable by default）**。这跟 Java/Go 完全相反。好处是编译器能帮你发现意外修改，在并发场景下尤其重要。

## 4 个关键概念

| 概念 | 语法 | 说明 |
|------|------|------|
| 不可变变量 | `let x = 5;` | 默认，不能重新赋值 |
| 可变变量 | `let mut x = 5;` | 显式声明可变 |
| 常量 | `const MAX: u32 = 100;` | 编译期确定，必须标注类型 |
| 遮蔽(Shadowing) | `let x = x + 1;` | 用新的 `let` 重新绑定，可以改变类型 |

## Shadowing vs mut

这是 Rust 独有的概念：

```rust
// Shadowing: 创建新变量，旧的被遮蔽（可以改类型！）
let x = "hello";      // &str
let x = x.len();      // usize  ← 类型变了，合法！

// mut: 同一个变量，只能改值不能改类型
let mut x = "hello";
x = 5;                // ❌ 类型不能变
```

## 类型推断

Rust 有强大的类型推断，大多数情况不需要显式标注：

```rust
let a = 42;       // 推断为 i32 (默认整数类型)
let b = 3.14;     // 推断为 f64 (默认浮点类型)
let c = true;     // bool
let d = 'R';      // char (Unicode, 4 字节)
```

也可以显式标注：`let e: i64 = 1_000_000;`（下划线分隔提高可读性）
