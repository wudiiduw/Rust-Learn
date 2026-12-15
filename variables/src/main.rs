fn main() {
    // Rust 默认变量不可变，mut关键字声明这是可变变量
    println!("-----------------------------------");
    let mut x = 5;
    println!("The value of x is: {x}");

    x = 6;
    println!("The value of x is: {x}");

    // 常量：https://kaisery.github.io/trpl-zh-cn/ch03-01-variables-and-mutability.html#%E5%B8%B8%E9%87%8F
    // 常量永远不可变，生命周期同程序运行时间，以全大写命名
    println!("-----------------------------------");
    const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;
    println!("THREE_HOURS_IN_SECONDS is a constant {THREE_HOURS_IN_SECONDS}");

    // 遮蔽（shadowed）: https://kaisery.github.io/trpl-zh-cn/ch03-01-variables-and-mutability.html#%E9%81%AE%E8%94%BD
    // 再次使用 let 时，实际上是在创建一个新变量，因此我们可以改变值的类型，同时继续复用相同的名字
    println!("-----------------------------------");
    let x = 5;

    let x = x + 1;

    {
        let x = x * 2;
        println!("The value of x in the inner scope is: {x}");
    }

    println!("The value of x is: {x}");

    /* -------------------- 数据类型 --------------------- */
    // 整型
    let _: i32 = 1; // 有符号 i8 i16 i32 i64 i128 数字代表bit，isize 架构相关 32位系统i32，64位系统i64
    let _: u32 = 1; // 无符号 u8 u16 u32 u64 u128 数字代表bit，usize 架构相关 32位系统u32，64位系统u64

    // 整型字面值，可以用多种形式写整型
    let _decimal = 1_000; // == 1000
    let _hex = 0xff;
    let _octal = 0o77;
    let _binary = 0b1111_0000;
    let _byte = b'A';

    // 浮点型
    let _: f64 = 2.0; // f64
    let _: f32 = 3.0; // f32

    /* -------------------- 运算 --------------------- */
    // addition
    let _sum = 5 + 10;

    // subtraction
    let _difference = 95.5 - 4.3;

    // multiplication
    let _product = 4 * 30;

    // division
    let _quotient = 56.7 / 32.2;
    let _truncated = -5 / 3; // 结果为 -1

    // remainder
    let _remainder = 43 % 5;

    // 布尔
    let _t = true;
    let _f: bool = false;

    // 字符型: https://kaisery.github.io/trpl-zh-cn/ch03-02-data-types.html#%E5%AD%97%E7%AC%A6%E7%B1%BB%E5%9E%8B
    // Rust 的 char 类型大小为 4 个字节
    let _c = 'z';
    let _z: char = 'ℤ'; // with explicit type annotation
    let _heart_eyed_cat = '😻';

    /* -------------------- 复合类型（compound types） --------------------- */
    // https://kaisery.github.io/trpl-zh-cn/ch03-02-data-types.html#%E5%A4%8D%E5%90%88%E7%B1%BB%E5%9E%8B
    // 元组 是一种将多个不同类型的值组合成一个复合类型的通用方式。元组长度固定
    let _tup: (i32, f64, u8) = (500, 6.4, 1);

    let (_x, _y, _z) = _tup; // 模式匹配（pattern matching）来解构（destructure）元组
    let _x = _tup.0; // 通过索引访问 tuple.index
    let _y = _tup.1;

    /*
      不带任何值的元组有一个特殊名字，叫做 单元（unit）。
      这种值以及其对应的类型都写作 ()，表示空值或空的返回类型。
      如果一个表达式没有返回任何其他值，它就会隐式返回单元值。
    */
    let _unit: () = ();

    // 数组（array）。每个元素都是相同类型。数组长度是固定的。
    let _arr = [1, 2, 3, 4, 5];
    let _arr: [i32; 5] = [1, 2, 3, 4, 5]; // :[type; length]
    let _arr = [3; 5]; // => [3, 3, 3, 3, 3]
    let _x = _arr[0]; // 元素访问
}
