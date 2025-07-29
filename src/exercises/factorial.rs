const FACTORIAL: i32 = 5;

fn factorial_recursive(n: i32) -> i32 {
    if n == 0 { 1 } else { n * factorial_recursive(n - 1) }
}

fn factorial_with_match(n: i32) -> i32 {
    match n {
        0 => 1,
        _ => n * factorial_with_match(n - 1)
    }
}

pub fn exec() {
    let mut factorial = FACTORIAL;
    let mut amount = 1;

    while factorial > 1 {
        amount *= factorial;
        factorial -= 1
    };

    println!("Result is: {amount}");

    let mut amount = 1;

    for number in 1..=FACTORIAL {
        amount *= number;
    }

    println!("Result is: {amount}");

    let result: i32 = (1..=FACTORIAL).product();
    println!("Result is: {result}");

    let result: i32 = (1..=FACTORIAL).fold(1, |acc, x | acc * x);
    println!("Result is: {result}");

    let result = factorial_recursive(FACTORIAL);
    println!("Result is: {result}");

    let result = factorial_with_match(FACTORIAL);
    println!("Result is: {result}");
}
