# Rust `Arc` - Concepts and Examples

<br/>

## 1. **What is `Arc`?**

`Arc<T>` (Atomic Reference Counted) is a **smart pointer** that provides **shared ownership** of a value. It's a thread-safe version of `Rc<T>`, allowing the value to be shared across **multiple threads**.

```rust
use std::sync::Arc;
use std::thread;

let a = Arc::new(5);
let b = Arc::clone(&a); // Thread-safe reference count increase
```

  * `Arc` maintains a **reference count** to track how many owners exist.
  * The value is only deallocated when all `Arc` owners go out of scope, similar to `Rc<T>`.

## 2. **Shared Ownership Across Threads**

`Arc` is essential for **multithreaded programming**. It allows you to safely share a single value with multiple threads, each of which can independently read or own a "reference" to that value.

```rust
use std::sync::Arc;
use std::thread;

let numbers = Arc::new(vec![1, 2, 3]);
let mut handles = vec![];

for i in 0..3 {
    let numbers_clone = Arc::clone(&numbers);
    let handle = thread::spawn(move || {
        // Each thread has a shared reference to the same vector
        println!("Thread {}: {:?}", i, numbers_clone);
    });
    handles.push(handle);
}

for handle in handles {
    handle.join().unwrap();
}
```

  * The `Arc::clone()` operation increases the atomic reference count, ensuring the shared data remains valid for all threads.
  * When a thread finishes, its `Arc` drops, and the count decreases. The data is only deallocated when the last `Arc` is dropped.

## 3. **`Arc` vs. `Rc`**

| Feature | `Rc<T>` | `Arc<T>` |
| :--- | :--- | :--- |
| **Safety** | Not thread-safe | **Thread-safe** |
| **Overhead** | Lower overhead | Slightly higher overhead (due to atomic operations) |
| **Use case** | Single-threaded applications | **Multithreaded applications** |

  * `Rc<T>` is simpler and faster because it doesn't need atomic operations for its reference count.
  * `Arc<T>` uses **atomic operations** to ensure the reference count is incremented and decremented correctly, even when multiple threads are doing it simultaneously. This is why it has a slightly higher performance cost.

## 4. **Mutability**

Like `Rc<T>`, `Arc<T>` provides **shared, immutable access** to its data by default.

For **shared mutable data** in a multithreaded context, you must combine `Arc` with a synchronization primitive like `Mutex` or `RwLock`.

```rust
use std::sync::{Arc, Mutex};
use std::thread;

let counter = Arc::new(Mutex::new(0));
let mut handles = vec![];

for _ in 0..10 {
    let counter_clone = Arc::clone(&counter);
    let handle = thread::spawn(move || {
        let mut num = counter_clone.lock().unwrap();
        *num += 1;
    });
    handles.push(handle);
}

for handle in handles {
    handle.join().unwrap();
}

println!("Final counter value: {}", *counter.lock().unwrap());
```

  * Here, `Arc` provides shared ownership, while `Mutex` ensures safe, exclusive access for a single thread at a time, preventing **data races**.

-----

## 5. **Summary Table**

| Concept | `&T` | `Box<T>` | `Rc<T>` | `Arc<T>` |
| :--- | :--- | :--- | :--- | :--- |
| **Ownership** | Borrowing | Single owner | Multiple owners | Multiple owners |
| **Location** | Stack/Heap | Heap | Heap | Heap |
| **Concurrency** | Single-thread | Single-thread | Single-thread | **Multithreaded** |
| **Mutability**| Borrow rules | Exclusive | Immutable by default | Immutable by default |
| **Use case** | Temporary access | Heap allocation | Shared data in a single-thread | **Shared data across threads** |

<br />

In short, `Arc<T>` is the multithreaded equivalent of `Rc<T>`. It allows you to safely **share data and ownership** between threads, making it a cornerstone for concurrent programming in Rust.
