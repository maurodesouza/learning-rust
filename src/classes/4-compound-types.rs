// 1 byte = 8 bits

pub fn exec() {
    // Tuple

    let tuple = ('a', 400, true);
    println!("My tuple has: {:?}", tuple);

    println!("The values are: {}, {} and {}", tuple.0, tuple.1, tuple.2);

    let (char, value, flag) = tuple;
    println!("The destructuring values are: {char}, {value} and {flag}");

    // ==========================================

    // Array

    let arr = [1, 2, 3, 4, 5];
    println!("My array is: {:?}", arr);
    
    let arr = [5; 5];
    println!("My array is: {:?}", arr);
    
    let arr = [1, 2, 3, 4, 5];
    println!("The value in the index 3 is: {}", arr[3]);
}