pub fn exec() {
    // Simple Capture

    let value = String::from("hello");
    let my_closure = | x | { let y = value; y + x};

    assert_eq!(my_closure(" world"), "hello world");

    // my_closure("world"); // FnOnce can be called just once
    // println!("{:?}", value); // throw an error: borrow of moved value: `value`

    // Forcing capture with "move"
    // With semantic "COPY"

    let mut value = 5;
    let mut my_closure = move |x| { value += x; value };

    my_closure(5);
    my_closure(5);
    my_closure(5);

    assert_eq!(value, 5);
    assert_eq!(my_closure(5), 25);

    // With semantic "Move"

    let arr = vec![1, 2, 3];
    let my_closure = move |x: usize| { arr[x] };

    assert_eq!(my_closure(0), 1);
    assert_eq!(my_closure(1), 2);
    assert_eq!(my_closure(2), 3);

    // println!("{:?}", arr); // throw an error: borrow of moved value: `arr`
}
