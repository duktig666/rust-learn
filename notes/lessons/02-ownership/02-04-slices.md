# 阶段2 · 第4课：切片 (Slices)

> 练习代码: `exercises/02-ownership/04_slices.rs`

## 切片 = 对集合中连续部分的借用

```
&str    = 字符串切片
&[T]    = 数组/Vec 切片
```

切片不拥有数据，是一个 (ptr, len) 的胖指针。

## 内存图解

```
s:     [ptr|len=11|cap=11] → "hello world"
hello: [ptr|len=5]         → "hello"(指向 s 内部)
world: [ptr|len=5]         →       "world"(指向 s 内部)
```

## 语法

```rust
let s = String::from("hello world");
&s[0..5]    // "hello"
&s[..5]     // "hello"  (省略开头)
&s[6..]     // "world"  (省略结尾)
&s[..]      // "hello world" (完整切片)
```

## 切片保证安全

```rust
let mut s = String::from("hello world");
let word = first_word(&s);  // 不可变借用
s.clear();  // ❌ 编译错误！有不可变借用时不能修改
```

Go/C 中类似操作可能导致悬垂指针，Rust 编译器阻止了这种危险。

## 函数参数的最佳实践

| 接受 | 用参数类型 | 好处 |
|------|-----------|------|
| 字符串 | `&str` 而非 `&String` | 既接受 `&String` 也接受 `&str` |
| 数组/Vec | `&[T]` 而非 `&Vec<T>` | 既接受 Vec 也接受数组和切片 |

## 对比 Go 的 slice

| | Go | Rust |
|---|---|---|
| 共享 | 隐式共享底层数组，修改可能互相影响 | 借用规则保证安全 |
| 修改 | 随时可改，可能产生 bug | 需要 &mut，编译器保证独占 |
| 安全 | 运行时可能越界 panic | 同样运行时 panic，但借用检查更严格 |
