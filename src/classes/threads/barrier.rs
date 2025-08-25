use rand::Rng;
use std::{collections::HashMap, sync::{Arc, Barrier, Mutex}, thread, time::{Duration, Instant}};

const TOTAL_THREADS: usize = 4;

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
    let barrier_arc = Arc::new(Barrier::new(TOTAL_THREADS));

    let generated_values_arc = Arc::new(Mutex::new(Vec::new()));
    let result_arc = Arc::new(Mutex::new((0, HashMap::new())));

    let mut handles = Vec::new();

    for _ in 1..=TOTAL_THREADS {
        let barrier = Arc::clone(&barrier_arc);
        let result_clone = Arc::clone(&result_arc);
        let generated_values_clone = Arc::clone(&generated_values_arc);

        handles.push(
            thread::spawn(move || {
                let start = Instant::now();
                let mut random_generator = rand::rng();

                let sleep_time_in_millis = random_generator.random_range(1..=5) * 50;
                let time_to_generate_number_in_secs = random_generator.random_range(1..=5);

                loop {
                    if Instant::now().duration_since(start).as_secs() > time_to_generate_number_in_secs {
                        break
                    }

                    thread::sleep(Duration::from_millis(sleep_time_in_millis));

                    let value = random_generator.random_range(MIN_VALUE..=MAX_VALUE);

                    let mut values_guard = generated_values_clone.lock().unwrap();
                    values_guard.push((thread::current().id(), value));
                }

                println!("{:?} Thread has finished its execution, awaiting the others...", thread::current().id());
                let barrier_info = barrier.wait();

                if barrier_info.is_leader() {
                    println!("\n{:?} Thread will initiate final computation\n", thread::current().id());

                    let mut total = 0;
                    let mut map = HashMap::new();

                    let mut result_guard = result_clone.lock().unwrap();
                    let values_guard = generated_values_clone.lock().unwrap();

                    for (key, amount) in values_guard.iter() {
                        total += *amount;

                        map
                            .entry(key.clone())
                            .and_modify(|reference| *reference += *amount)
                            .or_insert(*amount);
                    }

                    result_guard.0 = total;
                    result_guard.1 = map;
                }
            })
        );
    }

    for handle in handles {
        let _ = handle.join();
    }

    let result_guard = result_arc.lock().unwrap();

    println!("Total generate with {} threads is: {}\n", TOTAL_THREADS, format_number(result_guard.0));

    for (key, count) in result_guard.1.iter() { println!("{:?}: {}", key, format_number(count)) }
}
