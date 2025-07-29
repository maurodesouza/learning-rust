fn my_function() {
    println!("My function!")
}

fn my_function_with_params(value: u8, label: &str) {
    println!("My function with the params, value: {value}, and label: {label}");
}

fn sum(a: i32, b: i32) -> i32 {
    a + b
}

fn closure(a: i32) -> impl Fn() -> i32 {
    move ||  a * 2
}

pub fn exec() {
    my_function();
    my_function_with_params(1, "opa");

    let result = sum(1, 3);
    println!("The result of sum is {result}");

    let function = closure(7);
    let result = function();

    println!("The result of sum is {result}");
}
