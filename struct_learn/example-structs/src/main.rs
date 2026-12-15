#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}
// 结构体的方法
// https://kaisery.github.io/trpl-zh-cn/ch05-03-method-syntax.html#%E6%96%B9%E6%B3%95%E8%AF%AD%E6%B3%95
impl Rectangle {
    // 方法第一个参数总是 self
    // &self 实际上是 self: &Self 的缩写。
    fn area(&self) -> u32 {
        self.width * self.height
    }
    // 方法可以与结构体中的某个字段同名，常用来返回结构体的某个字段值，即 getters
    fn width(&self) -> u32 {
        self.width
    }
    fn can_hold(&self, another: &Rectangle) -> bool {
        self.width > another.width && self.height > another.height
    }

    // 关联函数
    // https://kaisery.github.io/trpl-zh-cn/ch05-03-method-syntax.html#%E5%85%B3%E8%81%94%E5%87%BD%E6%95%B0
    // 不以 self 为第一参数的关联函数（因此不是方法）,经常被用作返回一个结构体新实例的构造函数
    // 返回类型 Self 是对 impl 关键字后所示类型的别名，这里是 Rectangle。
    fn square(size: u32) -> Self {
        Self {
            width: size,
            height: size,
        }
    }
}

fn main() {
    let rect1 = Rectangle {
        width: 60,
        height: 80,
    };

    println!("{}", rect1.area());
    /*
      println!("{rectangle}");  ---> `Rectangle` doesn't implement `std::fmt::Display` 结构体实例无法直接打印
      println!("{rectangle:?}"); ---> `Rectangle` cannot be formatted using `{:?}` because it doesn't implement `Debug`

      help: consider annotating `Rectangle` with `#[derive(Debug)]`
        |
      1 + #[derive(Debug)]
      2 | struct Rectangle {
        |
    */
    // 添加了 #[derive(Debug)] 注解就可以打印结构体了
    println!("{rect1:?}");
    println!("{rect1:#?}");

    // dbg! 宏接收一个表达式的所有权,打印到标准错误控制台流,
    // 打印出代码中调用 dbg! 宏时所在的文件和行号，以及该表达式的结果值，并返回该值的所有权
    dbg!(&rect1);

    println!("{}", rect1.width());

    let rect2 = Rectangle {
        width: 20,
        height: 40,
    };
    let rect3 = Rectangle {
        width: 60,
        height: 45,
    };

    println!("Can rect1 hold rect2? {}", rect1.can_hold(&rect2));
    println!("Can rect1 hold rect3? {}", rect1.can_hold(&rect3));

    // 关联函数
    let square = Rectangle::square(50);
    println!("{square:?}");
}

// 每个结构体都允许拥有多个 impl 块
impl Rectangle {}
