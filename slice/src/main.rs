fn main() {
    let s = String::from("Life is Strange");

    // 字符串 slice（string slice）是 String 中一部分值的引用
    let part_a = &s[0..4];
    let part_b = &s[5..7];

    println!("{part_a} {part_b}"); // Life is

    // 取开头或者末尾可以省略
    let start = &s[..4];
    let end = &s[5..];
    let all = &s[..];
    println!("{start} {end}");
    println!("{all}");

    let word = first_word(&s);
    println!("{word}");

    /*
      引用的声明周期是首次声明至最后一次使用，所以的错误是因为同时使用了这里是可变引用和不可变引用

      let mut s = String::from("hello world");

      let word = first_word(&s);
                            -- immutable borrow occurs here

      s.clear(); // 错误！
      ^^^^^^^^^ mutable borrow occurs here

      println!("the first word is: {word}");
                                    ---- immutable borrow later used here
    */

    // 字符串字面值 &str 就是 slice
    // 它是一个指向二进制程序特定位置的 slice。这也就是为什么字符串字面值是不可变的；&str 是一个不可变引用
    let _s: &str = "nioh";
}

// 返回以空格分隔的字符串的第一个单词
// fn first_word(s: &String) -> &str { 将 s: &String 改为 s: &str 使得&String 值和 &str 值都可以被传入
// 把函数参数定义为字符串 slice，而不是 String 的引用，会让我们的 API 更通用、更有用，而且不会损失任何功能
fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }

    &s[..]
}
