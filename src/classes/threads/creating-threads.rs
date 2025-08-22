use std::{thread, time::Duration};

const TOTAL_THREADS: u8 = 3;

pub fn exec() {
    let thread_closure = || {
        let thread_info = thread::current();

        let name = thread_info
                .name()
                .map(|name| name.to_string())
                .unwrap_or_else(|| format!("{:?}", thread_info.id()));

        for i in 1..=10 {
            println!("Thread: {:?} | Count: {}", name, i);
            thread::sleep(Duration::from_millis(100));
        }
    };

    // Simple creating

    println!("Simple Creating\n");

    let thread_1 = thread::spawn(thread_closure);
    thread_1.join().unwrap();

    // Multiple Threads

    println!("\nMultiple Threads\n");

    let mut handles = Vec::new();

    for _ in 0..TOTAL_THREADS {
        let handle = thread::spawn(thread_closure);
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    // Give a name to thread

    println!("\nWith custom name\n");

    let names = ["Thread 1", "Thread 2", "Thread 3"];
    let mut handles = Vec::new();

    for i in 0..TOTAL_THREADS {
        let thread_builder = thread::Builder::new().name(names[i as usize].to_string());
        let handle = thread_builder.spawn(thread_closure).unwrap();

        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }
}
