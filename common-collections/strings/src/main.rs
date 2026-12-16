fn main() {
    /* 字符串（String）类型由 Rust 标准库提供，而不是编入核心语言，它是一种可增长、可变、可拥有、UTF-8 编码的字符串类型 */

    /* 新建字符串 */
    // String::new()
    let mut _s = String::new();

    // to_string()
    let data = "orange";
    let _s = data.to_string();

    let _s = "apple".to_string();

    // String::from("")
    let _s = String::from("grape");

    /* 更新字符串 */
    // push_str
    let mut s = String::from("foo");
    s.push_str("bar");
    println!("{s}");

    let mut s1 = String::from("foo");
    let s2 = "bar";
    s1.push_str(s2); // 参数采用字符串 slice，不移动所有权
    println!("s2 is {s2}");

    // push 方法被定义为获取一个单独的字符作为参数，并附加到 String 中
    let mut s = String::from("Nioh");
    s.push('2');
    println!("{s}");

    /* 拼接字符串 */
    // "+"，"+"函数签名：fn add(self, s: &str) -> String
    let s1 = String::from("Hello, ");
    let s2 = String::from("world!");
    let s3 = s1 + &s2; // 注意 s1 被移动了，不能继续使用; 
    println!("{s3}");

    // 更为复杂的字符串链接，可以使用 format! 宏
    let s1 = String::from("tic");
    let s2 = String::from("tac");
    let s3 = String::from("toe");

    let s = format!("{s1}-{s2}-{s3}"); // 不会获取任何参数的所有权
    println!("{s}");

    /*
        字符串不支持索引
        原因：
            https://kaisery.github.io/trpl-zh-cn/ch08-02-strings.html#%E5%86%85%E9%83%A8%E8%A1%A8%E7%8E%B0
            https://kaisery.github.io/trpl-zh-cn/ch08-02-strings.html#%E5%AD%97%E8%8A%82%E6%A0%87%E9%87%8F%E5%80%BC%E5%92%8C%E5%AD%97%E5%BD%A2%E7%B0%87

        let s1 = String::from("hi");
        let h = s1[0];  ------> the type `str` cannot be indexed by `{integer}`
    */

    /* 遍历字符串 */
    // 操作字符串每一部分的最好的方法是: 明确表示需要字符还是字节
    // 字符
    for c in "Зд".chars() {
        println!("{c}");
    }
    println!("");

    // 字节
    for b in "Зд".bytes() {
        println!("{b}");
    }
    println!("");

    /*
        可能常用的一些方法
        详细网址：https://doc.rust-lang.org/std/string/struct.String.html
    */
    // pub const fn as_bytes(&self) -> &[u8]  返回该字符串内容的字节切片
    let s = String::from("hello");

    assert_eq!(&[104, 101, 108, 108, 111], s.as_bytes());

    // pub fn truncate（&mut self， new_len： usize） 将此字符串缩短至指定的长度
    let mut s = String::from("hello");

    s.truncate(2);

    assert_eq!("he", s);
    assert_eq!(5, s.capacity()); // 容量不受影响

    // pub fn pop(&mut self) -> Option<char>  从字符串缓冲区中移除最后一个字符并返回它
    let mut s = String::from("abč");

    assert_eq!(s.pop(), Some('č'));
    assert_eq!(s.pop(), Some('b'));
    assert_eq!(s.pop(), Some('a'));

    assert_eq!(s.pop(), None);

    // pub fn remove(&mut self, idx: usize) -> char  从该字符串中删除字节位置 idx 的字符并返回该字符串
    let mut s = String::from("abç");

    assert_eq!(s.remove(0), 'a');
    assert_eq!(s.remove(1), 'ç');
    assert_eq!(s.remove(0), 'b');

    // pub fn insert(&mut self, idx: usize, ch: char) 在字节位置 idx 的位置插入一个字符
    let mut s = String::with_capacity(3);

    s.insert(0, 'f');
    s.insert(1, 'o');
    s.insert(2, 'o');

    assert_eq!("foo", s);

    // pub fn insert_str(&mut self, idx: usize, string: &str) 在字节位置 idx 的位置插入字符串切片
    let mut s = String::from("bar");

    s.insert_str(0, "foo");

    assert_eq!("foobar", s);

    // pub fn split_off(&mut self, at: usize) -> String 在给定的字节索引处将字符串分成两部分
    let mut hello = String::from("Hello, World!");
    let world = hello.split_off(7);
    assert_eq!(hello, "Hello, ");
    assert_eq!(world, "World!");

    // pub fn clear(&mut self)  截断此字符串 ，删除所有内容
    let mut s = String::from("foo");

    s.clear();

    assert!(s.is_empty());
    assert_eq!(0, s.len());
    assert_eq!(3, s.capacity());

    // pub const fn len(&self) -> usize  返回此字符串的长度，以字节为单位，而非字符 s 或字素
    let a = String::from("foo");
    assert_eq!(a.len(), 3);

    let fancy_f = String::from("ƒoo");
    assert_eq!(fancy_f.len(), 4);
    assert_eq!(fancy_f.chars().count(), 3);

    // pub const fn is_empty(&self) -> bool 如果字符串长度为零，则返回 true，否则返回 false
    let mut v = String::new();
    assert!(v.is_empty());

    v.push('a');
    assert!(!v.is_empty());
}
