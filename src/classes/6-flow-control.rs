pub fn exec() {
    // IF and ELSE

    println!("IF and ELSE\n");

    let number = 21;

    if number < 10 { println!("Number is less than 10") }
    else { println!("Number isn't less than 10") }

    if number > 6 && number < 10 { println!("Number is between 6 and 10") }
    else { println!("Number is out of range") }

    if number < 3 || number == 21 {
        println!("Number less than 3 or is equal to 21")
    }

    let text = if number % 3 == 0 { "divisible by 3" } else { "No divisible by 3" };
    println!("The value of text is: {text}");

    // FOR and WHILE

    println!("\nFOR and WHILE\n");

    let mut value = 5;

    while value != 0 {
        println!("The value is: {}", value);

        value -= 1
    }

    let mut old_vec = vec![1, 2, 3, 4, 5];
    let mut new_vec = Vec::new();

    for _ in 0..old_vec.len() {
        let value = old_vec.remove(0);

        new_vec.insert(0, value);
    }

    println!("The value of old_vec is: {:?}", old_vec);
    println!("The value of new_vec is: {:?}", new_vec);

    let mut old_vec = vec![1, 2, 3, 4, 5];
    let new_vec: Vec<i32> = old_vec.clone().into_iter().rev().collect();

    old_vec.clear();

    println!("The value of old_vec is: {:?}", old_vec);
    println!("The value of new_vec is: {:?}", new_vec);

    let mut old_vec = vec![1, 2, 3, 4, 5];
    let mut new_vec = Vec::new();

   while !old_vec.is_empty() {
        let value = old_vec.remove(0);
        new_vec.insert(0, value);
    }

    println!("The value of old_vec is: {:?}", old_vec);
    println!("The value of new_vec is: {:?}", new_vec);

    let mut old_vec = vec![1, 2, 3, 4, 5];
    let mut new_vec = Vec::new();

    while let Some(value) = old_vec.pop() {
        new_vec.push(value);
    }

    println!("The value of old_vec is: {:?}", old_vec);
    println!("The value of new_vec is: {:?}", new_vec);

    // LOOPs

    println!("\nLOOPs\n");

    let mut number = 0;

    loop {
        if number >= 20 { break }

        number += 1;

        println!("{number}");
    }

    println!("\n");

    let mut number = 1;
    let mut amount = 0;
    
    let result = 'loop_label: loop {
        let mut multiplier = 1;

        loop {
            if multiplier > 10 {
                println!("\n");

                break;
            }

            if number > 10 {
                break 'loop_label amount
            }

            let result = number * multiplier;
            println!("{number} x {multiplier} = {result}");

            multiplier += 1;
            amount += result
        }

        number += 1;
    };

    println!("The result is: {result}");
}