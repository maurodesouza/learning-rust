use std::io;
use std::process::Command;

pub fn exec() {
    let mut words: Vec<String> = Vec::new();

    loop {
        println!("\nType words or press enter to finish");

        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Something wrong happened :/");

        Command::new("clear").status().unwrap();

        input = input.trim().to_string();

        if input.len() == 0 {
            break;
        }

        let new_words: Vec<&str> = input.split_whitespace().collect();

        new_words.iter().for_each(|word| {
            words.push(word.to_string());
        });

        println!("\nAdded {} words. Total words: {}", new_words.len(), words.len());
    }

    println!("\nYou typed {} words:\n", words.len());

    for word in words {
        println!("{}", word);
    }
}
