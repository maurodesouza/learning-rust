enum Shapes {
    Rectangle{ x: u8, y: u8 }
}

pub fn exec() {
    let rectangle = Shapes::Rectangle { x: 1, y: 2 };

    match rectangle {
        Shapes::Rectangle { x  , y: ..=10 } => {
            println!("[STATEMENT 1] - Vars: {}", x); // y doesn't exist here
        }

        Shapes::Rectangle { x: x_value @ 11.., y } => {
            println!("[STATEMENT 2] - Vars: {} {}", x_value, y);
        }

        Shapes::Rectangle { x: 3..=10, y: eae } => {
            println!("[STATEMENT 3] - Vars: {}", eae); // x doesn't exist here
        }

        Shapes::Rectangle { x: opa, y: eae } => {
            println!("[STATEMENT 4] - renamed vars: {} {}", opa, eae);
        }
    }

    let number: u8 = 2;

    match number {
        7 | 8 | 11 => {
            println!("[STATEMENT 1]");
        }

        9..11 => {
            println!("[STATEMENT 2]");
        }

        ..7 => {
            println!("[STATEMENT 3]");
        }

        12.. => {
            println!("[STATEMENT 4]");
        }
    }

    let tuple: (u8, u8) = (0, 20);

    match tuple {
        (0, 20..=30) => {
            println!("[STATEMENT 1]")
        }

        (30.., y) => {
            println!("[STATEMENT 2] - Vars: {}", y)
        }

        (x@ 11..30, y) => {
            println!("[STATEMENT 3] - Vars: {} {}", x, y)
        }

        (x, 1 | 2 | 3) => {
            println!("[STATEMENT 4] - Vars: {}", x)
        }

        (x, y @ (4 | 5 | 8 | 9)) => {
            println!("[STATEMENT 5] - Vars: {} {}", x, y)
        }

        (x, y) => {
            println!("[STATEMENT 6] - Vars: {} {}", x, y)
        }
    }

    let value = Some(5);

    match value {
        Some(5..=10) => {
            println!("[STATEMENT 1]");
        }

        Some(1 | 2 | 3) => {
            println!("[STATEMENT 2]");
        }

        Some(x @ 11..20) => {
            println!("[STATEMENT 3] - Vars: {}", x);
        }

        Some(x) if x % 2 == 0 => {
            println!("[STATEMENT 4] - Vars: {}", x);
        }

        Some(x) => {
            println!("[STATEMENT 5] - Vars: {}", x);
        }

        None => {
            println!("[STATEMENT 6]");
        }
    }

    let arr = [1, 2, 3];

    match arr {
        [0..5, index1, index2] => {
            println!("[STATEMENT 1] - Vars: {} {}", index1, index2);
        }

        [5..=10, index1, index2] if index1 % 2 ==0 => {
            println!("[STATEMENT 2] - Vars: {} {}", index1, index2);
        }

        [index0 @ 11..=15, index1, index2] if index1 % 2 ==0 => {
            println!("[STATEMENT 2] - Vars: {} {} {}", index0, index1, index2);
        }

        [index0 @ (16 | 17 | 20), rest @ ..] => {
            println!("[STATEMENT 2] - Vars: {} {:?}", index0, rest);
        }

        [index0, index1, index2] => {
            println!("[STATEMENT 3] - Vars: {} {} {}", index0, index1, index2);
        }
    }
}




