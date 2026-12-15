fn main() {
    let user1 = build_user(String::from("jack@123.com"), String::from("jack"));

    // 使用结构体更新语法创建实例,如果在此过程中发生“移动”，比如这里的username就发生了移动，user1就会失效
    let user2 = User {
        active: user1.active,
        username: user1.username,
        _email: String::from("another@example.com"),
        sign_in_count: user1.sign_in_count,
    };

    // user1.username 由于发生了移动，故 user1 整体都不能再使用
    // println!("{0}", user1.username); ->move occurs because `user1.username` has type `String`, which does not implement the `Copy` trait

    // 或者更简便的
    let _user2 = User {
        _email: String::from("another@example.com"),
        ..user2 // 指定剩余的值，必须放在最后
    };

    /*----------------------- 元组结构体 --------------------------
    https://kaisery.github.io/trpl-zh-cn/ch05-01-defining-structs.html#%E4%BD%BF%E7%94%A8%E5%85%83%E7%BB%84%E7%BB%93%E6%9E%84%E4%BD%93%E5%88%9B%E5%BB%BA%E4%B8%8D%E5%90%8C%E7%9A%84%E7%B1%BB%E5%9E%8B
    */
    let black = Color(0, 0, 0);
    let origin = Point(0, 0, 0);

    // 解构元组结构体时必须写明结构体的类型
    let Color(_r, _g, _b) = black;
    let Point(_x, _y, _z) = origin;

    /*----------------------- 类单元结构体 --------------------------
    https://kaisery.github.io/trpl-zh-cn/ch05-01-defining-structs.html#%E5%AE%9A%E4%B9%89%E7%B1%BB%E5%8D%95%E5%85%83%E7%BB%93%E6%9E%84%E4%BD%93
    */
    let _subject = AlwaysEqual;
}

struct User {
    active: bool,
    username: String, // 使用 String 类型而不是 &str，因为想要结构体拥有它所有的数据，只要整个结构体是有效的，其数据也是有效的
    _email: String,
    sign_in_count: u64,
}

fn build_user(email: String, username: String) -> User {
    User {
        active: true,
        username, // -> username: username,
        _email: email,
        sign_in_count: 1,
    }
}

// 元组结构体
struct Color(i32, i32, i32);
struct Point(i32, i32, i32);

// 类单元结构体
struct AlwaysEqual;

/*
接口存储引用需要用上 生命周期（lifetimes），该特性后续讨论

struct User {
    active: bool,
    username: &str,   -> expected named lifetime parameter
    email: &str,      -> expected named lifetime parameter
    sign_in_count: u64,
}
*/
