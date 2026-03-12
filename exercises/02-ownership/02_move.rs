/// 阶段2 · 练习2: Move 语义深入
///
/// 哪些操作会触发 Move？
///   - let b = a;          赋值
///   - func(a);            函数传参
///   - vec.push(a);        放入容器
///   - match / if let      模式匹配（某些情况）
///
/// Copy vs Clone:
///   - Copy: 隐式按位复制，栈上小类型自动实现
///   - Clone: 显式深拷贝，需要调用 .clone()

fn main() {
    // ========================================
    // 1. 各种触发 Move 的场景
    // ========================================

    // 场景1: 赋值
    let a = String::from("hello");
    let b = a;
    // println!("{}", a); // ❌ moved

    // 场景2: 函数传参
    let c = String::from("world");
    let len = calculate_length(c);
    // println!("{}", c); // ❌ moved into function
    println!("length = {}", len);

    // 场景3: 放入容器
    let d = String::from("item");
    let mut vec = Vec::new();
    vec.push(d);
    // println!("{}", d); // ❌ moved into vec
    println!("vec = {:?}", vec);

    // 场景4: 从容器中取出
    let mut vec2 = vec![String::from("a"), String::from("b"), String::from("c")];
    let first = vec2.remove(0); // 从 vec 中移出，所有权转给 first
    println!("removed: {}, remaining: {:?}", first, vec2);

    // ========================================
    // 2. Copy trait — 隐式复制
    // ========================================
    // 实现了 Copy trait 的类型，赋值时自动按位复制，原变量仍然有效

    let x: i32 = 42;
    let y = x;        // Copy, 不是 Move
    println!("x={}, y={}", x, y); // ✅ 都有效

    let point = (3.0, 4.0);  // (f64, f64) — 元素都是 Copy → 元组也是 Copy
    let point2 = point;
    println!("point={:?}, point2={:?}", point, point2); // ✅

    // Copy 类型完整清单:
    // ✅ 所有整数/浮点: i8~i128, u8~u128, f32, f64
    // ✅ bool, char
    // ✅ 元组（如果所有元素都是 Copy）
    // ✅ 固定大小数组 [T; N]（如果 T 是 Copy）
    // ✅ 不可变引用 &T
    // ❌ String, Vec<T>, HashMap, Box<T> 等堆类型
    // ❌ 可变引用 &mut T

    // ========================================
    // 3. Clone trait — 显式深拷贝
    // ========================================
    let s1 = String::from("deep copy");
    let s2 = s1.clone(); // 堆上数据完整复制一份
    println!("s1={}, s2={}", s1, s2); // ✅ 都有效

    // Clone vs Copy 的区别:
    // Copy: 隐式，自动发生，成本极低（栈内存按位复制）
    // Clone: 显式，需要调用 .clone()，可能很昂贵（堆内存深拷贝）

    // Vec 的 Clone
    let v1 = vec![1, 2, 3];
    let v2 = v1.clone();
    println!("v1={:?}, v2={:?}", v1, v2);

    // ========================================
    // 4. 自定义 struct 的 Copy 和 Clone
    // ========================================

    // 默认: struct 既不是 Copy 也不是 Clone
    // 需要用 derive 宏显式声明

    // 只有 Clone
    let p1 = PointHeap {
        x: 1.0,
        y: 2.0,
        label: String::from("A"), // String 不是 Copy → 整个 struct 不能 Copy
    };
    let p2 = p1.clone(); // ✅ Clone
    // let p3 = p1; // 这会 Move
    println!("p1={:?}, p2={:?}", p1, p2);

    // 同时有 Copy + Clone（所有字段都是 Copy 时才行）
    let c1 = Color { r: 255, g: 128, b: 0 };
    let c2 = c1;  // Copy, 不是 Move
    println!("c1={:?}, c2={:?}", c1, c2); // ✅ 都有效

    // ========================================
    // 5. Move 在控制流中的影响
    // ========================================
    let name = String::from("Rust");

    // if 分支中 Move 了，后面就不能用了
    let greeting = if name.len() > 3 {
        format!("Hello, {}!", name)   // name 在这里被使用（但 format! 只借用，不 Move）
    } else {
        format!("Hi, {}!", name)
    };
    println!("{}", greeting);
    println!("name still valid: {}", name); // ✅ format! 只借用

    // 但如果显式 Move 了:
    let data = String::from("important");
    let result;
    let moved_data;
    if data.len() > 3 {
        moved_data = data; // Move!
        result = "long";
    } else {
        moved_data = data; // Move!
        result = "short";
    }
    // println!("{}", data); // ❌ data 在两个分支都被 Move 了
    println!("{}: {}", result, moved_data);
}

fn calculate_length(s: String) -> usize {
    s.len()
} // s 在这里被 drop

// 包含 String → 不能 Copy，只能 Clone
#[derive(Debug, Clone)]
struct PointHeap {
    x: f64,
    y: f64,
    label: String, // ← 这个字段阻止了 Copy
}

// 所有字段都是 Copy → 可以同时实现 Copy + Clone
#[derive(Debug, Clone, Copy)]
struct Color {
    r: u8,
    g: u8,
    b: u8,
}
