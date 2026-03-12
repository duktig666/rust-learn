# Rust 学习计划

> 面向 Java/Go 开发者，目标：掌握 Rust 并应用于高性能 DEX 引擎开发

## 学习路线总览

```
阶段1: 基础语法 (3-5天)
  ↓
阶段2: 所有权系统 (3-5天)  ← Rust 核心，最重要
  ↓
阶段3: 类型系统与泛型 (3-4天)
  ↓
阶段4: 错误处理与模式匹配 (2-3天)
  ↓
阶段5: 集合与迭代器 (2-3天)
  ↓
阶段6: 并发编程 (4-5天)
  ↓
阶段7: async/await 异步编程 (4-5天)
  ↓
阶段8: 项目实战 (持续)
```

---

## 阶段1: 基础语法与工具链

**目标**：搭建环境，掌握基本语法，理解与 Java/Go 的差异

### 知识点

| 主题 | Java/Go 对比 | Rust |
|------|-------------|------|
| 变量 | 默认可变 | 默认不可变，`mut` 显式声明 |
| 类型推断 | Go 有 `:=` | Rust 有强大的类型推断 |
| 函数 | 常规定义 | `fn`，最后表达式即返回值（无分号） |
| 字符串 | `String` / `string` | `String`（堆）vs `&str`（借用切片） |
| 打印 | `println` / `fmt.Println` | `println!` 宏，`{}` 占位符 |
| 包管理 | Maven/Gradle / go mod | Cargo（构建+包管理+测试一体） |

### 练习

```
exercises/01-basics/
├── 01_variables.rs      # 变量、可变性、常量、遮蔽(shadowing)
├── 02_types.rs           # 基本类型、元组、数组
├── 03_functions.rs       # 函数、表达式 vs 语句
├── 04_control_flow.rs    # if/else, loop, while, for
└── 05_strings.rs         # String vs &str
```

### 要点
- `let` vs `let mut`
- 表达式（有值）vs 语句（无值）—— Go/Java 没有这个区分
- Cargo：`cargo new`, `cargo build`, `cargo run`, `cargo test`

---

## 阶段2: 所有权系统 ⭐⭐⭐

**目标**：理解 Rust 最核心的概念——所有权、借用、生命周期

> 这是 Rust 与 Java/Go 最大的差异。Java 有 GC，Go 有 GC，Rust 没有 GC，靠所有权系统在编译期保证内存安全。

### 知识点

| 概念 | 说明 | Java/Go 对比 |
|------|------|-------------|
| 所有权 | 每个值有且只有一个所有者 | GC 自动管理，无此概念 |
| 移动(Move) | 赋值 = 转移所有权 | 赋值 = 复制引用 |
| 克隆(Clone) | 显式深拷贝 | 自动/隐式 |
| 借用(&) | 不可变引用，可多个 | 类似传引用 |
| 可变借用(&mut) | 可变引用，同时只能一个 | 无此限制 |
| 生命周期('a) | 编译器验证引用有效性 | GC 保证，无需关心 |

### 练习

```
exercises/02-ownership/
├── 01_ownership.rs       # 所有权转移、作用域
├── 02_move.rs            # Move 语义 vs Copy 语义
├── 03_borrowing.rs       # 不可变借用 & 可变借用
├── 04_slices.rs          # 切片（字符串切片、数组切片）
└── 05_lifetimes.rs       # 生命周期标注
```

### 心智模型
```
Java/Go: 变量 → 指向堆上对象 → GC 回收
Rust:    变量 = 拥有值 → 离开作用域自动 drop → 编译器检查借用规则
```

**核心规则**（必须牢记）：
1. 每个值有一个所有者
2. 同一时刻：要么一个 `&mut`，要么多个 `&`，不能同时存在
3. 引用必须始终有效（不能悬垂）

---

## 阶段3: 结构体、枚举与 Trait

**目标**：掌握 Rust 的类型系统，理解 Trait 如何替代接口/继承

### 知识点

| Rust | Java 对比 | Go 对比 |
|------|----------|---------|
| `struct` | class（无继承） | struct |
| `enum` | enum（弱）+ 类层次 | 无直接对应 |
| `impl` | 方法定义 | 方法定义 |
| `trait` | interface | interface（隐式） |
| 泛型 `<T>` | 泛型（有擦除） | 泛型（1.18+） |
| `trait bound` | `<T extends X>` | `[T Constraint]` |

### 练习

```
exercises/03-types/
├── 01_structs.rs         # 定义、方法、关联函数
├── 02_enums.rs           # 枚举、Option<T>、Result<T,E>
├── 03_traits.rs          # 定义 trait、实现 trait
├── 04_generics.rs        # 泛型函数、泛型结构体
└── 05_trait_objects.rs   # dyn Trait（动态分发 vs 静态分发）
```

### 重点
- `enum` 在 Rust 里非常强大（代数数据类型），远超 Java/Go 的枚举
- `Option<T>` 替代 null/nil —— 编译器强制处理空值
- `trait` 类似 Go 的 interface 但需要显式 `impl`

---

## 阶段4: 错误处理与模式匹配

**目标**：掌握 Rust 的错误处理哲学（无异常，用 Result）

### 知识点

| Rust | Java | Go |
|------|------|-----|
| `Result<T, E>` | try-catch Exception | `(value, error)` 多返回值 |
| `?` 操作符 | throws 传播 | `if err != nil { return err }` |
| `match` | switch（弱） | switch |
| `panic!` | throw RuntimeException | panic() |

### 练习

```
exercises/04-error-handling/
├── 01_result.rs          # Result<T,E> 基本用法
├── 02_question_mark.rs   # ? 操作符链式传播
├── 03_custom_errors.rs   # 自定义错误类型
├── 04_pattern_match.rs   # match 穷举、守卫、解构
└── 05_if_let_while.rs    # if let / while let 简写
```

### 要点
- Rust 没有异常！`Result` + `?` 比 Go 的 `if err != nil` 更优雅
- `match` 必须穷举所有情况（编译器检查）
- `anyhow` / `thiserror` 是常用错误处理库

---

## 阶段5: 集合与迭代器

**目标**：掌握标准集合和函数式迭代器链

### 知识点

| Rust | Java | Go |
|------|------|-----|
| `Vec<T>` | ArrayList | slice |
| `HashMap<K,V>` | HashMap | map |
| `iter().map().filter()` | Stream API | 手写 for 循环 |
| 闭包 `\|x\| x+1` | Lambda `x -> x+1` | `func(x) { x+1 }` |

### 练习

```
exercises/05-collections/
├── 01_vec.rs             # Vec 操作
├── 02_hashmap.rs         # HashMap 操作
├── 03_iterators.rs       # 迭代器适配器链
├── 04_closures.rs        # 闭包、Fn/FnMut/FnOnce
└── 05_combinators.rs     # map/filter/fold/collect 实战
```

---

## 阶段6: 并发编程

**目标**：理解 Rust 的并发安全模型（编译器保证无数据竞争）

### 知识点

| Rust | Java | Go |
|------|------|-----|
| `std::thread` | Thread | goroutine |
| `Arc<Mutex<T>>` | synchronized/Lock | sync.Mutex |
| `mpsc::channel` | BlockingQueue | channel |
| `Send + Sync` trait | 无编译器保证 | 无编译器保证 |

### 练习

```
exercises/06-concurrency/
├── 01_threads.rs         # 线程创建、join
├── 02_shared_state.rs    # Arc<Mutex<T>>
├── 03_channels.rs        # mpsc 通道
├── 04_send_sync.rs       # Send/Sync trait 理解
└── 05_atomic.rs          # 原子操作
```

### 优势体会
- Go 的并发靠 race detector（运行时检测），Rust 在编译期就阻止数据竞争
- `Send`/`Sync` 是自动推导的 trait，编译器自动判断类型是否线程安全

---

## 阶段7: async/await 异步编程

**目标**：掌握 Tokio 异步运行时，为 DEX 高性能服务打基础

### 知识点

| 概念 | 说明 |
|------|------|
| `async fn` | 返回 Future 的函数 |
| `.await` | 等待 Future 完成 |
| Tokio | 最流行的异步运行时 |
| `tokio::spawn` | 异步任务生成（类似 go func()） |
| `select!` | 多路复用（类似 Go 的 select） |

### 练习

```
exercises/07-async/
├── 01_async_basics.rs    # async fn / .await
├── 02_tokio_tasks.rs     # tokio::spawn 并发任务
├── 03_channels_async.rs  # tokio::mpsc 异步通道
├── 04_select.rs          # tokio::select! 多路复用
└── 05_tcp_server.rs      # 简单 TCP echo server
```

---

## 阶段8: 项目实战

**目标**：综合运用，构建接近 DEX 场景的项目

### 实战项目

| 项目 | 技能点 | 复杂度 |
|------|--------|--------|
| CLI 工具 | Cargo、错误处理、文件 IO | ⭐⭐ |
| 内存 KV Store | HashMap、并发、trait 设计 | ⭐⭐⭐ |
| 订单簿引擎 | 数据结构、性能优化、测试 | ⭐⭐⭐⭐ |
| WebSocket 服务 | Tokio、异步、序列化 | ⭐⭐⭐⭐ |

---

## 学习资源

| 资源 | 用途 | 链接 |
|------|------|------|
| Rust 程序设计语言（中文） | 官方教材中文版，首选 | kaisery.github.io/trpl-zh-cn |
| The Rust Book | 官方教材英文原版 | doc.rust-lang.org/book |
| Rust by Example | 示例驱动学习 | doc.rust-lang.org/rust-by-example |
| Rustlings | 小练习巩固 | github.com/rust-lang/rustlings |
| Exercism Rust Track | 进阶练习 | exercism.org/tracks/rust |

## 学习方式

每个阶段的流程：
1. **我讲解** —— 概念 + 与 Java/Go 对比
2. **看示例** —— 代码演示
3. **你练习** —— 完成练习文件
4. **我点评** —— review 代码，指出 Rust 惯用写法
5. **下一阶段**

准备好后，告诉我 **"开始阶段1"**，我们就正式开始！
