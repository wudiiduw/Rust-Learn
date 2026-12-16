use std::collections::HashMap;

fn main() {
    /* 新建一个哈希 map */
    let mut scores = HashMap::new();

    /* 插入元素 */
    // 类似于 vector，哈希 map 是同质的：所有的键必须是相同类型，值也必须都是相同类型
    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 20);

    /* get 方法访问哈希 map 中的值 */
    let name = String::from("Blue");

    // copid() 获取一个 Option<i32> 而不是 Option<&i32>; unwrap_or 在 scores 中没有该键所对应的项时将其设置为零
    let score = scores.get(&name).copied().unwrap_or(0);
    assert_eq!(10, score);

    // 以任意顺序打印出每一个键值对
    for (key, value) in &scores {
        println!("{key}: {value}");
    }

    /* 在哈希 map 中管理所有权 */
    // 对于像 String 这样拥有所有权的值，其值将被移动而哈希 map 会成为这些值的所有者
    let field_name = String::from("Favorite color");
    let field_value = String::from("Blue");

    let mut map = HashMap::new();
    map.insert(field_name, field_value);
    // 这里 field_name 和 field_value 不再有效;
    // 若想继续使用插入值，可以选择传入引用 map.insert(&field_name, &field_value);
    // 引用所指向的值必须至少在哈希 map 有效的那段时间里一直有效

    /* 更新哈希 map */
    // 覆盖
    let mut scores = HashMap::new();

    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Blue"), 25); // 覆盖

    println!("{scores:?}");

    // 只在键尚不存在时插入键值对
    // https://kaisery.github.io/trpl-zh-cn/ch08-03-hash-maps.html#%E5%8F%AA%E5%9C%A8%E9%94%AE%E5%B0%9A%E4%B8%8D%E5%AD%98%E5%9C%A8%E6%97%B6%E6%8F%92%E5%85%A5%E9%94%AE%E5%80%BC%E5%AF%B9
    let mut scores = HashMap::new();
    scores.insert(String::from("Blue"), 10);

    // Entry 上的 or_insert 方法被定义为：
    // 如果对应 Entry 的键已经存在，就返回该值的可变引用；
    // 如果不存在，就把参数作为这个键的新值插入，并返回这个新值的可变引用
    scores.entry(String::from("Yellow")).or_insert(50);
    scores.entry(String::from("Blue")).or_insert(50);

    println!("{scores:?}");

    // 根据旧值更新一个值
    let text = "hello world wonderful world";

    let mut map = HashMap::new();

    for word in text.split_whitespace() {
        let count = map.entry(word).or_insert(0);
        *count += 1;
    }

    println!("{map:?}"); // {"wonderful": 1, "hello": 1, "world": 2}
}
