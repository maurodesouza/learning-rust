pub fn exec() {
    let option = Some("hello".to_string());

    match option {
        Some(ref string) => println!("{}", string),
        None => ()
    }   

    match option.as_ref() {
        Some(string) => println!("{}", string),
        None => ()
    }   

    if let Some(ref string) = option {
        println!("{}", string);
    }

    if let Some(string) = option.as_ref() {
        println!("{}", string);
    }
}
