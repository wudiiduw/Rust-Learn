use crate::garden::vegetables::Asparagus;

pub mod garden; // 告诉编译器将 src/garden.rs 中发现的代码包含进来
fn main() {
    // //通过 use crate::garden::vegetables::Asparagus; 创建一个快捷方式，然后你就可以在作用域中只写 Asparagus 来使用该类型。
    let plant = Asparagus {};
    println!("I'm growing {plant:?}");
}
