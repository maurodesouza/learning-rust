use std::{sync::{Arc, Condvar, Mutex}, thread, time::Duration};

use rand::Rng;

const PRODUCER_THREADS: usize = 2;
const CONSUMER_THREADS: usize = 4;

pub fn exec() {
    let mut handles = Vec::new();

    let condvar_arc = Arc::new(Condvar::new());
    let stop_flag = Arc::new(Mutex::new(false));
    let queue_arc = Arc::new(Mutex::new(Vec::new()));

    for _ in 1..=PRODUCER_THREADS {
        let condvar_arc_clone = Arc::clone(&condvar_arc);
        let stop_flag_clone = Arc::clone(&stop_flag);
        let queue_arc_clone = Arc::clone(&queue_arc);

        handles.push(
            thread::spawn(move || {
                let mut random_generator = rand::rng();

                loop {
                    if *stop_flag_clone.lock().unwrap() {
                        break
                    }

                    let sleep_in_millis = random_generator.random_range(700..=1200);
                    thread::sleep(Duration::from_millis(sleep_in_millis));

                    let total_numbers_to_be_generated = random_generator.random_range(5..=20);
                    let mut queue_guard = queue_arc_clone.lock().unwrap();

                    for _ in 1..=total_numbers_to_be_generated {
                        let value = random_generator.random_range(1..=100);
                        queue_guard.push(value);
                    }

                    condvar_arc_clone.notify_all();
                }
            })
        );
    }

    for _ in 1..=CONSUMER_THREADS {
        let condvar_arc_clone = Arc::clone(&condvar_arc);
        let stop_flag_clone = Arc::clone(&stop_flag);
        let queue_arc_clone = Arc::clone(&queue_arc);

        handles.push(
            thread::spawn(move || {
                let mut random_generator = rand::rng();

                loop {
                    if *stop_flag_clone.lock().unwrap() && queue_arc_clone.lock().unwrap().is_empty() {
                        break
                    }

                    let sleep_in_millis = random_generator.random_range(50..=300);
                    thread::sleep(Duration::from_millis(sleep_in_millis));

                    let mut result = condvar_arc_clone
                        .wait_timeout_while(
                            queue_arc_clone.lock().unwrap(),
                            Duration::from_secs(3),
                            |queue|  queue.is_empty()
                        )
                        .unwrap();

                    if !result.1.timed_out() {
                        let value = result.0.pop().unwrap();

                        println!("Thread {:?} consumed the value {value}", thread::current().id());
                    }
                }
            })
        );
    }

    thread::sleep(Duration::from_secs(10));

    {
        let stop_flag_clone = Arc::clone(&stop_flag);
        let mut flag = stop_flag_clone.lock().unwrap();

        *flag = true;
    }

    for handle in handles {
        handle.join().unwrap();
    }

    let queue_guard = queue_arc.lock().unwrap();

    assert_eq!(queue_guard.is_empty(), true);
}


