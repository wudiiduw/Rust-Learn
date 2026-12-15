fn main() {
    // ---------------------------- 引用与借用 -------------------------------
    let s1 = String::from("hello");

    // 引用并不拥有该值，所以当引用停止使用时，它所指向的值也不会被丢弃
    let len = calculate_length(&s1);

    println!("The length of '{s1}' is {len}."); // 这里 s1 依然有效

    // 引用默认同样是不可变的
    let _reference: &String = &s1;
    // _reference.push_str(", world"); -> `_reference` is a `&` reference, so it cannot be borrowed as mutable

    // 可变引用
    let mut mut_string = String::from("mut string");
    let ref_mut_string: &mut String = &mut mut_string;
    ref_mut_string.push_str(" now be cited");

    println!("{ref_mut_string}");

    /*
      可变引用的限制：有效可变引用只能有一个

      let mut s = String::from("hello");
      let r1 = &mut s;
      let r2 = &mut s;  --> cannot borrow `s` as mutable more than once at a time

      println!("{r1}, {r2}");
    */

    /*
      不能在拥有不可变引用的同时拥有可变引用。
      let mut s = String::from("hello");
      let r1 = &s; // 没问题
      let r2 = &s; // 没问题
      let r3 = &mut s; // 大问题

      println!("{r1}, {r2}, and {r3}");
    */

    // 一个引用的作用域从声明的地方开始一直持续到最后一次使用为止
    let mut s = String::from("hello");
    let r1 = &s; // 没问题
    let r2 = &s; // 没问题

    println!("{r1} and {r2}");
    // 此位置之后 r1 和 r2 不再使用

    let r3 = &mut s; // 没问题
    println!("{r3}");
}

fn calculate_length(s: &String) -> usize {
    s.len()
}
