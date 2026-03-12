# 阶段1 · 第2课：基本类型

> 练习代码: `exercises/01-basics/02_types.rs`

## 与 Java/Go 的类型对比

| 类别 | Java | Go | Rust |
|------|------|----|------|
| 整数 | `int`(32) `long`(64) | `int` `int32` `int64` | `i32` `i64` `u32` `u64` 等 |
| 浮点 | `float` `double` | `float32` `float64` | `f32` `f64` |
| 布尔 | `boolean` | `bool` | `bool` |
| 字符 | `char`(2字节UTF-16) | 无(用rune=int32) | `char`(4字节Unicode) |
| 元组 | 无 | 多返回值模拟 | `(i32, f64, bool)` |
| 数组 | `int[]` 动态 | `[5]int` 固定 | `[i32; 5]` 固定 |

## 整数类型

Rust 的整数类型很明确——`i` 有符号，`u` 无符号，数字是位数：

```
i8  i16  i32  i64  i128  isize
u8  u16  u32  u64  u128  usize   ← usize 用于索引，类似 Go 的 int
```

不同进制写法：`0xff`（十六进制）、`0o77`（八进制）、`0b1111_0000`（二进制）、`b'A'`（字节 u8）

## 元组 (Tuple)

Java/Go 没有的类型。固定长度，可混合不同类型：

```rust
let tup: (i32, f64, bool) = (500, 6.4, true);

// 解构
let (x, y, z) = tup;

// 索引访问
tup.0  tup.1  tup.2

// 函数返回多值（类似 Go 的多返回值）
fn div_mod(a: i32, b: i32) -> (i32, i32) {
    (a / b, a % b)
}
```

## 数组 (Array)

固定长度，栈上分配：

```rust
let arr = [1, 2, 3, 4, 5];    // 类型: [i32; 5]
let zeros = [0; 10];           // 10 个 0
```

越界访问在运行时 panic（不像 C 的未定义行为，比 C 安全）。

## 类型转换

**Rust 不做隐式类型转换！** 必须用 `as` 显式转换：

```rust
let small: i32 = 42;
let big: i64 = small as i64;     // 必须显式

let float_val: f64 = 3.99;
let int_val: i32 = float_val as i32;  // 截断为 3，不是四舍五入！
```

对比：Java 有隐式提升 `int → long`，Go 也必须显式转换。
