fn main() {
    let number = 3;

    /*----------------- if 语句 ----------------- */
    // if ... else
    if number < 5 {
        println!("condition was true");
    } else {
        println!("condition was false");
    }

    /* 以下代码会出错误，Rust 不会自动尝试把非布尔类型转换成布尔类型，条件必须为 bool 类型
    if 1 {
        println!("true");
    }
    */

    // if ... else if ... else
    if number % 4 == 0 {
        println!("number is divisible by 4");
    } else if number % 3 == 0 {
        println!("number is divisible by 3");
    } else if number % 2 == 0 {
        println!("number is divisible by 2");
    } else {
        println!("number is not divisible by 4, 3, or 2");
    }

    // if 是一个表达式，可以在 let 语句的右侧使用它
    let condition = true;
    let _number = if condition { 5 } else { 6 };

    // if 的各个分支可能产生的结果值都必须是相同类型
    // 以下代码报错 `if` and `else` have incompatible types
    // let number = if condition { 5 } else { "six" };

    /*----------------- 循环 ----------------- */
    // loop 无条件循环
    let mut counter = 0;

    let result = loop {
        counter += 1;

        if counter == 10 {
            // break 可以接返回值
            break counter * 2;
        }
    };

    println!("The result is {result}");

    // 循环标签（loop label）
    println!("---------------------------------------");
    let mut count = 0;
    'counting_up: loop {
        println!("count = {count}");
        let mut remaining = 10;

        loop {
            println!("remaining = {remaining}");
            if remaining == 9 {
                break;
            }
            if count == 2 {
                break 'counting_up;
            }
            remaining -= 1;
        }

        count += 1;
    }
    println!("End count = {count}");

    // while 循环
    println!("----------------------------------");
    let mut number = 3;

    while number != 0 {
        println!("{number}!");

        number -= 1;
    }
    println!("while loop is over");

    // for 循环
    let arr = [1, 2, 3, 4, 5];
    for element in arr {
        print!("{element} "); // 1 2 3 4 5 
    }
    println!("");

    for i in 1..4 {
        print!("{i} "); // 1 2 3
    }
}
