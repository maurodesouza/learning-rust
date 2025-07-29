fn multiply_by_five(value: u8) -> Option<u8> {
    Some(value * 5)
}

fn divide_by_two(value: u8) -> Option<u8> {
    Some(value / 2)
}

fn subtract_four(value: u8) -> Option<u8> {
    Some(value - 4)
}

fn is_bigger_than_forty(value: u8) -> Option<u8> {
    if value > 40 { Some(value) } else { None }
}

fn get_default_value() -> Option<u8> {
    Some(41)
}


pub fn exec() {
    let option: Option<u8> = Some(33);
    let option2: Option<u8> = Some(22);
    let option3: Option<u8> = Some(11);

    let empty_option: Option<u8> = None;
    let empty_option2: Option<u8> = None;

    match option {
        None => println!("[STATEMENT 1]"),
        Some(0..=10) => println!("[STATEMENT 2]"),
        Some(11 | 12 | 20) =>  println!("[STATEMENT 3]"),
        Some(x @ 13..20) => println!("[STATEMENT 4] - Var: {}", x),
        Some(x) =>  println!("[STATEMENT 5] - Var: {}", x),
    }

    assert_eq!(option.is_some(), true);
    assert_eq!(option.is_none(), false);

    assert_eq!(option.is_some_and(|value| value == 33), true);
    assert_eq!(option.is_some_and(|value| value > 40), false);
    assert_eq!(option.is_none_or(|value| value < 40), true);

    assert_eq!(empty_option.is_some(), false);
    assert_eq!(empty_option.is_none(), true);

    // Unwrap

    assert_eq!(option.unwrap(), 33);
    assert_eq!(empty_option.unwrap_or(5), 5);
    assert_eq!(empty_option.unwrap_or_default(), 0);
    assert_eq!(empty_option.unwrap_or_else(|| 8 + 2), 10);

    assert_eq!(option.expect("Throw and error if value is None"), 33);

    // Map

    assert_eq!(option.map(|x| format!("Hello {}", x)), Some(String::from("Hello 33")));
    assert_eq!(empty_option.map(|x| format!("Hello {}", x)), None);

    let default_value = "Hello 10".to_string();

    assert_eq!(option.map_or(default_value.clone(), |x| format!("Hello {}", x)), String::from("Hello 33"));
    assert_eq!(empty_option.map_or(default_value.clone(), |x| format!("Hello {}", x)), default_value.clone());

    assert_eq!(option.map_or_else(|| default_value.clone(), |x| format!("Hello {}", x)), String::from("Hello 33"));
    assert_eq!(empty_option.map_or_else(|| default_value.clone(), |x| format!("Hello {}", x)), default_value.clone());


    // Filter

    assert_eq!(option.filter(|x| *x < 5), None);
    assert_eq!(option.filter(|x| *x > 5), Some(33));

    // OR, AND, XOR

    assert_eq!(option.and(empty_option), None);
    assert_eq!(empty_option.and(option), None);

    assert_eq!(option.and(option2).and(option3), Some(11));
    assert_eq!(option3.and(option).and(option2), Some(22));

    assert_eq!(option.or(empty_option), Some(33));
    assert_eq!(empty_option.or(option), Some(33));

    assert_eq!(empty_option.or(empty_option2), None);
    assert_eq!(empty_option.or(empty_option2).or(option3), Some(11));

    assert_eq!(empty_option.xor(empty_option2).xor(option), Some(33));
    assert_eq!(empty_option.xor(option).xor(option2), None);
    assert_eq!(option.xor(empty_option).xor(option2), None);

    // OR/AND Then (pipeline)

    assert_eq!(
        option
            .inspect(|v| println!("[INITIAL]: {}", v))
            .and_then(divide_by_two)
            .inspect(|v| println!("[Step 1]: {}", v))
            .and_then(multiply_by_five)
            .inspect(|v| println!("[Step 2]: {}", v))
            .and_then(subtract_four)
            .inspect(|v| println!("[Step 3]: {}", v))
            .and_then(is_bigger_than_forty)
            .inspect(|v| println!("[Step 4]: {}", v))
            .or_else(get_default_value)
            .inspect(|v| println!("[FINAL]: {}", v))
            .unwrap(),
        76
    );

    assert_eq!(
        empty_option
            .and_then(divide_by_two)
            .and_then(multiply_by_five)
            .and_then(subtract_four)
            .and_then(is_bigger_than_forty)
            .or_else(get_default_value)
            .unwrap(),
        41
    );

    // Replace

    let mut my_option = Some(1);

    assert_eq!(my_option.replace(5), Some(1));
    assert_eq!(my_option, Some(5));

    // Take

    assert_eq!(my_option.take(), Some(5));
    assert_eq!(my_option, None);

    my_option.replace(5);

    // Take IF

    assert_eq!(my_option.take_if(|x|  if (0..=5).contains(x) { *x += 5; true } else { false } ), Some(10));
    assert_eq!(my_option, None);

    my_option.replace(5);

    // As

    let my_option = Some(String::from("John Joe"));
    
    if let Some(v) = my_option.as_ref() {
        println!("{}", v);
    }

    let mut my_option = Some(String::from("John Joe"));
    
    if let Some(v) = my_option.as_mut() {
        v.clear(); 
    }

    assert_eq!(my_option, Some("".to_string()));

    my_option.replace("opa".to_string());

    assert_eq!(my_option.as_slice(), &["opa"]);
    assert_eq!(my_option.as_mut_slice(), &["opa"]);
}




