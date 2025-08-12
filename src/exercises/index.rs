use crate::exercises::factorial;
use crate::exercises::prime_numbers;
use crate::exercises::catch_typed_words;
use crate::exercises::count_words;

const CURRENT_EXERCISE: &str = "count words";

pub fn exec() {
    match CURRENT_EXERCISE {
        "factorial" => factorial::exec(),
        "prime numbers" => prime_numbers::exec(),
        "catch typed words"=> catch_typed_words::exec(),
        "count words"=> count_words::exec(),
        _ => println!("Hello!"),
    }
}
