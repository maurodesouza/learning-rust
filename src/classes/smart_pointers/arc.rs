use rand::Rng;
use std::{sync::{Arc, Mutex}, thread, time::{Duration, Instant}};

struct Pocket {
    cash: u32
}

#[derive(Clone, Debug)]
struct Transaction {
    value: u32
}

fn deposit_value(transactions: Vec<Transaction>, mutex_pocket: Arc<Mutex<Pocket>>) -> () {
    for transaction in transactions {
        thread::sleep(Duration::from_secs(1));

        let mut pocket = mutex_pocket.lock().unwrap();
        pocket.cash += transaction.value;

        println!("Value update!!");
        println!("Thread: {:?} | Transaction Value: {} | Pocket Value: {}", thread::current().id(), transaction.value, pocket.cash);
    }
}

const TOTAL_THREADS: u8 = 8;

pub fn exec() {
    let start = Instant::now();
    let mut value_to_deposit = 60_000_00;

    let max_amount = 1_500_00;
    let min_amount = 500_00;

    let mut random_generator = rand::rng();
    let mut transactions: Vec<Transaction> = Vec::new();

    loop {
        if value_to_deposit <= 0 {
            break
        }

        let value = random_generator.random_range(min_amount..=max_amount);

        if value + min_amount > value_to_deposit {
            transactions.push(Transaction{ value: value_to_deposit });
            value_to_deposit = 0;
        } else {
            value_to_deposit -= value;
            transactions.push(Transaction{ value: value });
        }
    }

    let transactions_per_thread = transactions.len() / TOTAL_THREADS as usize;

    let pocket= Arc::new(Mutex::new(Pocket{ cash: 0 }));
    let mut handles = Vec::new();

    for index in 0..TOTAL_THREADS {
        let cloned_pocket = Arc::clone(&pocket);
        let is_last = index + 1 == TOTAL_THREADS;

        let start = index as usize * transactions_per_thread;
        let end = if is_last { transactions.len() } else { start + transactions_per_thread };

        let thread_transactions =  transactions[start..end].to_vec();

        let handle = thread::spawn(move || {
            deposit_value(thread_transactions,cloned_pocket )
        });

        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    let final_pocket = pocket.lock().unwrap();

    println!("Final Pocket Value: {}", final_pocket.cash);
    println!("Execution time: {:?} | Total Threads: {}", start.elapsed().as_micros(), TOTAL_THREADS);
}
