/// 阶段1 · 练习5: String vs &str
///
/// 这是 Rust 新手最常见的困惑点。
///
/// String  = 拥有所有权的字符串 (堆上，可增长)
/// &str    = 字符串切片/借用 (指向某处的 UTF-8 数据)
///
/// 类比:
///   Java:  StringBuilder (可变, 拥有)  vs  String (不可变引用)
///   Go:    strings.Builder             vs  string

fn main() {
    // ========================================
    // 1. 字符串字面量是 &str
    // ========================================
    let s1: &str = "hello"; // 编译到二进制文件中，生命周期是 'static
    println!("&str: {}", s1);

    // ========================================
    // 2. String — 堆分配，可变
    // ========================================
    let mut s2 = String::from("hello"); // 从 &str 创建 String
    s2.push(' ');                        // 追加字符
    s2.push_str("world");               // 追加字符串
    println!("String: {}", s2);          // "hello world"

    // 其他创建方式
    let s3 = "hello".to_string();       // &str → String
    let s4 = String::new();             // 空字符串
    let s5 = format!("{}-{}", "hello", "world"); // 格式化创建
    println!("s3={}, s4='{}', s5={}", s3, s4, s5);

    // ========================================
    // 3. String → &str (解引用强制转换)
    // ========================================
    let owned = String::from("hello");
    let borrowed: &str = &owned;        // String → &str (几乎零成本)
    print_str(borrowed);
    print_str(&owned);                  // 也可以直接传 &String，自动转 &str

    // &str → String (需要分配内存)
    let _new_owned = borrowed.to_string();

    // ========================================
    // 4. 字符串拼接
    // ========================================
    // 方式1: + 运算符 (消耗左边的 String)
    let hello = String::from("hello");
    let world = String::from(" world");
    let greeting = hello + &world; // hello 被 move 了，之后不能用
    // println!("{}", hello);      // ❌ hello 已经被 move
    println!("+ concat: {}", greeting);

    // 方式2: format! 宏 (不消耗任何一个，推荐)
    let a = String::from("hello");
    let b = String::from("world");
    let c = format!("{} {}", a, b);
    println!("format!: {}", c);
    println!("a and b still alive: {} {}", a, b); // ✅

    // ========================================
    // 5. 字符串切片
    // ========================================
    let full = String::from("hello world");
    let hello_slice = &full[0..5];  // "hello"
    let world_slice = &full[6..];   // "world"
    println!("slices: '{}' '{}'", hello_slice, world_slice);

    // ⚠️ 注意: 切片是按字节索引的，对中文要小心！
    let chinese = String::from("你好世界");
    // let bad = &chinese[0..1]; // ❌ panic! 中文一个字 3 字节，不能在中间切
    let good = &chinese[0..3];    // ✅ "你" (3 字节)
    println!("Chinese slice: {}", good);

    // 安全的方式: 用 chars()
    for ch in chinese.chars() {
        print!("{} ", ch);
    }
    println!();

    // ========================================
    // 6. 常用方法
    // ========================================
    let s = String::from("  Hello, Rust!  ");
    println!("len: {}", s.len());               // 字节长度
    println!("trim: '{}'", s.trim());           // 去空白
    println!("contains: {}", s.contains("Rust"));
    println!("replace: {}", s.replace("Rust", "World"));
    println!("to_upper: {}", s.to_uppercase());

    // split
    let csv = "a,b,c,d";
    let parts: Vec<&str> = csv.split(',').collect();
    println!("split: {:?}", parts); // ["a", "b", "c", "d"]
}

/// 函数参数推荐用 &str — 既能接受 &String 也能接受 &str
fn print_str(s: &str) {
    println!("print_str: {}", s);
}
