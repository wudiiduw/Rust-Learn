// mod 关键字用来声明模块，而 Rust 会在与模块同名的文件中查找应放进该模块的代码。
mod front_of_house; // 声明 front_of_house 模块，告诉编译器其内容将位于 src/front_of_house.rs

pub use crate::front_of_house::hosting;

pub fn eat_at_restaurant() {
    hosting::add_to_waitlist();
}
