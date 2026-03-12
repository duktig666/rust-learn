# 阶段1 · 第3课：函数与表达式

> 练习代码: `exercises/01-basics/03_functions.rs`

## 最重要的概念：表达式 vs 语句

这是 Java/Go 里**没有**的区分，是理解 Rust 的关键：

```
语句 (Statement): 执行操作，不返回值        → 以分号结尾
表达式 (Expression): 计算并产生值           → 无分号
```

```rust
let y = {
    let x = 3;
    x + 1       // ← 表达式（无分号），这个块的值就是 4
};
// y = 4

let y = {
    let x = 3;
    x + 1;      // ← 加了分号就变成语句，块的值变成 ()
};
// y = ()  ← 单元类型，类似 void
```

**一句话记忆**：Rust 中，最后一行不加分号 = 返回那个值。

## 函数定义

```rust
// 无返回值（返回 unit type ()）
fn greet(name: &str) {
    println!("Hello, {}!", name);
}

// 有返回值 — 最后一行不加分号即为返回值
fn add(a: i32, b: i32) -> i32 {
    a + b    // ← 无分号 = 返回值，不需要 return
}

// 提前返回用 return 关键字
fn abs(x: i32) -> i32 {
    if x < 0 {
        return -x;   // 提前返回用 return + 分号
    }
    x               // 最后一行可以省略 return
}
```

## if 是表达式！

Java/Go 需要三元运算符或提前声明变量，Rust 的 if/else 直接产生值：

```rust
let label = if number > 5 { "big" } else { "small" };
```

## match 也是表达式

```rust
let grade = match score {
    90..=100 => 'A',
    80..=89  => 'B',
    _        => 'F',
};
```

## 函数指针

```rust
let op: fn(i32, i32) -> i32 = add;
op(10, 20)  // 30
```

## 编译器的保姆式提醒

如果你写了 `x + 1;`（表达式结果没用到），编译器会 warning 提醒你。这在实际开发中非常有用。
