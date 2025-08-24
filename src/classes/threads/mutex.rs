use std::{ sync::Mutex, thread, time::Duration };

const TOTAL_THREADS: u8 = 3;

pub fn exec() {
    // Simple use

    println!("Executing: Simple use\n");

    let mutex = Mutex::new(String::from("hello")); // All inside of mutex can be mutable.

    {
        let mut mutex_guard = mutex.lock().unwrap();
        mutex_guard.push_str(" world!");
    } // Automatic unlock here in the final of the scope!

    let string = mutex.lock().unwrap();
    assert_eq!(*string, String::from("hello world!"));

    // Using with scoped threads

    println!("Executing: Using with scoped threads\n");

    let string_value = "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat.";

    let mutex_string = Mutex::new(string_value.to_string());

    thread::scope(|scope| {
        for _ in 0..TOTAL_THREADS {
            scope.spawn(|| {
                loop {
                    let mut string_guard = mutex_string.lock().unwrap();

                    let char_with_index = string_guard
                        .char_indices()
                        .find_map(
                            |(index, char)| if char.is_lowercase() { Some((index, char)) } else { None }
                        );

                    if let Some((index, char)) = char_with_index {
                        string_guard.replace_range(
                            index..(index + char.len_utf8()),
                            &char.to_uppercase().to_string()
                        );
                    } else { break }
                }
            });
        }
    });

    let string = mutex_string.lock().unwrap();
    assert_eq!(*string, string_value.to_uppercase().to_string());

    // Poisoned Mutex

    println!("Executing: Poisoned Mutex\n");

    let amount_mutex = Mutex::new(0);

    let closure_body = |thread_index: u8| {
        for i in 1..=10 {
            thread::sleep(Duration::from_millis(200));

            if let Ok(mut amount_guard) = amount_mutex.lock() {
                *amount_guard += 1;

                if thread_index == 2 && i == 5 {
                    *amount_guard = 0;

                    panic!("Unexpected Error!");
                }
            }
        }
    };

    thread::scope(|scope| {
        let mut handles = vec![];

        for index in 0..TOTAL_THREADS {
            handles.push(scope.spawn(move || closure_body(index)))
        }

        for handle in handles {
            let _ = handle.join();
        }
    });

    let amount = amount_mutex
        .lock()
        .unwrap_or_else(|reference| reference.into_inner());

    assert_eq!(*amount, 0);

    // Cleaning Poisoned Mutex

    println!("\nExecuting: Cleaning Poisoned Mutex\n");

    let amount_mutex = Mutex::new(0);

    let closure_body = |thread_index: u8| {
        for i in 1..=10 {
            thread::sleep(Duration::from_millis(200));

            if let Ok(mut amount_guard) = amount_mutex.lock() {
                *amount_guard += 1;

                if thread_index == 2 && i == 5 {
                    *amount_guard = 0;

                    panic!("Unexpected Error!");
                }
            } else {
                amount_mutex.clear_poison();
                *amount_mutex.lock().unwrap() += 1;
            }
        }
    };

    thread::scope(|scope| {
        let mut handles = vec![];

        for index in 0..TOTAL_THREADS {
            handles.push(scope.spawn(move || closure_body(index)))
        }

        for handle in handles {
            let _ = handle.join();
        }
    });

    let amount = amount_mutex
        .lock()
        .unwrap_or_else(|reference| reference.into_inner());

    assert_eq!(*amount, 10) // 5 remaining from the last 2 threads
}
