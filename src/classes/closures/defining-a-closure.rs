pub fn exec() {
    // Simple definition
    let my_closure = || { 10 };
    assert_eq!(my_closure(), 10);

    // With arguments
    let my_closure = |x, y| { x + y };
    assert_eq!(my_closure(5, 5), 10);

    // Without brackets (Like JS () => )
    let my_closure = |x, y| x + y;
    assert_eq!(my_closure(5, 5), 10);
}
