fn main() {
    #[derive(Debug)] // 这样可以立刻看到州的名称
    enum UsState {
        _Alabama,
        Alaska,
        // --snip--
    }

    enum Coin {
        Penny,
        _Nickel,
        _Dime,
        Quarter(UsState), // 变体可以包含另一个枚举
    }

    fn value_in_cents(coin: Coin) -> u8 {
        // match 判断的值可以是任何类型的
        match coin {
            Coin::Penny => {
                println!("Lucky penny!");
                1
            } // 如果内容较多使用大括号
            Coin::_Nickel => 5,
            Coin::_Dime => 10,
            Coin::Quarter(state) => {
                println!("State quarter from {state:?}!");
                25
            }
        }
    }

    let penny = Coin::Penny;
    let cents = value_in_cents(penny);
    println!("{cents}");

    let cents = value_in_cents(Coin::Quarter(UsState::Alaska));
    println!("{cents}");

    /* 处理 Option<T> */
    fn plus_one(x: Option<i32>) -> Option<i32> {
        match x {
            None => None,
            Some(i) => Some(i + 1),
        }
    }

    let five = Some(5);
    let _six = plus_one(five);
    let _none = plus_one(None);

    /* match 必须被穷尽，分支必须覆盖了所有的可能性 */
    // fn plus_two(x: Option<i32>) -> Option<i32> {
    //     match x {
    //         Some(i) => Some(i + 2),
    //              ----> `None` not covered
    //     }
    // }

    /*  通配模式和 _ 占位符
        https://kaisery.github.io/trpl-zh-cn/ch06-02-match.html#%E9%80%9A%E9%85%8D%E6%A8%A1%E5%BC%8F%E5%92%8C-_-%E5%8D%A0%E4%BD%8D%E7%AC%A6
    */
    let dice = 7;
    match dice {
        1 => println!("one"),
        2 => println!("two"),
        other => deal_with_other(other), // 通配分支，处理其余所有模式，须放在最后
    }

    match dice {
        1 => println!("one"),
        2 => println!("two"),
        _ => (), // _ 是一个特殊的模式，可以匹配任意值而不绑定到该值,告诉 Rust 我们不会使用这个值
    }

    fn deal_with_other(other_num: i32) {
        println!("dice point is other value: {}", other_num);
    }
}
