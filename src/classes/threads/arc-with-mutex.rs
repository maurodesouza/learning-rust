use rand::Rng;
use std::{collections::HashMap, sync::{mpsc, Arc, Mutex}, thread, time::{Instant}};

const TOTAL_THREADS: u8 = 3;
const TIME_TO_GENERATE_NUMBER_IN_SECS: u64 = 10;

const MIN_VALUE: u32 = 50;
const MAX_VALUE: u32 = 250;

fn format_number(number: impl ToString) -> String {
    let mut string = String::new();
    let mut count = 0;

    for c in number.to_string().chars() {
        if count == 3 {
            string.push('.');
            count = 0
        }

        string.push(c);
        count += 1;
    }

    string
}

pub fn exec() {
    let mut handles = vec![];

    let total = Arc::new(Mutex::new(0));
    let generated_values = Arc::new(Mutex::new(vec![]));

    let (sender, receiver) = mpsc::channel();

    for _ in 0..TOTAL_THREADS {
        let sender_clone = sender.clone();

        let total_clone = Arc::clone(&total);
        let generated_values_clone = Arc::clone(&generated_values);

        handles.push(
            thread::spawn(move || {
                let start = Instant::now();
                let mut random_generator = rand::rng();

                loop {
                    if Instant::now().duration_since(start).as_secs() > TIME_TO_GENERATE_NUMBER_IN_SECS {
                        break
                    }

                    // thread::sleep(Duration::from_millis(200));

                    let value = random_generator.random_range(MIN_VALUE..=MAX_VALUE);

                    let mut total_guard = total_clone.lock().unwrap();
                    let mut values_guard = generated_values_clone.lock().unwrap();

                    *total_guard += value;
                    values_guard.push(value);

                    sender_clone.send(format!("{:?}", thread::current().id())).unwrap();
                }
            })
        );
    }

    drop(sender);

    let generated_values_clone = Arc::clone(&generated_values);

    let receiver_handle = thread::spawn(move || {
        let mut total = 0;

        let mut map = HashMap::new();

        for key in receiver {
            let mut values_guard = generated_values_clone.lock().unwrap();

            if let Some(amount) = values_guard.pop() {
                total += amount;

                map
                    .entry(key)
                    .and_modify(|reference| *reference += amount)
                    .or_insert(amount);
            };
        }

        (total, map)
    });

    for handle in handles {
        let _ = handle.join();
    }

    let (total_received, map) = receiver_handle.join().unwrap();

    let total_guard = total.lock().unwrap();
    let values_guard = generated_values.lock().unwrap();


    assert_eq!(*total_guard, total_received);
    assert_eq!(values_guard.is_empty(), true);

    println!("Total generate with {} threads in {} seconds is: {}\n", TOTAL_THREADS, TIME_TO_GENERATE_NUMBER_IN_SECS, format_number(total_received));

    for (key, count) in map { println!("{}: {}", key, format_number(count)) }
}
