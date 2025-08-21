pub fn exec() {
    // Simple Capture

    let mut value = 5;
    let mut my_closure = |x| { value += x; value };
    assert_eq!(my_closure(5), 10);

    let mut value = String::from("hello");
    let mut my_closure = | x | { value = String::from("here"); x };
    assert_eq!(my_closure("world"), "world");

    // Borrowing

    let mut value = 5;
    let mut my_closure = |x| { value += x; value };

    // value = 10; // cannot assign to `value` because it is borrowed

    assert_eq!(my_closure(5), 10);
}
