pub fn exec() {
    let foo = 5;
    println!("The initial value of foo is: {foo}");

    let foo = foo + 1;
    println!("The new value of foo is: {foo}");

    {
        let foo = foo * 2;
        println!("The value of foo in the inner scope is: {foo}");
    }

    println!("The value of foo outside of scope is: {foo}");

    let foo = "string";
    println!("The value of foo now is: {foo}");


    // let mut baa = 5;
    // baa = ""; // This will throw an error
    // let baa = "baa"; // This won't throw an error
    // println!("The value of baa is: {baa}");

    let my_value = {
        2 * 2
    };

    println!("The value must be 4: {my_value}");
}
