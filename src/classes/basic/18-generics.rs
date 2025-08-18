// Generic with functions

use std::{fmt::{Debug, Display}, ops::Add};

// Normal

fn first_el<T>(arr: &[T]) -> &T {
    &arr[0]
}

// Any type that implements std::cmp::PartialOrd

fn greater<T: PartialOrd>(value1: T, value2: T) -> T {
    if value1 > value2 { value1 } else { value2 }
}

// With Multiple implements

fn _show<T: Clone + Debug, U: Display + PartialOrd>(_arg: &T, _arg2: U) -> i32 {
    1
}

fn _show2(_arg1: &(impl Clone + Debug), _arg2: impl Display + PartialOrd) -> i32 {
    1
}

fn _show3<T, U>(_arg: &T, _arg2: U) -> i32
where
    T: Clone + Debug,
    U: Display + PartialOrd
{
    1
}

// It's possible return something that implements something;

fn return_cloneable() -> impl Clone {
    String::from("test")
}

fn exec_function_with_generics() {
    let ints = vec![10, 90];

    assert_eq!(first_el(&ints), &ints[0]);
    assert_eq!(greater(ints[0], ints[1]), ints[1]);

    let string = vec!["hello", "world"];

    assert_eq!(first_el(&string), &string[0]);
    assert_eq!(greater(string[0], string[1]), string[1]);


    let var = return_cloneable();
    let _ = var.clone();
}

// ===================================================================================

// With Struts

struct Point<T> {
    x: T,
    y: T,
}

// It's possible to add methods only to specific types

impl<T> Point<T>
where
    T: Add<Output = T> + Copy
{
    fn sum(&self) -> T {
        self.x + self.y
    }
}

impl Point<&str> {
    fn concat(&self) -> String {
        let mut string = String::new();

        string.push_str(self.x);
        string.push_str(self.y);

        string
    }
}

fn exec_structs_with_generics() {
    let point = Point { x: 1, y: 9 };
    assert_eq!(point.sum(), 10);
    // point.concat() does not exist!

    let point = Point { x: 1.2, y: 8.8 };
    assert_eq!(point.sum(), 10.0);
    // point.concat() does not exist!

    let point = Point { x: "hello", y: " world" };
    assert_eq!(point.concat(), String::from("hello world"));
    // point.sum() does not exist!
}

// ===================================================================================

// More than 1 Genetic - Struts
struct Pair<T: Copy, U: Copy> {
    first: T,
    second: U,
}

impl<T1: Copy, U1: Copy> Pair<T1, U1> {
    fn swap<T2: Copy, U2: Copy>(&self, other: Pair<T2, U2>) -> Pair<U2, T1> {
        Pair::<U2, T1> {
            first: other.second,
            second: self.first
        }
    }
}

fn exec_structs_with_multi_generics() {
    let pair = Pair { first: 1, second: "hello" };
    let pair_2 = Pair { first: 4.2, second: false };

    let new_pair = pair.swap(pair_2);

    assert_eq!(new_pair.first, false);
    assert_eq!(new_pair.second, 1);

}

// ===================================================================================

// Generic as value

struct Array<T, const N: usize> {
    data: [T; N]
}

impl<T: Copy, const N: usize> Array<T, N> {
    fn new(value: T) -> Self {
        Self {
            data: [value; N]
        }
    }

    fn len(&self) -> usize {
        N
    }
}

fn exec_struct_with_generic_as_value() {
    let my_array = Array::<i32, 5>::new(10);

    assert_eq!(my_array.len(), 5);
    assert_eq!(my_array.data, [10, 10, 10, 10, 10]);

}

pub fn exec() {
    exec_function_with_generics();
    exec_structs_with_generics();
    exec_structs_with_multi_generics();
    exec_struct_with_generic_as_value();
}
