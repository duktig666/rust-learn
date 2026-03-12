/// 阶段2 · 练习3: 借用 (Borrowing)
///
/// 借用规则:
///   - &T:  不可变借用，可以同时存在多个
///   - &mut T: 可变借用，同一时刻只能有一个
///   - 不能同时有 &T 和 &mut T
///   - 引用不能比所有者活得更久（防止悬垂引用）

fn main() {
    // ========================================
    // 1. 不可变借用 (&)
    // ========================================
    let s1 = String::from("hello");

    // 用 & 创建引用，不转移所有权
    let len = calculate_length(&s1); // 借用 s1
    println!("'{}' has length {}", s1, len); // ✅ s1 仍然有效！

    // 对比 Move 版本:
    // let len = calculate_length_move(s1);  // s1 被 move
    // println!("{}", s1);                    // ❌ 不能用了

    // ========================================
    // 2. 多个不可变借用 — 完全 OK
    // ========================================
    let s = String::from("shared");
    let r1 = &s;
    let r2 = &s;
    let r3 = &s;
    println!("Three refs: {}, {}, {}", r1, r2, r3); // ✅

    // 为什么允许？因为大家都只是在"看"，不会修改数据
    // 类比: 图书馆的书，多人同时阅读没问题

    // ========================================
    // 3. 可变借用 (&mut)
    // ========================================
    let mut s = String::from("hello");

    change(&mut s); // 借出可变引用，函数可以修改
    println!("after change: {}", s); // "hello, world"

    // ========================================
    // 4. 可变借用的限制: 同一时刻只能有一个
    // ========================================
    let mut data = String::from("data");

    let r1 = &mut data;
    // let r2 = &mut data; // ❌ 不能同时有两个 &mut
    r1.push_str("!");
    println!("r1 = {}", r1);
    // 现在 r1 不再使用，后面可以再创建新的 &mut
    let r2 = &mut data; // ✅ r1 已经不再使用了
    r2.push_str("!");
    println!("r2 = {}", r2);

    // 为什么限制？防止数据竞争 (data race):
    // - 两个指针同时指向同一数据
    // - 至少一个在写
    // → Rust 在编译期就阻止这种情况！

    // ========================================
    // 5. 不可变借用和可变借用不能共存
    // ========================================
    let mut s = String::from("hello");

    let r1 = &s;     // ✅ 不可变借用
    let r2 = &s;     // ✅ 多个不可变借用 OK
    println!("r1={}, r2={}", r1, r2);
    // r1, r2 到这里最后一次使用，之后不再活跃

    let r3 = &mut s;  // ✅ r1, r2 已经不活跃了，可以创建 &mut
    r3.push_str(" world");
    println!("r3={}", r3);

    // 如果 r1 还在使用，就不行:
    // let r1 = &s;
    // let r3 = &mut s;  // ❌ 不能同时有 & 和 &mut
    // println!("{}, {}", r1, r3);

    // 这个规则叫 NLL (Non-Lexical Lifetimes)
    // 引用的生命周期到最后一次使用为止，不是到作用域结束

    // ========================================
    // 6. 实际场景: 遍历时不能修改
    // ========================================
    let mut scores = vec![90, 85, 78, 92];

    // 正确方式: 先收集需要修改的信息，再修改
    let indices_to_fix: Vec<usize> = scores
        .iter()
        .enumerate()
        .filter(|(_, &score)| score < 80)
        .map(|(i, _)| i)
        .collect();

    for i in indices_to_fix {
        scores[i] = 80; // 补齐到及格线
    }
    println!("fixed scores: {:?}", scores);

    // ========================================
    // 7. 引用作为 struct 的视图
    // ========================================
    let name = String::from("Alice");
    let age = 30;
    let user = User { name: &name, age };
    println!("user: {} ({})", user.name, user.age);
    println!("original name still valid: {}", name); // ✅
}

/// 不可变借用: 只读，不修改，不获取所有权
fn calculate_length(s: &String) -> usize {
    // s.push_str("!"); // ❌ 不可变借用不能修改
    s.len()
} // s（引用）离开作用域，但它只是借用，不 drop 原始数据

/// 可变借用: 可以修改
fn change(s: &mut String) {
    s.push_str(", world");
}

/// struct 里持有引用（需要生命周期标注，下节课详讲）
struct User<'a> {
    name: &'a str, // 借用外部的字符串
    age: u32,
}
