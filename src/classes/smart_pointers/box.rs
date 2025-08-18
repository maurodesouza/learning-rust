pub fn exec() {
    let mut value = Box::new(5);
    assert_eq!(*value, 5);

    *value += 10;
    assert_eq!(*value, 15);

    // ============================================================

    let mut string = String::from("hello");
    let string_box = Box::new(&mut string);

    (*string_box).push_str(" world");

    assert_eq!(*string_box, "hello world");
    assert_eq!(string, "hello world");

    // ============================================================

    let mut string = String::from("hello");
    let mut string_box = Box::new(&mut string);

    let binding =  &mut "test".to_string();

    (*string_box) = binding;

    assert_eq!(*string_box, "test");
    assert_eq!(string, "hello");
}
