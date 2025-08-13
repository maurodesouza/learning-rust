use crate::exercises::factorial;
use crate::exercises::prime_numbers;
use crate::exercises::catch_typed_words;
use crate::exercises::count_words;
use crate::exercises::guess_the_number;

const CURRENT_EXERCISE: &str = "guess the number";

pub fn exec() {
    match CURRENT_EXERCISE {
        "factorial" => factorial::exec(),
        "prime numbers" => prime_numbers::exec(),
        "catch typed words" => catch_typed_words::exec(),
        "count words" => count_words::exec(),
        "guess the number" => guess_the_number::exec(),
        _ => println!("Hello!"),
    }
}
