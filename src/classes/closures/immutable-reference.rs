pub fn exec() {
    // Simple Capture

    let value = 5;
    let my_closure = |x| value + x;
    assert_eq!(my_closure(5), 10);

    let value = String::from("hello");
    let my_closure = | x | { println!("{}", value); x };
    assert_eq!(my_closure("world"), "world");

    // Borrowing

    let mut _value = 5;
    let my_closure = |x| _value + x;

    // value = 10; // cannot assign to `value` because it is borrowed

    assert_eq!(my_closure(5), 10);
}
