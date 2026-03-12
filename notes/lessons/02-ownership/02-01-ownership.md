# 阶段2 · 第1课：所有权基础

> 练习代码: `exercises/02-ownership/01_ownership.rs`

## 为什么需要所有权？

```
Java/Go:  程序运行 → 产生垃圾 → GC 暂停清理 → 继续运行（有延迟抖动）
Rust:     编译器在编译期就确定每块内存何时释放 → 零运行时开销 → 无 GC 暂停
```

对于 DEX 引擎这种微秒级延迟场景，GC 暂停不可接受。这就是选择 Rust 的核心原因。

## 三条铁律

1. **每个值有且只有一个所有者 (owner)**
2. **同一时刻只能有一个所有者**
3. **当所有者离开作用域，值被自动释放 (drop)**

## 移动 (Move) — 最核心的概念

```rust
let s1 = String::from("hello");
let s2 = s1;    // 所有权转移给 s2，s1 立即失效！
// println!("{}", s1);  // ❌ 编译错误
```

图解：

```
转移前: s1 → [ptr|len|cap] → "hello"(堆)
转移后: s1 (失效)
        s2 → [ptr|len|cap] → "hello"(堆)
```

这不是浅拷贝（浅拷贝后两者都有效）。Move 后原变量失效，保证同一时刻只有一个变量能释放这块内存 → 无 double free。

## 三语言对比

```
Java:  String a = "hello"; String b = a;   → 共享引用，GC 管理
Go:    a := "hello"; b := a;               → 复制 header，共享数据，GC 管理
Rust:  let a = String::from("hello"); let b = a; → 所有权转移，a 失效
```

## 函数传参 = Move

```rust
let s = String::from("hello");
takes_ownership(s);     // s 的所有权转移到函数
// s 不能再用了
```

Java/Go 中传参只是复制引用，Rust 中传参 = 转移所有权。

## Copy 类型 vs Move 类型

| 类型 | 行为 | 原因 |
|------|------|------|
| `i32, f64, bool, char` | Copy（赋值后两者都有效）| 栈上小数据，复制成本极低 |
| `(i32, bool)` | Copy（元素都是 Copy）| 同上 |
| `String, Vec<T>` | Move（赋值后原变量失效）| 堆分配，需要唯一所有者 |

## 如果需要保留原变量？

```rust
// 方案1: clone() 深拷贝
let cloned = original.clone();

// 方案2: 借用 &（下一课）
```
