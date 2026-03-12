# CLAUDE.md - Rust 学习项目

## 项目定位

面向 Java/Go 开发者的 Rust 系统学习项目，目标是掌握 Rust 并应用于 DEX 引擎开发。

## 语言规则

- **代码**：英文
- **文档/教学/解释**：中文
- **回答**：中文

## 学习内容输出规则

学习过程中产生的有价值内容必须及时输出到对应位置：

| 内容类型 | 输出位置 | 说明 |
|----------|----------|------|
| 练习代码 | `exercises/<阶段目录>/` | 可编译运行的 .rs 文件 |
| 课程内容 | `notes/lessons/` | 每课的完整讲解（概念、对比、图解、要点），方便复习 |
| 重点机制 | `notes/deep-dive/` | 所有权、生命周期等核心机制的深度解析 |
| 问题与答案 | `notes/qa/` | 学习中遇到的问题及解答 |
| 代码示例 | `notes/examples/` | 独立的示例代码片段 |
| 易错点/陷阱 | `notes/pitfalls.md` | 常见错误、编译器报错解读 |
| Java/Go 对比 | `notes/comparison.md` | 三语言对比速查表 |
| 学习计划 | `notes/plan/` | 学习路线和进度 |

## 目录结构

```
rust-learn/
├── CLAUDE.md              # 项目规则（本文件）
├── exercises/             # 练习代码（按阶段组织）
│   ├── 01-basics/
│   ├── 02-ownership/
│   ├── 03-types/
│   ├── 04-error-handling/
│   ├── 05-collections/
│   ├── 06-concurrency/
│   ├── 07-async/
│   └── 08-projects/
├── notes/
│   ├── plan/              # 学习计划
│   ├── lessons/           # 教学讲解
│   ├── deep-dive/         # 核心机制深度解析
│   ├── qa/                # 问题与答案
│   ├── examples/          # 代码示例
│   ├── pitfalls.md        # 易错点汇总
│   └── comparison.md      # Java/Go/Rust 对比速查
└── src/                   # 实战项目代码
```

## 输出原则

1. **及时输出**：讲解完一个知识点，立即生成对应的文件
2. **课程完整保存**：每一课的讲解内容（概念、对比、图解、要点）输出到 `notes/lessons/` 对应的 md 文件，方便脱离对话上下文独立复习
3. **可运行**：练习代码必须能 `cargo run` 或 `cargo test` 通过
4. **有对比**：重要概念附上 Java/Go 对比，利用已有经验加速理解
5. **渐进式**：示例从简单到复杂，逐步引入新概念