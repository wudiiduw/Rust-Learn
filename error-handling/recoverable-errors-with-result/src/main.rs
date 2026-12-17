use std::fs::File;
use std::io::{self, ErrorKind, Read};

fn main() {
    let greeting_file_result = File::open("hello.txt");

    // 匹配不同的错误
    let _greeting_file = match greeting_file_result {
        Ok(file) => file,
        Err(error) => match error.kind() {
            ErrorKind::NotFound => match File::create("hello.txt") {
                Ok(fc) => fc,
                Err(e) => panic!("Problem creating the file: {e:?}"),
            },
            _ => {
                panic!("Problem opening the file: {error:?}");
            }
        },
    };

    // .unwrap() 处理错误会看起来更简便
    let _greeting_file = File::open("hello.txt").unwrap();

    // expect 方法也允许我们自定义 panic! 的错误信息
    let _greeting_file =
        File::open("hello.txt").expect("hello.txt should be included in this project");

    /* 传播错误 */
    // ? 运算符快捷方式
    fn _read_username_from_file() -> Result<String, io::Error> {
        let mut username_file = File::open("hello.txt")?;
        let mut username = String::new();

        // 如果 Result 的值是 Ok，表达式就返回 Ok 中的值，程序继续执行。
        // 如果值是 Err，Err 就会像使用了 return 关键字一样，作为整个函数的返回值提前返回，这样错误值就被传播给了调用者
        username_file.read_to_string(&mut username)?;
        Ok(username)
    }

    // ? 链式调用
    fn _read_username_from_file_() -> Result<String, io::Error> {
        let mut username = String::new();

        File::open("hello.txt")?.read_to_string(&mut username)?;

        Ok(username)
    }
}
