use std::rc::Rc;

pub fn exec() {
    let string = String::from("hello");
    let var1 = Rc::new(string);

    let var2 = Rc::clone(&var1);
    let var3 = Rc::clone(&var1);
    let var4 = Rc::clone(&var1);

    assert_eq!(4, Rc::strong_count(&var3)); // It doesn't matter which rc to call, it's all the same!

    drop(var2);
    drop(var4);

    assert_eq!(2, Rc::strong_count(&var1));

    let var2: Rc<String>;

    {
        let string = String::from("here");
        let var1 = Rc::new(string);
        var2 = Rc::clone(&var1);
    }

    assert_eq!(*var2, String::from("here"));
}
