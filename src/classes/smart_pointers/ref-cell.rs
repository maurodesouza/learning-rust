use std::{cell::RefCell, rc::Rc};

fn increase_five(value: Rc<RefCell<i32>>) {
    *value.borrow_mut() += 5
}

fn multiply_by_six(value: Rc<RefCell<i32>>) {
    *value.borrow_mut() *= 6
}

pub fn exec() {
    let value = RefCell::new(5);

    *value.borrow_mut() *= 2;

    assert_eq!(*value.borrow(), 10);

    // =======================================================================

    let value = Rc::new(RefCell::new(10));

    increase_five(Rc::clone(&value));
    multiply_by_six(Rc::clone(&value));

    assert_eq!(*value.borrow(), 90);
}
