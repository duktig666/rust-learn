/// 阶段2 · 练习5: 生命周期 (Lifetimes)
///
/// 生命周期解决的问题: 防止悬垂引用 (dangling reference)
///
/// 核心思想: 引用不能比它指向的数据活得更久
///
/// 标注语法: 'a 读作 "lifetime a"，只是给编译器看的标记
///           不改变实际生命周期，只是告诉编译器"这些引用活得一样久"

fn main() {
    // ========================================
    // 1. 悬垂引用 — 生命周期要解决的问题
    // ========================================

    // 下面的代码如果编译通过就会产生悬垂引用:
    // let r;
    // {
    //     let x = 5;
    //     r = &x;       // x 的引用
    // }                  // x 在这里被 drop
    // println!("{}", r); // ❌ r 指向已释放的内存！

    // Rust 编译器拒绝这段代码: `x` does not live long enough

    // 正确方式: 确保数据比引用活得更久
    let x = 5;
    let r = &x;
    println!("r = {}", r); // ✅ x 和 r 在同一作用域

    // ========================================
    // 2. 函数返回引用时需要生命周期标注
    // ========================================

    let string1 = String::from("long string");
    let result;
    {
        let string2 = String::from("xyz");
        result = longest(string1.as_str(), string2.as_str());
        // result 的生命周期 = string1 和 string2 中较短的那个
        println!("longest = {}", result);
        // ✅ 在 string2 有效的范围内使用 result
    }
    // println!("{}", result); // ❌ string2 已经 drop 了，result 可能指向它

    // 如果其中一个活得够久，result 可以用到外面:
    let string1 = String::from("long string");
    let result;
    {
        let string2 = String::from("xyz");
        result = longest(string1.as_str(), string2.as_str());
    }
    // 这里其实编译也不会通过，因为编译器保守地认为 result 可能指向 string2
    // 即使实际上 "long string" 更长

    // 安全用法:
    let s1 = String::from("hello");
    let s2 = String::from("hi");
    let longer = longest(&s1, &s2);
    println!("longer = {}", longer); // ✅ s1 和 s2 都还活着

    // ========================================
    // 3. 生命周期标注语法
    // ========================================
    // 'a 是生命周期参数，类似泛型的 <T>
    // fn longest<'a>(x: &'a str, y: &'a str) -> &'a str
    //
    // 含义: x, y, 返回值的引用必须活得一样久（至少 'a）
    // 实际上 'a = x 和 y 中较短的生命周期

    // ========================================
    // 4. 不需要标注的情况 — 省略规则
    // ========================================
    // 编译器自动推断，大多数情况不需要手动写

    // 规则1: 每个引用参数获得独立的生命周期
    // fn foo(x: &str, y: &str) → fn foo<'a, 'b>(x: &'a str, y: &'b str)

    // 规则2: 如果只有一个引用参数，返回值的生命周期 = 该参数
    // fn first_word(s: &str) -> &str → fn first_word<'a>(s: &'a str) -> &'a str

    // 规则3: 如果有 &self 参数，返回值的生命周期 = &self
    // fn method(&self, s: &str) -> &str → 返回值的生命周期 = self

    // 这些都不需要手动标注:
    let s = String::from("hello world");
    let word = first_word(&s);       // 编译器自动推断
    println!("first word: {}", word);

    // ========================================
    // 5. struct 持有引用 — 需要生命周期标注
    // ========================================
    let novel = String::from("Call me Ishmael. Some years ago...");
    let first_sentence;
    {
        let i = novel.find('.').unwrap_or(novel.len());
        first_sentence = &novel[..i];
    }
    // 创建持有引用的 struct
    let excerpt = Excerpt {
        text: first_sentence,
    };
    println!("excerpt: {}", excerpt.text);
    // ✅ novel 还活着，excerpt 中的引用有效

    // ========================================
    // 6. 'static 生命周期
    // ========================================
    // 'static = 引用在整个程序运行期间有效
    let s: &'static str = "I live forever"; // 字符串字面量都是 'static
    println!("{}", s);

    // 所有字符串字面量 "..." 都是 &'static str
    // 因为它们编译到二进制文件里，程序运行期间始终存在

    // ========================================
    // 7. 实际建议
    // ========================================
    // 对于初学者:
    // 1. 大部分情况不需要手动标注，编译器会自动推断
    // 2. 编译器报错 "missing lifetime specifier" 时再加
    // 3. 如果标注太复杂，考虑用 owned type (String 而非 &str)
    //    拥有所有权 = 不需要生命周期标注
    //    代价是可能多一次 clone()

    println!("\n=== Summary ===");
    println!("Lifetimes prevent dangling references at compile time.");
    println!("Most cases are auto-inferred. Add annotations when the compiler asks.");
}

/// 返回两个字符串切片中较长的那个
/// 因为返回引用，编译器需要知道返回值的生命周期和哪个参数绑定
/// 'a 表示: 返回值至少活得和两个参数中较短的那个一样久
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() {
        x
    } else {
        y
    }
}

/// 只有一个引用参数 → 编译器自动推断生命周期，无需标注
fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &byte) in bytes.iter().enumerate() {
        if byte == b' ' {
            return &s[..i];
        }
    }
    s
}

/// struct 持有引用时必须标注生命周期
/// 含义: Excerpt 实例不能比它内部的 text 引用活得更久
#[derive(Debug)]
struct Excerpt<'a> {
    text: &'a str,
}

/// impl 块也需要声明生命周期
impl<'a> Excerpt<'a> {
    /// 返回 &self 的引用 → 省略规则3：返回值生命周期 = &self
    fn level(&self) -> i32 {
        3
    }

    /// 返回 &str → 省略规则3：返回值生命周期 = &self
    fn announce(&self, announcement: &str) -> &str {
        println!("Attention: {}", announcement);
        self.text
    }
}
