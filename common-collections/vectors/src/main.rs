fn main() {
    /* vector 创建 */
    // vector 只能存储相同类型的值
    let _v: Vec<i32> = Vec::new(); // 须表明类型

    // 使用初始值创建 vector，Rust 会推断出你想存储的值的类型
    let _v = vec![1, 2, 3];

    /* 更新 vector */
    let mut v = Vec::new();

    v.push(5); // 放进去的数字都是 i32 类型，Rust 会从数据中推断出这一点，因此也不需要写 Vec<i32> 注解
    v.push(6);

    /* 读取 vector 的元素(索引、get) */
    let v = vec![1, 2, 3, 4, 5];

    let third: &i32 = &v[2];
    println!("third element is {third}");

    let third: Option<&i32> = v.get(2);
    match third {
        Some(third) => println!("third element is {third}"),
        None => println!("thereis no third element"),
    }

    /* 索引、get 两种方式的区别： */
    // let does_not_exist = &v[100];  ----->  访问不存在的索引会发生panic错误：index out of bounds: the len is 5 but the index is 100
    let does_not_exist = v.get(100); // 返回 None, 程序不会崩溃
    match does_not_exist {
        Some(does_not_exist) => println!("v.get(100) return: {does_not_exist}"),
        None => println!("v.get(100) return: None"),
    }

    /* 不能在持有不可变引用的时候改变 vector */
    let mut v = vec![1, 2, 3];
    let first = &v[0];

    // v.push(4); ----> cannot borrow `v` as mutable because it is also borrowed as immutable

    println!("first element is {first}");

    v.push(4); // 这里不可变引用不再使用，生命周期结束，故可以改变原 vector

    /* 遍历 vector 中的元素 */
    let v = vec![100, 22, 13];
    for i in &v {
        print!("{i} ");
    }

    println!("");

    let mut v = vec![100, 32, 57];
    for i in &mut v {
        *i += 50; // 在使用 += 运算符前，必须先使用解引用运算符 * 取到 i 指向的值
        print!("{i} ");
    }

    /* 配合枚举来储存多种类型 */
    enum SpreadsheetCell {
        Int(i32),
        Float(f64),
        Text(String),
    }

    let _row = vec![
        SpreadsheetCell::Int(3),
        SpreadsheetCell::Float(1.2),
        SpreadsheetCell::Text(String::from("Life is Strange")),
    ];

    println!("");
    for i in &_row {
        match i {
            SpreadsheetCell::Int(i) => println!("{i}"),
            SpreadsheetCell::Float(i) => println!("{i}"),
            SpreadsheetCell::Text(i) => println!("{i}"),
        }
    }

    /*
        其他详细内容：https://doc.rust-lang.org/std/vec/struct.Vec.html

        可能常用的方法：
    */
    // pub fn append(&mut self, other: &mut Vec<T, A>)  将other的所有元素移入self ，other变为空
    let mut vec = vec![1, 2, 3];
    let mut vec2 = vec![4, 5, 6];
    vec.append(&mut vec2);
    assert_eq!(vec, [1, 2, 3, 4, 5, 6]);
    assert_eq!(vec2, []);

    // pub const fn capacity(&self) -> usize  返回向量在不重新分配的情况下可容纳的元素总数。
    let mut vec: Vec<i32> = Vec::with_capacity(10);
    vec.push(42);
    assert!(vec.capacity() >= 10);

    // pub fn clear(&mut self)  清除向量，移除所有值
    let mut v = vec![1, 2, 3];

    v.clear();

    assert!(v.is_empty());

    // pub fn dedup(&mut self)  如果向量已排序，则移除所有重复
    let mut vec = vec![1, 2, 2, 3, 2];

    vec.dedup();

    assert_eq!(vec, [1, 2, 3, 2]);

    // pub fn extend_from_slice(&mut self, other: &[T]) 克隆并将切片中的所有元素附加到 Vec
    let mut vec = vec![1];
    vec.extend_from_slice(&[2, 3, 4]);
    assert_eq!(vec, [1, 2, 3, 4]);

    // pub fn insert(&mut self, index: usize, element: T) 在向量中的位置索引处插入一个元素，并将之后的所有元素向右移动
    let mut vec = vec!['a', 'b', 'c'];
    vec.insert(1, 'd');
    assert_eq!(vec, ['a', 'd', 'b', 'c']);
    vec.insert(4, 'e');
    assert_eq!(vec, ['a', 'd', 'b', 'c', 'e']);

    // pub const fn is_empty(&self) -> bool  如果向量不包含任何元素，则返回 true
    let mut v = Vec::new();
    assert!(v.is_empty());

    v.push(1);
    assert!(!v.is_empty());

    // pub const fn len(&self) -> usize 返回向量中的元素数量，也称为其“长度”
    let a = vec![1, 2, 3];
    assert_eq!(a.len(), 3);

    // pub fn pop(&mut self) -> Option<T> 从向量中移除最后一个元素并返回它，如果为空则返回 None
    let mut vec = vec![1, 2, 3];
    assert_eq!(vec.pop(), Some(3));
    assert_eq!(vec, [1, 2]);

    // pub fn remove(&mut self, index: usize) -> T  移除并返回向量中位置索引的元素，将之后的所有元素向左移动
    let mut v = vec!['a', 'b', 'c'];
    assert_eq!(v.remove(1), 'b');
    assert_eq!(v, ['a', 'c']);

    // pub fn resize(&mut self, new_len: usize, value: T) 在原地调整 Vec 大小，使 len 等于 new_len
    let mut vec = vec!["hello"];
    vec.resize(3, "world");
    assert_eq!(vec, ["hello", "world", "world"]);

    let mut vec = vec!['a', 'b', 'c', 'd'];
    vec.resize(2, '_');
    assert_eq!(vec, ['a', 'b']);

    // pub fn extend_from_slice(&mut self, other: &[T]) 克隆并将切片中的所有元素附加到 Vec
    let mut vec = vec![1];
    vec.extend_from_slice(&[2, 3, 4]);
    assert_eq!(vec, [1, 2, 3, 4]);

    // pub fn split_off(&mut self, at: usize) -> Vec<T, A>  在给定索引下将集合拆分为两个
    let mut vec = vec!['a', 'b', 'c'];
    let vec2 = vec.split_off(1);
    assert_eq!(vec, ['a']);
    assert_eq!(vec2, ['b', 'c']);

    // pub fn truncate(&mut self, len: usize) 缩短向量， 保留前端元素，省略其余部分\
    let mut vec = vec![1, 2, 3, 4, 5];
    vec.truncate(2);
    assert_eq!(vec, [1, 2]);
}
