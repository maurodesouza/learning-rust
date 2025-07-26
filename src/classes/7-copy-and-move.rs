#[derive(Copy, Clone)]
struct CopyStruct {
    i: char,
    value: i32,
}

struct MoveStruct {
    i: char,
    value: i32,
}

pub fn exec() {
    /*
        Are Copy:

        * All scalar types: i*, u*, f*, bool, char
        * Pointers:
            - Immutable references: &T
            - Raw pointers: *const T, *mut T
        * Arrays and Tuples: if all their elements are Copy
        * Structs: if all their fields are Copy, and must declare #[derive(Copy, Clone)]
        * Enums: only if all variants' data are Copy, and #[derive(Copy, Clone)] is required
    */
    
    let x = 10;
    let y = x;

    println!("The x value is: {x}");
    println!("The y value is: {y}");

    let x = CopyStruct { i: 'a', value: 32 };
    let y = x;

    println!("The x value is: {} and {}", x.i, x.value);
    println!("The y value is: {} and {}", y.i, y.value);

    let x = MoveStruct { i: 'a', value: 32 };
    let y = x;

    // println!("The x value is: {} and {}", x.i, x.value); // Throw a borrow error
    println!("The y value is: {} and {}", y.i, y.value);

    let x = String::from("Hello");
    let y = x.clone();

    println!("The x value is: {x}");
    println!("The y value is: {y}");
}