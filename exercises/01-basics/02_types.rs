/// 阶段1 · 练习2: 基本类型
///
/// Rust 的类型系统比 Java/Go 更精确:
///   - 整数: 明确位数 (i8/u8 ~ i128/u128)
///   - 元组: 固定长度，可混合类型
///   - 数组: 固定长度，同一类型

fn main() {
    // ========================================
    // 1. 整数类型
    // ========================================
    let a: i8 = 127;         // -128 ~ 127
    let b: u8 = 255;         // 0 ~ 255
    let c: i32 = 2_147_483_647; // 默认整数类型
    let d: u64 = 18_446_744_073_709_551_615;
    let e: isize = 42;       // 平台相关 (64位系统 = i64)

    println!("i8={}, u8={}, i32={}, u64={}, isize={}", a, b, c, d, e);

    // 不同进制
    let hex = 0xff;           // 十六进制
    let octal = 0o77;         // 八进制
    let binary = 0b1111_0000; // 二进制
    let byte = b'A';          // 字节 (u8)
    println!("hex={}, octal={}, binary={}, byte={}", hex, octal, binary, byte);

    // ========================================
    // 2. 浮点类型
    // ========================================
    let f1 = 3.14;           // 默认 f64 (Java 的 double)
    let f2: f32 = 2.718;     // 显式指定 f32 (Java 的 float)
    println!("f64={}, f32={}", f1, f2);

    // ========================================
    // 3. 布尔与字符
    // ========================================
    let t = true;
    let ch = '中';  // char 是 4 字节 Unicode，不同于 Java 的 2 字节 UTF-16
    println!("bool={}, char='{}', char size={} bytes", t, ch, std::mem::size_of::<char>());

    // ========================================
    // 4. 元组 (Tuple) — Java/Go 没有的类型
    // ========================================
    // 固定长度，可以混合不同类型
    let tup: (i32, f64, bool) = (500, 6.4, true);

    // 解构 (destructuring)
    let (x, y, z) = tup;
    println!("destructured: x={}, y={}, z={}", x, y, z);

    // 索引访问 (用 .0 .1 .2)
    println!("tup.0={}, tup.1={}, tup.2={}", tup.0, tup.1, tup.2);

    // 函数返回多个值时用元组（类似 Go 的多返回值）
    let (quot, rem) = div_mod(17, 5);
    println!("17 / 5 = {} remainder {}", quot, rem);

    // ========================================
    // 5. 数组 (Array) — 固定长度，栈上分配
    // ========================================
    let arr = [1, 2, 3, 4, 5];       // 类型: [i32; 5]
    let zeros = [0; 10];             // 10 个 0，类型: [i32; 10]

    println!("arr[0]={}, arr.len()={}", arr[0], arr.len());
    println!("zeros.len()={}", zeros.len());

    // 遍历
    for val in arr.iter() {
        print!("{} ", val);
    }
    println!();

    // 注意: 数组越界在运行时 panic（不像 C 的未定义行为）
    // let crash = arr[10]; // ❌ 编译通过，但运行时 panic

    // ========================================
    // 6. 类型转换 — Rust 不做隐式转换！
    // ========================================
    // Java: int x = 5; long y = x;    // 隐式提升
    // Go:   x := int32(5); y := int64(x) // 显式
    // Rust: 必须用 as 显式转换
    let small: i32 = 42;
    let big: i64 = small as i64;  // 必须显式转换
    println!("i32={} → i64={}", small, big);

    let float_val: f64 = 3.99;
    let int_val: i32 = float_val as i32; // 截断，不是四舍五入！
    println!("f64={} → i32={} (truncated!)", float_val, int_val);
}

/// 用元组返回多个值 (类似 Go 的多返回值)
fn div_mod(a: i32, b: i32) -> (i32, i32) {
    (a / b, a % b) // 最后一个表达式即返回值，无需 return
}
