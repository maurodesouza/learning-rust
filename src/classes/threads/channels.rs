use rand::Rng;
use std::{collections::HashMap, sync::mpsc::{self, RecvTimeoutError, Sender, TryRecvError}, thread, time::Duration};

const TOTAL_THREADS: u8 = 3;

struct Payload {
    amount: u32,
    id: String
}

#[derive(PartialEq, Debug)]
enum ReceiverResult {
    OK,
    EMPTY,
    TIMEOUT,
    DISCONNECTED,
}

fn try_recv(result: Result<String, TryRecvError>) -> ReceiverResult {
    match result {
        Ok(_) => ReceiverResult::OK,
        Err(TryRecvError::Empty) => ReceiverResult::EMPTY,
        Err(TryRecvError::Disconnected) => ReceiverResult::DISCONNECTED,
    }
}

fn recv_timeout(result: Result<String, RecvTimeoutError>) -> ReceiverResult {
    match result {
        Ok(_) => ReceiverResult::OK,
        Err(RecvTimeoutError::Timeout) => ReceiverResult::TIMEOUT,
        Err(RecvTimeoutError::Disconnected) => ReceiverResult::DISCONNECTED,
    }
}

pub fn exec() {
    let string = "Hello World!";

    let (sender, receiver) = mpsc::channel::<String>();

    // Simple receive with recv

    sender.send(string.to_string()).unwrap();
    let content = receiver.recv().unwrap();

    assert_eq!(content, string.to_string());

    // Receiving with try_recv

    sender.send(string.to_string()).unwrap();

    let content = receiver.try_recv();
    let result = try_recv(content);

    assert_eq!(result, ReceiverResult::OK);

    let content = receiver.try_recv();
    let result = try_recv(content);

    assert_eq!(result, ReceiverResult::EMPTY);

    // Receiving with timeout

    sender.send(string.to_string()).unwrap();

    let content = receiver.recv_timeout(Duration::from_millis(500));
    let result = recv_timeout(content);

    assert_eq!(result, ReceiverResult::OK);

    let content = receiver.recv_timeout(Duration::from_millis(500));
    let result = recv_timeout(content);

    assert_eq!(result, ReceiverResult::TIMEOUT);

    // Using with threads!

    let (sender, receiver) = mpsc::channel::<String>();

    let mut messages = vec![];
    let mut handles = vec![];

    for i in 1..=10 {
        messages.push(format!("message {i}"));
    }

    let sender_closure =  move || {
        for message in messages {
            sender.send(message).unwrap();
            thread::sleep(Duration::from_millis(200));
        }
    };

    let receiver_closure =  move || {
        for message in receiver {
            println!("Message from receiver: {}", message)
        }
    };

    handles.push(thread::spawn(sender_closure));
    handles.push(thread::spawn(receiver_closure));

    for handle in handles {
        handle.join().unwrap()
    }

    // With many senders

    let mut handles = vec![];
    let (sender, receiver) = mpsc::channel::<Payload>();

    let sender_closure =  move |sender: Sender<Payload>, total_to_generate| {
        let mut random_generator = rand::rng();

        for _ in 0..total_to_generate {
            sender
                .send(
                    Payload {
                        amount: random_generator.random_range(100..=500),
                        id: format!("{:?}", thread::current().id())
                    }
                )
                .unwrap();
        }
    };

    let receiver_closure =  move || {
        let mut map = HashMap::new();

        for message in receiver {
            map
                .entry(message.id)
                .and_modify(|map| *map += message.amount)
                .or_insert(message.amount);
        }

        map
    };

    for _ in 1..=TOTAL_THREADS {
        let mut random_generator = rand::rng();
        let total_to_generate = random_generator.random_range(1..=100);
        let sender_clone = sender.clone();

        handles.push(thread::spawn(move || sender_closure(sender_clone, total_to_generate)));
    }

    drop(sender);

    let receiver_handle = thread::spawn(receiver_closure);

    for handle in handles {
        handle.join().unwrap()
    }

    let result = receiver_handle.join().unwrap();

    let mut threads_count_vec : Vec<(&String, &u32)>= Vec::new();

    for (thread_id, amount) in result.iter() {
        threads_count_vec.push((thread_id, amount));
    }

    threads_count_vec.sort_by(|a, b| b.1.cmp(&a.1));

    for (thread_id, amount) in threads_count_vec {
        println!("{}: {}", thread_id, amount);
    }
}
