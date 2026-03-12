/// 阶段2 · 练习4: 切片 (Slices)
///
/// 切片 = 对集合中连续部分的借用
///   &str    = 字符串切片
///   &[T]    = 数组/Vec 切片
///
/// 切片不拥有数据，是一个 (ptr, len) 的胖指针

fn main() {
    // ========================================
    // 1. 字符串切片 &str
    // ========================================
    let s = String::from("hello world");

    // &s[start..end] 创建切片（左闭右开）
    let hello = &s[0..5];    // "hello"
    let world = &s[6..11];   // "world"
    println!("{} {}", hello, world);

    // 语法糖
    let hello = &s[..5];     // 从头开始可省略 0
    let world = &s[6..];     // 到末尾可省略 end
    let full = &s[..];       // 完整切片
    println!("{} {} {}", hello, world, full);

    // 图解:
    //  s:     [ptr|len=11|cap=11] → "hello world"
    //  hello: [ptr|len=5]         → "hello"(指向 s 内部)
    //  world: [ptr|len=5]         →       "world"(指向 s 内部)

    // ========================================
    // 2. 切片保证安全
    // ========================================
    let mut s = String::from("hello world");
    let word = first_word(&s); // 借用 s 的一部分
    println!("first word: {}", word);

    // s.clear(); // ❌ 不能在有不可变借用(&str)时修改 s
    //               因为 clear 需要 &mut s，而 word 是 &s 的切片

    // 在 Go/C 中，类似操作可能导致 word 变成悬垂指针
    // Rust 编译器阻止了这种危险

    // word 不再使用后，可以修改了
    let word_owned = word.to_string(); // 拷贝出来
    println!("saved: {}", word_owned);
    s.clear(); // ✅ 现在可以了
    println!("s cleared: '{}'", s);

    // ========================================
    // 3. 数组切片 &[T]
    // ========================================
    let arr = [1, 2, 3, 4, 5];
    let slice = &arr[1..4]; // [2, 3, 4]
    println!("array slice: {:?}", slice);

    // Vec 的切片
    let vec = vec![10, 20, 30, 40, 50];
    let mid = &vec[1..4]; // [20, 30, 40]
    println!("vec slice: {:?}", mid);

    // 切片的方法
    println!("len={}, first={:?}, last={:?}",
        slice.len(),
        slice.first(),
        slice.last()
    );

    // 遍历
    for (i, val) in slice.iter().enumerate() {
        println!("  slice[{}] = {}", i, val);
    }

    // ========================================
    // 4. 可变切片 &mut [T]
    // ========================================
    let mut data = vec![5, 3, 1, 4, 2];
    let slice = &mut data[..]; // 可变切片
    slice.sort();              // 原地排序
    println!("sorted: {:?}", data);

    // ========================================
    // 5. 函数参数用切片 — 更通用
    // ========================================
    // 用 &[i32] 而非 &Vec<i32>，既能接受 Vec 也能接受数组
    let arr = [1, 2, 3];
    let vec = vec![4, 5, 6];

    println!("arr sum = {}", sum(&arr));     // 数组 → &[i32] ✅
    println!("vec sum = {}", sum(&vec));     // Vec → &[i32] ✅
    println!("partial sum = {}", sum(&vec[0..2])); // 切片 → &[i32] ✅

    // 类似道理: 函数参数用 &str 而非 &String
    // &str 可以接受: &String, &str, 字符串切片

    // ========================================
    // 6. 对比 Go 的 slice
    // ========================================
    // Go:  s := []int{1,2,3}; t := s[1:3]
    //      → t 和 s 共享底层数组，修改 t 会影响 s（隐式共享，容易出 bug）
    //
    // Rust: let s = vec![1,2,3]; let t = &s[1..3];
    //       → t 是不可变借用，不能修改
    //       → 如果要修改，需要 &mut，编译器保证同时只有一个人在改
    //       → 不会出现"悄悄被别人改了"的问题
}

/// 返回第一个单词的切片
/// 参数用 &str 而非 &String，更通用
fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &byte) in bytes.iter().enumerate() {
        if byte == b' ' {
            return &s[..i];
        }
    }
    s // 没有空格，整个字符串就是第一个"单词"
}

/// 参数用 &[i32] — 既能接受 &Vec<i32> 也能接受 &[i32; N]
fn sum(numbers: &[i32]) -> i32 {
    numbers.iter().sum()
}
