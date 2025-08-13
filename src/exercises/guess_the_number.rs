use std::io;
use rand::Rng;
use std::process::Command;

pub fn exec() {
    println!("Guess the number\nIt is between 1 and 100!");

    let mut tries = 0;
    let mut random_generator = rand::rng();
    let random_number = random_generator.random_range(1..=100);

    loop {
        let mut input = String::new();

        io::stdin().read_line(&mut input).expect("Something went wrong.");

        let formatted_input =input.trim();
        let value: Result<i32, _> = formatted_input.parse();

        Command::new("clear").status().unwrap();

        match value {
            Err(err) => {
                println!("It wasn't possible parse the '{}' to a number.\nErr: {}\nPlease, type a valid number.", formatted_input, err);

                continue;
            }
            Ok(number) => {
                tries += 1;

                if number == random_number {
                    println!("🎉🎉🎉 You found it! Total tries: {}", tries);

                    break;
                }

                println!("Your last try was {}. Total tries: {}", number, tries);

                if number > random_number {
                    println!("The correct number is less than {}", number);

                    continue;
                }

                if number < random_number {
                    println!("The correct number is more than {}", number);

                    continue;
                }
            },
        }

    }
}
