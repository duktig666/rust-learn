# 阶段2 · 第5课：生命周期 (Lifetimes)

> 练习代码: `exercises/02-ownership/05_lifetimes.rs`

## 本质

**生命周期 = 编译器验证"引用不能比它指向的数据活得更久"**

```
Java/Go:  GC 保证对象活着 → 引用永远有效 → 不需要关心
Rust:     没有 GC → 编译器需要证明每个引用都有效 → 生命周期标注
```

## 什么时候需要手动标注？

| 场景 | 需要标注？ |
|------|-----------|
| 函数只有一个引用参数 | 不需要（编译器自动推断） |
| 函数有多个引用参数且返回引用 | **需要** |
| struct 持有引用 | **需要** |
| 方法返回 &self 相关的引用 | 不需要（省略规则3） |

**大多数情况不需要手动标注！**

## 标注语法

```rust
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() { x } else { y }
}
```

`'a` 读作 "lifetime a"。含义：返回值至少活得和 x、y 中较短的那个一样久。

**标注不改变实际生命周期**，只是给编译器的声明。

## 三条省略规则

编译器自动推断的规则：

1. **每个引用参数获得独立的生命周期**
2. **只有一个引用参数 → 返回值的生命周期 = 该参数**
3. **有 &self 参数 → 返回值的生命周期 = &self**

```rust
// 规则2 自动推断，不需要标注:
fn first_word(s: &str) -> &str { ... }
// 等价于: fn first_word<'a>(s: &'a str) -> &'a str
```

## struct 持有引用

```rust
struct Excerpt<'a> {
    text: &'a str,  // Excerpt 实例不能比 text 指向的数据活得更久
}
```

## 'static 生命周期

```rust
let s: &'static str = "I live forever";
// 字符串字面量都是 'static，编译到二进制文件中
```

## 实用建议

1. 大部分情况不需要手动标注，编译器会推断
2. 编译器报 "missing lifetime specifier" 时再加
3. 如果标注太复杂，考虑用 owned type（String 而非 &str）
   - 拥有所有权 = 不需要生命周期标注
   - 代价是可能多一次 clone()
