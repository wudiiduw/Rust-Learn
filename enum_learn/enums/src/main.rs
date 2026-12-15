fn main() {
    enum IpAddrKind {
        V4,
        V6,
    }

    struct IpAddr {
        _kind: IpAddrKind,
        _address: String,
    }

    // 枚举实例
    let _four: IpAddrKind = IpAddrKind::V4;
    let _six: IpAddrKind = IpAddrKind::V6;

    let _home = IpAddr {
        _kind: IpAddrKind::V4,
        _address: String::from("127.0.0.1"),
    };

    let _loopback = IpAddr {
        _kind: IpAddrKind::V6,
        _address: String::from("::1"),
    };

    /*
      enum IpAddr {
        V4(String), ---> IpAddr::V4() 是一个获取 String 参数并返回 IpAddr 类型实例的函数调用
        V6(String),
      }

      let home = IpAddr::V4(String::from("127.0.0.1"));
      let loopback = IpAddr::V6(String::from("::1"));
    */

    // 每个变体可以处理不同类型和数量的数据
    enum IpAddr_ {
        V4(u8, u8, u8, u8),
        V6(String),
    }

    let _home = IpAddr_::V4(127, 0, 0, 1);
    let _loopback = IpAddr_::V6(String::from("::1"));

    // 可以将任意类型的数据放入枚举变体中
    struct _Ipv4Addr {
        // --snip--
    }

    struct _Ipv6Addr {
        // --snip--
    }

    enum _IpAddr__ {
        V4(_Ipv4Addr),
        V6(_Ipv6Addr),
    }

    enum Message {
        _Quit,
        _Move { x: i32, y: i32 },
        Write(String),
        _ChangeColor(i32, i32, i32),
    }

    // enum 可以有方法
    impl Message {
        fn call(&self) {
            // 在这里定义方法体
        }
    }

    let m: Message = Message::Write(String::from("hello"));
    m.call();
}
