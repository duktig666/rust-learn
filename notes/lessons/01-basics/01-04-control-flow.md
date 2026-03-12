# 阶段1 · 第4课：控制流

> 练习代码: `exercises/01-basics/04_control_flow.rs`

## 与 Java/Go 的差异

- **没有括号**：`if x > 5` 不是 `if (x > 5)`
- **`loop`**：无限循环关键字，比 `while true` 更清晰，且可以返回值
- **`for in`**：唯一推荐的遍历方式（没有 C 风格 `for(i=0;i<n;i++)`）
- **没有 `++` / `--`**：用 `n += 1` / `n -= 1`

## if / else

```rust
// 条件不需要括号
if number % 15 == 0 {
    println!("FizzBuzz");
} else if number % 3 == 0 {
    println!("Fizz");
} else {
    println!("{}", number);
}

// if 是表达式，可以赋值
let abs_val = if number >= 0 { number } else { -number };
```

## loop — 可返回值的无限循环

这是 Rust 独有的：`break` 可以带一个值作为 `loop` 表达式的结果。

```rust
let result = loop {
    counter += 1;
    if counter == 10 {
        break counter * 2;   // break 带值！
    }
};
// result = 20
```

对比：
- Java: `while(true) { ... break; }` — break 不能带值
- Go: `for { ... break }` — break 不能带值

## for..in 遍历

```rust
// 遍历数组
for val in arr.iter() { ... }

// 遍历范围
for i in 1..5   { ... }   // 1,2,3,4     (不含右端)
for i in 1..=5  { ... }   // 1,2,3,4,5   (含右端)

// 反向
for i in (1..=5).rev() { ... }

// 带索引（类似 Go 的 for i, v := range arr）
for (index, value) in arr.iter().enumerate() { ... }
```

## 循环标签

控制嵌套循环的 break/continue：

```rust
'outer: for i in 0..3 {
    for j in 0..3 {
        if i == 1 && j == 1 {
            break 'outer;   // 跳出外层循环
        }
    }
}
```

## match 初览

超强版 switch，必须穷举所有情况：

```rust
let day_name = match day {
    1 => "Monday",
    4..=5 => "Thu or Fri",   // 范围匹配
    6 | 7 => "Weekend",      // 多值匹配
    _ => "Invalid",          // 通配符（必须有！）
};
```

后面模式匹配章节会深入讲解。
