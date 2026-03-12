/// 阶段1 · 练习4: 控制流
///
/// 与 Java/Go 的差异:
///   - 条件不需要括号: if x > 5 (不是 if (x > 5))
///   - loop 是独立的无限循环关键字，可以返回值
///   - 没有 C 风格 for(i=0;i<n;i++)，只有 for..in
///   - if/match/loop 都是表达式，可以产生值

fn main() {
    // ========================================
    // 1. if / else if / else
    // ========================================
    let number = 15;

    // 注意: 条件不需要括号！(加了也不报错，但 clippy 会警告)
    if number % 15 == 0 {
        println!("{} → FizzBuzz", number);
    } else if number % 3 == 0 {
        println!("{} → Fizz", number);
    } else if number % 5 == 0 {
        println!("{} → Buzz", number);
    } else {
        println!("{}", number);
    }

    // if 是表达式（前面讲过）
    let abs_val = if number >= 0 { number } else { -number };
    println!("|{}| = {}", number, abs_val);

    // ========================================
    // 2. loop — 无限循环 + 可返回值
    // ========================================
    // Java: while(true) { ... break; }
    // Go:   for { ... break }
    // Rust: loop { ... break value; }  ← 可以 break 一个值！

    let mut counter = 0;
    let result = loop {
        counter += 1;
        if counter == 10 {
            break counter * 2; // break 带值 → loop 表达式的结果
        }
    };
    println!("loop result = {}", result); // 20

    // ========================================
    // 3. while
    // ========================================
    let mut n = 3;
    while n > 0 {
        println!("{}!", n);
        n -= 1;
        // 注意: Rust 没有 n-- 或 --n
    }
    println!("GO!");

    // ========================================
    // 4. for..in — 唯一推荐的遍历方式
    // ========================================

    // 遍历数组
    let arr = [10, 20, 30, 40, 50];
    for val in arr.iter() {
        print!("{} ", val);
    }
    println!();

    // 遍历范围 (Range)
    // 1..5     → 1,2,3,4     (不含右端，类似 Python)
    // 1..=5    → 1,2,3,4,5   (含右端)
    for i in 1..=5 {
        print!("{} ", i);
    }
    println!();

    // 反向遍历
    for i in (1..=5).rev() {
        print!("{} ", i);
    }
    println!("→ reverse");

    // 带索引遍历 (类似 Go 的 for i, v := range arr)
    for (index, value) in arr.iter().enumerate() {
        println!("  arr[{}] = {}", index, value);
    }

    // ========================================
    // 5. 循环标签 — 控制嵌套循环
    // ========================================
    // Java 也有标签, Go 也有, 语法略不同
    'outer: for i in 0..3 {
        for j in 0..3 {
            if i == 1 && j == 1 {
                println!("breaking outer at ({}, {})", i, j);
                break 'outer; // 跳出外层循环
            }
        }
    }

    // ========================================
    // 6. match — 超强版 switch
    // ========================================
    // 后面模式匹配章节会详细讲，这里先了解基本用法
    let day = 3;
    let day_name = match day {
        1 => "Monday",
        2 => "Tuesday",
        3 => "Wednesday",
        4..=5 => "Thu or Fri",  // 范围匹配
        6 | 7 => "Weekend",     // 多值匹配
        _ => "Invalid",         // 通配符 (必须穷举所有情况!)
    };
    println!("day {} = {}", day, day_name);
}
