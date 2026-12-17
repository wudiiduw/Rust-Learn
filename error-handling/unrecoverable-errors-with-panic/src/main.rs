fn main() {
    // 显式调用 panic!
    // panic!("crash and burn");

    // 使用 RUST_BACKTRACE=1 cargo run 运行以下代码
    let v = vec![1, 2, 3];

    v[99];
    /*
        如果你不希望程序 panic，就应当从第一个提到我们自己编写的文件的那一行开始调查。
        thread 'main' (6736) panicked at src\main.rs:8:6:
        index out of bounds: the len is 3 but the index is 99
        stack backtrace:
          0: std::panicking::panic_handler
                    at /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/std\src\panicking.rs:676
          1: core::panicking::panic_fmt
                    at /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core\src\panicking.rs:80
          2: core::panicking::panic_bounds_check
                    at /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core\src\panicking.rs:271
          3: core::slice::index::impl$2::index<i32>
                    at D:\Rust\.rustup\toolchains\stable-x86_64-pc-windows-msvc\lib\rustlib\src\rust\library\core\src\slice\index.rs:238
          4: alloc::vec::impl$15::index<i32,usize,alloc::alloc::Global>
                    at D:\Rust\.rustup\toolchains\stable-x86_64-pc-windows-msvc\lib\rustlib\src\rust\library\alloc\src\vec\mod.rs:3896
          5: unrecoverable_errors_with_panic::main
                    at .\src\main.rs:8  --------------> 问题所在行
          6: core::ops::function::FnOnce::call_once<void (*)(),tuple$<> >
                    at D:\Rust\.rustup\toolchains\stable-x86_64-pc-windows-msvc\lib\rustlib\src\rust\library\core\src\ops\function.rs:250
        note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        error: process didn't exit successfully: `target\debug\unrecoverable-errors-with-panic.exe` (exit code: 101)
    */
}
