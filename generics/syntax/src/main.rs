fn main() {
    /* 在函数定义中使用泛型 */
    // fn largest<T>(list: &[T]) -> &T {  ---> binary operation `>` cannot be applied to type `&T` 不是所有类型都可以比较
    fn largest<T: std::cmp::PartialOrd>(list: &[T]) -> &T {
        let mut largest = &list[0];

        for item in list {
            if item > largest {
                largest = item;
            }
        }

        largest
    }

    let v = vec![11, 22, 13];
    assert_eq!(22, *largest(&v));

    let v = vec!['a', 'b', 'c'];
    assert_eq!('c', *largest(&v));

    /* 结构体定义中的泛型 */
    struct Point<T> {
        _x: T,
        _y: T,
    }
    let _integer = Point { _x: 5, _y: 10 };
    let _float = Point { _x: 1.0, _y: 4.0 };
    // let wont_work = Point { x: 5, y: 4.0 }; --->  no such field

    struct Point_<T, U> {
        _x: T,
        _y: U,
    }

    let _both_integer = Point_ { _x: 5, _y: 10 };
    let _both_float = Point_ { _x: 1.0, _y: 4.0 };
    let _integer_and_float = Point_ { _x: 5, _y: 4.0 };

    /* 枚举定义中的泛型 */
    enum _Option<T> {
        Some(T),
        None,
    }

    enum _Result<T, E> {
        Ok(T),
        Err(E),
    }

    /* 方法定义中的泛型 */
    struct Point__<T> {
        x: T,
        _y: T,
    }

    impl<T> Point__<T> {
        fn x(&self) -> &T {
            &self.x
        }
    }

    let p = Point__ { x: 5, _y: 10 };

    println!("p.x = {}", p.x());

    // 定义方法时也可以为泛型指定限制
    impl Point__<f32> {
        fn _distance_from_origin(&self) -> f32 {
            (self.x.powi(2) + self._y.powi(2)).sqrt()
        }
    }

    // 方法使用与结构体定义中不同类型的泛型
    struct PointMix<X1, Y1> {
        x: X1,
        y: Y1,
    }

    impl<X1, Y1> PointMix<X1, Y1> {
        fn mixup<X2, Y2>(self, other: PointMix<X2, Y2>) -> PointMix<X1, Y2> {
            PointMix {
                x: self.x,
                y: other.y,
            }
        }
    }

    let p1 = PointMix { x: 5, y: 10.4 };
    let p2 = PointMix { x: "Hello", y: 'c' };

    let p3 = p1.mixup(p2);

    println!("p3.x = {}, p3.y = {}", p3.x, p3.y);
}
