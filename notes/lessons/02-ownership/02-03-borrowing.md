# 阶段2 · 第3课：借用 (Borrowing)

> 练习代码: `exercises/02-ownership/03_borrowing.rs`

## 心智模型

```
Move  = 把书送给别人（你没了）
Clone = 复印一本给别人（你还有，但有成本）
&     = 把书借给别人看（你还有，零成本，但别人不能涂改）
&mut  = 把书借给别人改（你还有，但同时只能借给一个人改）
```

## 借用规则

```
在同一作用域内:
  ✅ 可以有多个不可变引用 (&T)    → 多人同时阅读
  ✅ 可以有一个可变引用 (&mut T)  → 一人独占修改
  ❌ 不能同时有 &T 和 &mut T     → 有人在读时不能改
```

## 不可变借用 &

```rust
fn calculate_length(s: &String) -> usize {
    s.len()  // 只读，不获取所有权
}

let s = String::from("hello");
let len = calculate_length(&s);  // 借用
println!("{}", s);               // ✅ s 仍然有效
```

多个不可变借用同时存在完全 OK——大家都只是在"看"。

## 可变借用 &mut

```rust
fn change(s: &mut String) {
    s.push_str(", world");
}

let mut s = String::from("hello");
change(&mut s);  // 可变借用，函数可以修改
```

**限制**：同一时刻只能有一个 `&mut`。防止数据竞争。

## NLL (Non-Lexical Lifetimes)

引用的生命周期到**最后一次使用**为止，不是到作用域结束：

```rust
let mut s = String::from("hello");
let r1 = &s;
let r2 = &s;
println!("{}, {}", r1, r2);   // r1, r2 最后一次使用
let r3 = &mut s;               // ✅ r1, r2 已经不活跃了
```

## Java/Go 对比

| 场景 | Java/Go | Rust |
|------|---------|------|
| 防数据竞争 | 运行时 (synchronized/Mutex/race detector) | 编译期保证 |
| 函数参数 | 总是复制引用 | 借用(&)或转移(Move) |
| 可变性 | 运行时检查或不检查 | 编译期 &T vs &mut T |
