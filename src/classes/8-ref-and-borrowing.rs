fn count_string_characters(s: &String) -> usize {
    s.chars().count()
}

fn add_suffix(s: &mut String, suffix: &str) {
    s.push_str(suffix);
}

fn add_prefix(s: &mut String, prefix: &str) {
    s.insert_str(0,prefix);
}

fn add_suffix_and_prefix(s: &mut String, prefix: &str, suffix: &str) {
    add_prefix(s, prefix);
    add_suffix(s, suffix);
}

pub fn exec() {
    let prefix = "Hey ";
    let suffix = " opa!";

    let string = String::from("hello");
    let size = count_string_characters(&string);

    println!("The string '{string}' has {size} characters!");

    let mut string = String::from("hello");

    add_prefix(&mut string, prefix);
    add_suffix(&mut string, suffix);

    println!("The string is: {string}");

    let mut string = String::from("hello");

    add_suffix_and_prefix(&mut string, prefix, suffix);
    println!("The string is: {string}");
}
