# 阶段1 · 第5课：String vs &str

> 练习代码: `exercises/01-basics/05_strings.rs`

## 为什么有两种字符串？

Java/Go 里字符串就一种，Rust 里有两种：

```
String  → 堆分配，可变，拥有所有权    类似 Java 的 StringBuilder
&str    → 字符串切片（借用），不可变    类似 Java 的 String（不可变引用）
```

## 内存模型

```
            栈                    堆
          ┌──────┐              ┌───────────┐
String:   │ ptr ─┼─────────────→│ h e l l o │  拥有这块内存
          │ len  │              └───────────┘
          │ cap  │
          └──────┘

          ┌──────┐              ┌───────────┐
&str:     │ ptr ─┼─────────────→│ h e l l o │  只是指向别人的内存
          │ len  │              └───────────┘
          └──────┘
```

## 创建方式

```rust
// &str — 字符串字面量
let s1: &str = "hello";

// String — 堆分配
let s2 = String::from("hello");
let s3 = "hello".to_string();
let s4 = String::new();              // 空
let s5 = format!("{}-{}", "a", "b"); // 格式化
```

## 互相转换

```rust
// String → &str （几乎零成本）
let owned = String::from("hello");
let borrowed: &str = &owned;

// &str → String （需要分配内存）
let new_owned = borrowed.to_string();
// 或者
let new_owned = String::from(borrowed);
```

## 函数参数建议

**参数用 `&str`**，既能接受 `&String` 也能接受 `&str`：

```rust
fn print_str(s: &str) { ... }

print_str("literal");          // &str ✅
print_str(&my_string);         // &String 自动转 &str ✅
```

## 字符串拼接

```rust
// 方式1: + 运算符（消耗左边的 String！）
let greeting = hello + &world;  // hello 被 move，之后不能用

// 方式2: format! 宏（不消耗，推荐）
let c = format!("{} {}", a, b); // a、b 仍然可用
```

## 字符串切片

```rust
let full = String::from("hello world");
let hello = &full[0..5];   // "hello"
let world = &full[6..];    // "world"
```

**⚠️ 中文注意**：切片按字节索引，中文每个字 3 字节（UTF-8）。

```rust
let chinese = String::from("你好世界");
// &chinese[0..1]  → ❌ panic! 中间切断了
// &chinese[0..3]  → ✅ "你"

// 安全方式: 用 chars()
for ch in chinese.chars() { ... }
```

## 常用方法

```rust
s.len()                    // 字节长度
s.trim()                   // 去空白
s.contains("Rust")         // 包含
s.replace("old", "new")    // 替换
s.to_uppercase()           // 大写
s.split(',').collect::<Vec<&str>>() // 分割
```
