fn main() {
    /* ---------------------------- 所有权规则 -------------------------------
        Rust 中的每一个值都有一个 所有者（owner）。
        值在任一时刻有且只有一个所有者。
        当所有者离开作用域，这个值将被丢弃。
    */

    /* ---------------------------- String 与所有权 -------------------------------
      需要寻找一个存储在堆上的数据来探索 Rust 是如何知道该在何时清理数据的
      而 String 类型就是一个很好的例子: https://kaisery.github.io/trpl-zh-cn/ch04-01-what-is-ownership.html#string-%E7%B1%BB%E5%9E%8B
      String 类型管理被分配到堆上的数据，所以能够存储在编译时未知大小的文本
    */
    let mut s = String::from("Life is ");
    s.push_str("strange.");
    println!("{s}");

    // https://kaisery.github.io/trpl-zh-cn/ch04-01-what-is-ownership.html#%E4%BD%BF%E7%94%A8%E7%A7%BB%E5%8A%A8%E7%9A%84%E5%8F%98%E9%87%8F%E4%B8%8E%E6%95%B0%E6%8D%AE%E4%BA%A4%E4%BA%92
    // 栈上的数据由于大小已知，所以拷贝非常快速，比如 let x = 1; let y = x; 这里直接进行了值的复制，复制后xy都是有效的
    // 栈数据的值拷贝由于实现了 Rust 的 copy trait，使得一个旧的变量在将其赋值给其他变量后仍然有效。
    // 因为堆上的数据大小未知，s2 需复制 s1 中指向文字内容的指针，并且 Rust 会使 s1 失效，这在 Rust 中称之为“移动”
    let s1 = String::from("hello");
    let _s2 = s1;
    // println!("{s1}"); -> value borrowed here after move

    // 完全复制，而不是“移动”
    let s1: String = String::from("hello");
    let s2: String = s1.clone();
    println!("s1: {s1}, s2: {s2}");

    // ---------------------------- 所有权与函数 -------------------------------
    println!("");
    let s = String::from("hello"); // s 进入作用域

    takes_ownership(s); // s 的值移动到函数里 ...
    // println!("outside {s}"); ... 所以 s 到这里不再有效

    // 函数返回值同样存在所有权“移动”
    let s = String::from("s");
    let s1 = takes_and_gives_back(s); // s -> a_string -> s1
    println!("s1: {s1}");

    let x = 5; // x 进入作用域

    makes_copy(x); // 因为 i32 实现了 Copy trait，
    // x 不会移动到函数里，
    println!("outside {x}"); // 所以之后仍然可以使用 x
}

fn takes_ownership(some_string: String) {
    // some_string 进入作用域
    println!("inside {some_string}");
} // 这里，some_string 移出作用域并调用 `drop` 方法。
// 占用的内存被释放

// 该函数将传入字符串并返回该值
fn takes_and_gives_back(a_string: String) -> String {
    // a_string 进入作用域

    a_string // 返回 a_string 并移出给调用的函数
}

fn makes_copy(some_integer: i32) {
    // some_integer 进入作用域
    println!("inside {some_integer}");
} // 这里，some_integer 移出作用域。没有特殊之处
