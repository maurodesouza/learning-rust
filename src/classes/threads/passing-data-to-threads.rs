use rand::Rng;
use std::{thread, time::Duration};

const TOTAL_THREADS: u8 = 3;

pub fn exec() {
    // Passing data

    let copy_var = 5;
    let move_var = String::from("hello");

    // And both cases, it is necessary move the ownership to the thread's closure

    let handle_with_copy = thread::spawn(move || copy_var + 5);
    let handle_with_move = thread::spawn(move || move_var + " world");

    let result_with_copy = handle_with_copy.join().unwrap();
    let result_with_move = handle_with_move.join().unwrap();

    assert_eq!(result_with_copy, 10);
    assert_eq!(result_with_move, String::from("hello world"));

    // println!("Copy var is valid? {}", copy_var); => TRUE
    // println!("Move var is valid? {}", move_var); => FALSE

    // Borrowing Data

    let copy_var = 5;
    let move_var = vec![1, 2, 3];

    let scope_handle = thread::scope(|scope| {
        let mut handles = Vec::new();

        // Here, prevails the borrowing rules

        for _ in 0..TOTAL_THREADS {
            handles.push(
                scope.spawn(|| {
                    let mut total = 0;

                    for int in move_var.iter() {
                        total += int + copy_var;
                    };

                    total
                })
            );
        }

        let mut total = 0;

        for handle in handles {
            let result = handle.join().unwrap();

            assert_eq!(result, 21);

            total += result
        }

        total
    });

    assert_eq!(scope_handle, 63);

    // Scope has automatic handle.join

    let names = ["Thread 1", "Thread 2", "Thread 3"];
    let mut random_generator = rand::rng();

    thread::scope(|scope| {

        // Here, prevails the borrowing rules

        let thread_closure = |wait|  {
            for i in 1..=5 {
                println!("Thread: {:?} | Count: {}", thread::current().name(), i);
                thread::sleep(Duration::from_millis(wait));
            }
        };

        for i in 0..TOTAL_THREADS {
            let wait = random_generator.random_range(100..=400);

            thread::Builder::new()
                .name(names[i as usize].to_string())
                .spawn_scoped(scope, move || thread_closure(wait))
                .unwrap();
        };
    });

    println!("Main thread finished!");
}
