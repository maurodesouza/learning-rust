use std::{thread, time::Duration};

const TOTAL_THREADS: u8 = 3;

pub fn exec() {
    let string = "Hello World!";

    let thread_closure = || {
        let thread_info = thread::current();

        let name = thread_info
                .name()
                .map(|name| name.to_string())
                .unwrap_or_else(|| format!("{:?}", thread_info.id()));

        for i in 1..=5 {
            println!("Thread: {:?} | Count: {}", name, i);
            thread::sleep(Duration::from_millis(100));
        }

        string.to_string()
    };

    // Simple finishing

    println!("Simple Finishing\n");

    let handle = thread::spawn(thread_closure);
    handle.join().unwrap();

    // Finishing multiples at same time

    println!("\nMultiple Finishing\n");

    let mut handles = Vec::new();

    for _ in 0..TOTAL_THREADS {
        let handle = thread::spawn(thread_closure);
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    // Catch returned values

   println!("\nCatch returned values\n");

    let handle = thread::spawn(thread_closure);
    let value = handle.join().unwrap();

    assert_eq!(value, string.to_string());

    // Waiting without blocking main thread

    println!("\nWaiting without block main thread\n");

    let handle = thread::spawn(thread_closure);

    while !handle.is_finished() {
        thread::sleep(Duration::from_millis(50));
        println!("Waiting thread...")
    }
}
