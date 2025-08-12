use std::io;
use std::process;

use std::fs::File;
use std::io::BufRead;
use std::collections::HashMap;

pub fn exec() {
    let mut counter: HashMap<String, u32> = HashMap::new();

    let file = match File::open("src/assets/random-text.txt") {
        Ok(f) => f,
        Err(err) => {
            eprintln!("An Error occurred: {}", err);

            process::exit(0);
        }
    };

    let reader = io::BufReader::new(file);

    for line in reader.lines() {
        if let Ok(row) = line {
            let words = row.split_whitespace();

            for word in words {
                let key = word
                    .to_lowercase()
                    .chars()
                    .filter(|c| !c.is_ascii_punctuation())
                    .collect();

                counter
                    .entry(key)
                    .and_modify(|v| *v += 1)
                    .or_insert(1);
            }
        }
    }


    let mut words_vec : Vec<(&String, &u32)>= Vec::new();

    for (word, count) in counter.iter() {
        words_vec.push((word, count));
    }

    words_vec.sort_by(|a, b| b.1.cmp(&a.1));

    for (word, count) in words_vec {
        println!("{}: {}", word, count);
    }
}
