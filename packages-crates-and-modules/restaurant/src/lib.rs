/*
    模块树结构:
        crate
        └── front_of_house
            ├── hosting
            │   ├── add_to_waitlist
            │   └── seat_at_table
            └── serving
                ├── take_order
                ├── serve_order
                └── take_payment

    可以从文件目录结构的角度理解模块，可能更容易
*/

// 父模块
mod front_of_house {
    // 子模块，在 Rust 中，所有项（函数、方法、结构体、枚举、模块和常量）默认对父模块都是私有的
    pub mod hosting {
        pub fn add_to_waitlist() {} // 模块公有并不使其内容也是公有的

        fn _seat_at_table() {}
    }

    mod serving {
        fn _take_order() {}

        fn _serve_order() {}

        fn _take_payment() {}
    }
}

/*
    为了向 Rust 指示在模块树中从何处查找某个项，我们使用路径，就像在文件系统中使用路径一样；
    路径标识符以双冒号（::）分割

    绝对路径（absolute path）是以 crate 根（root）开头的完整路径；
        对于外部 crate 的代码，是以 crate 名开头的绝对路径，
        对于当前 crate 的代码，则以字面值 crate 开头。
    相对路径（relative path）从当前模块开始，以 self、super 或当前模块中的某个标识符开头。
*/
pub fn eat_at_restaurant() {
    // 这里因为 front_of_house 和 eat_at_restaurant 是“兄弟”，处于同一级，所以可以从 eat_at_restaurant 中引用 front_of_house
    // 绝对路径
    crate::front_of_house::hosting::add_to_waitlist();

    // 相对路径
    front_of_house::hosting::add_to_waitlist();
}

/*  super 从父模块开始构建相对路径，而不是从当前模块或者 crate 根开始
    https://kaisery.github.io/trpl-zh-cn/ch07-03-paths-for-referring-to-an-item-in-the-module-tree.html#super-%E5%BC%80%E5%A7%8B%E7%9A%84%E7%9B%B8%E5%AF%B9%E8%B7%AF%E5%BE%84
*/
fn _deliver_order() {}

mod back_of_house {
    fn _fix_incorrect_order() {
        _cook_order();
        super::_deliver_order(); // _deliver_order 的根是 back_of_house，父根则是 crate 
    }

    fn _cook_order() {}

    pub struct Breakfast {
        pub toast: String,
        _seasonal_fruit: String, // pub 结构体的字段不会自动变 pub
    }

    impl Breakfast {
        // 这里需要提供一个关联函数构造 Breakfast 因为外部没办法访问 _seasonal_fruit
        pub fn summer(toast: &str) -> Breakfast {
            Breakfast {
                toast: String::from(toast),
                _seasonal_fruit: String::from("peaches"),
            }
        }
    }

    // pub enum 的变体都是 pub，枚举变体默认就是公有的
    pub enum Appetizer {
        Soup,
        Salad,
    }
}

pub fn eat_at_restaurant_1() {
    // 在夏天订购一个黑麦土司作为早餐
    let mut meal = back_of_house::Breakfast::summer("Rye");
    // 改变主意更换想要面包的类型
    meal.toast = String::from("Wheat");
    println!("I'd like {} toast please", meal.toast);

    // 如果取消下一行的注释代码不能编译；
    // 不允许查看或修改早餐附带的季节水果
    // meal.seasonal_fruit = String::from("blueberries");
}

pub fn eat_at_restaurant_2() {
    let _order1 = back_of_house::Appetizer::Soup;
    let _order2 = back_of_house::Appetizer::Salad;
}

/*  使用 use 关键字将路径引入作用域
  https://kaisery.github.io/trpl-zh-cn/ch07-04-bringing-paths-into-scope-with-the-use-keyword.html
*/
use crate::front_of_house::hosting; // 使用 use 关键字创建一个捷径，然后就可以在该作用域中的任何地方使用这个更短的名字

pub fn eat_at_restaurant_3() {
    hosting::add_to_waitlist();

    // crate::front_of_house::hosting::add_to_waitlist();
}

// use 只能创建 use 所在的特定作用域内的捷径
mod customer {
    pub fn _eat_at_restaurant() {
        // hosting::add_to_waitlist(); ---> cannot find module or crate `hosting` in this scope

        use super::front_of_house::hosting;
        hosting::add_to_waitlist();
    }
}

/*  使用 use 的一些惯例
    https://kaisery.github.io/trpl-zh-cn/ch07-04-bringing-paths-into-scope-with-the-use-keyword.html#%E5%88%9B%E5%BB%BA%E6%83%AF%E7%94%A8%E7%9A%84-use-%E8%B7%AF%E5%BE%84

    引入函数时，use 将函数的父模块引入作用域，我们必须在调用函数时指定父模块，这样可以清晰地表明函数不是在本地定义的，同时使完整路径的重复度最小化

        惯  例: use crate::front_of_house::hosting;
                hosting::add_to_waitlist();

        而不是: use crate::front_of_house::hosting::add_to_waitlist;
                add_to_waitlist();  --> 不知道是本地实现还是外部引入


    使用 use 引入结构体、枚举和其他项时，习惯是指定它们的完整路径;

        use std::collections::HashMap;
        let mut map = HashMap::new();

        若引入类型同名，则写到父模块即止 -
        use std::fmt;
        use std::io;

        fn function1() -> fmt::Result {
            // --snip--
        }

        fn function2() -> io::Result<()> {
            // --snip--
        }

        或者可以起别名
        use std::io::Result as IoResult;
        fn function2() -> IoResult<()> {
            // --snip--
        }
*/

/*
    使用嵌套路径来清理大量的 use 列表
    use std::cmp::Ordering;
    use std::io;
    use std::{cmp::Ordering, io};  上面两个use可以使用嵌套路径合为一个use


    使用 self 在嵌套路径引入模块自己
    use std::io;
    use std::io::Write;
    use std::io::{self, Write};

    通过 glob 运算符导入项,
    如果希望将一个路径下所有公有项引入作用域，可以指定路径后跟 * glob 运算符
    use std::collections::*;
*/
