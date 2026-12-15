use std::cmp::Ordering;
use std::io; // "::" 表示关联函数

use rand::prelude::*;

fn main() {
    println!("---------------------------");
    println!("Guess the number!");

    let secret_number = rand::rng().random_range(1..=100);

    loop {
        println!("Please input your guess");

        // mut 代表这是一个可变变量，rust变量默认不可变
        let mut guess = String::new();

        // stdin 函数返回一个 std::io::Stdin 的实例，这是一种代表终端标准输入句柄的类型
        io::stdin()
            .read_line(&mut guess) // & 表示这个参数是一个引用，像变量一样，默认是不可变的。因此，需要写成 &mut guess 来使其可变
            .expect("Failed to read line"); // 错误处理，read_line()函数返回一个枚举 Result<OK, Err>, expect()处理返回 Err的情况

        /*
          这里的u32变量和上面string同名，这是利用遮蔽（shadowing）特性，可复用变量名，该特性经常被用来把一个值从一种类型转换为另一种类型
          调用 parse() 转变类型，目标类型通过 ": U32" 指定
          match 分支匹配，类似于switch case
        */
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("You guessed: {guess}"); // {} 这对大括号是一个占位符

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}
