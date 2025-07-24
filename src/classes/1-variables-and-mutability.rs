pub fn exec() {
    let my_var_immutable = 23;
    println!("My immutable var: {my_var_immutable}");

    let mut my_var_mutable = 12;
    println!("My mutable var and its initial value is: {my_var_mutable}");

    my_var_mutable = 5;
    println!("My mutable var and its new value is: {my_var_mutable}");

    let my_new_var_immutable = "test";
    println!("My new immutable var is: {my_new_var_immutable}");

    let my_new_var_immutable = "test edited";
    println!("My new immutable var value is: {my_new_var_immutable}");

    let my_var = 1;
    let mut my_second_var = 1;
    println!("My vars in the function scope: {my_var} and {my_second_var}");

    {
        let my_var = 2;
        my_second_var = 2;
        println!("My vars in another scope: {my_var} and {my_second_var}");
    }

    println!("My vars in the function scope again: {my_var} and {my_second_var}");

    const MY_CONSTANT: i32 = 1;
    println!("My constant value is: {MY_CONSTANT}");
    
    {
        const MY_CONSTANT: i32 = 2;
        println!("My constant value in another scope is: {MY_CONSTANT}");
    }
}
