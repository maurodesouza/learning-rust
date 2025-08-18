fn largest<'a>(arg1: &'a str, arg2: &'a str) -> &'a str {
    if arg1 > arg2 { arg1 } else { arg2 }
}

pub fn exec() {
    let value1 = "testing-1".to_string();
    let result: &str;
    {
        let value2= "testing-2".to_string();
        result = largest(&value1, &value2);

        println!("Result in the scope: {}", result)
    }

    // println!("Result outside scope: {}", result) // throw an error, because value2 live only in the scope;
}
