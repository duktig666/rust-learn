/// 阶段2 · 练习1: 所有权基础
///
/// 核心规则:
///   1. 每个值有且只有一个所有者
///   2. 同一时刻只能有一个所有者
///   3. 所有者离开作用域 → 值被 drop（自动释放）

fn main() {
    // ========================================
    // 1. 作用域与自动释放
    // ========================================
    {
        let s = String::from("hello"); // s 在这里生效，拥有 "hello"
        println!("inside scope: {}", s);
    } // ← s 离开作用域，String 自动 drop，堆内存被释放
      // 不需要 free()，不需要 GC，编译器自动插入释放代码

    // println!("{}", s); // ❌ 编译错误: s 已经不存在了

    // ========================================
    // 2. 移动 (Move) — 最重要的概念
    // ========================================
    let s1 = String::from("hello");
    let s2 = s1; // s1 的所有权 → 转移给 s2
                  // s1 立即失效！

    // println!("{}", s1); // ❌ 编译错误: value used after move
    println!("s2 = {}", s2); // ✅ s2 是现在的所有者

    // 图解:
    //   转移前: s1 → [ptr|len|cap] → "hello"(堆)
    //   转移后: s1 (失效)
    //           s2 → [ptr|len|cap] → "hello"(堆)
    //
    // 这不是浅拷贝！浅拷贝后两者都有效，Move 后原来的失效。
    // 这保证了同一时刻只有一个变量能释放这块内存 → 无 double free

    // ========================================
    // 3. 函数传参 = Move
    // ========================================
    let s3 = String::from("world");
    takes_ownership(s3); // s3 的所有权转移到函数参数

    // println!("{}", s3); // ❌ s3 已经被 move 了

    // 对比: Java/Go 中传参只是复制引用，调用后变量仍然有效
    // Rust: 传参 = 转移所有权（对于堆分配的类型）

    // ========================================
    // 4. 函数返回 = 转移所有权回来
    // ========================================
    let s4 = gives_ownership();        // 函数返回值的所有权转给 s4
    println!("got ownership: {}", s4);

    let s5 = String::from("hello");
    let s6 = takes_and_gives_back(s5); // s5 move 进去，返回值 move 给 s6
    // println!("{}", s5);             // ❌ s5 已经被 move
    println!("got back: {}", s6);      // ✅

    // ========================================
    // 5. 栈上类型: Copy 而非 Move
    // ========================================
    // 基本类型 (i32, f64, bool, char, 元组等) 在栈上，赋值时 Copy
    let x = 42;
    let y = x; // x 被 Copy，不是 Move
    println!("x={}, y={} — both valid!", x, y); // ✅ 都有效

    // 为什么? 因为整数复制成本极低（就是几个字节的栈内存复制）
    // 没有堆分配 → 不存在 double free 问题 → 不需要 Move 语义

    // Copy 类型一览:
    //   i32, u64, f32, f64, bool, char
    //   元组（如果元素都是 Copy 的）: (i32, bool) ✅
    //   &T（不可变引用）
    //
    // 非 Copy 类型:
    //   String, Vec<T>, HashMap 等堆分配类型
    //   &mut T（可变引用）

    // ========================================
    // 6. 实际场景: 如果需要保留原变量呢？
    // ========================================
    // 方案1: Clone (显式深拷贝)
    let original = String::from("important data");
    let cloned = original.clone(); // 堆上复制一份新的
    println!("original={}, cloned={}", original, cloned); // ✅ 都有效

    // 方案2: 借用 (borrow) — 下一课详讲
    // 不转移所有权，只是"借"来看看
}

fn takes_ownership(s: String) {
    println!("took ownership of: {}", s);
} // s 离开作用域，String 被 drop

fn gives_ownership() -> String {
    let s = String::from("yours");
    s // 所有权转移给调用者
}

fn takes_and_gives_back(s: String) -> String {
    println!("borrowing: {}", s);
    s // 把所有权还回去
}
