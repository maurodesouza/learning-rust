# Rust `RefCell` - Concepts and Examples

<br/>

## 1. **What is `RefCell`?**

`RefCell<T>` is a **smart pointer** that enables **interior mutability**. It enforces Rust's borrowing rules at **runtime** instead of at compile time.

```rust
use std::cell::RefCell;

let x = RefCell::new(5);
let mut y = x.borrow_mut();
*y += 1; // Modifying the value
```

  * The value inside the `RefCell` can be **modified**, even if the `RefCell` itself is immutable.
  * It will **panic** if the borrowing rules are violated at runtime.

## 2\. **Runtime Mutability**

Rust's compiler usually prevents you from having multiple mutable references (`&mut`) to the same data. `RefCell` defers this check to runtime.

```rust
let x = RefCell::new(vec![1, 2, 3]);

// borrow() to read the data.
let r1 = x.borrow();
//let r2 = x.borrow_mut(); // Panic! A shared borrow already exists.

// borrow_mut() to modify.
drop(r1); // Drop the shared borrow
let r2 = x.borrow_mut();
r2.push(4); // Now it's possible to modify.
```

  * `RefCell::borrow()`: Returns a shared, immutable reference (`Ref<T>`).
  * `RefCell::borrow_mut()`: Returns a unique, mutable reference (`RefMut<T>`).

`RefCell` maintains a borrow counter.

  - `.borrow()` increases the shared borrow count.
  - `.borrow_mut()` increases the exclusive borrow count.
  - If the exclusive borrow count is greater than 0, `.borrow()` will fail.
  - If the shared borrow count is greater than 0, `.borrow_mut()` will fail.

-----

## 3. **`RefCell` vs. References (`&T`)**

### Reference (`&T`)

```rust
let mut x = 10;
let r1 = &mut x; // A mutable borrow
// let r2 = &mut x; // Compile-time error!
```

  * The compiler **prevents** multiple mutable references.
  * Checked **at compile time**.

### `RefCell<T>`

```rust
use std::cell::RefCell;

let x = RefCell::new(10);
let r1 = x.borrow_mut();
let r2 = x.borrow_mut(); // Runtime panic!
```

  * The program **compiles**, but **crashes** at runtime if borrowing rules are violated.
  * Checked **at runtime**.

-----

## 4. **`Rc` + `RefCell`**

`RefCell` is often used with `Rc` (Reference Counted) to allow both **multiple owners** and **interior mutability**.

```rust
use std::rc::Rc;
use std::cell::RefCell;

let shared_value = Rc::new(RefCell::new(10));

let a = Rc::clone(&shared_value);
let b = Rc::clone(&shared_value);

// Modifying the value through either smart pointer
*a.borrow_mut() += 5;
println!("Value: {}", *b.borrow()); // Output: 15
```

  * `Rc` allows both `a` and `b` to share ownership of the same `RefCell`.
  * `RefCell` allows the value inside `a` and `b` to be **modified**.

-----

## 5. **Summary Table**

| Concept    | `&mut T`                | `RefCell<T>`                                |
| ----------- | ----------------------- | ------------------------------------------- |
| Checking    | Compile-time            | Runtime                                   |
| Panics?     | No, it's a compiler error | Yes, if borrowing rules are broken          |
| Mutability  | Direct mutability       | Interior mutability                        |
| Ownership   | Temporary borrow        | `RefCell` owns the value                    |
| Use case    | Most common use cases   | Scenarios with interior mutability and `Rc<T>` |

<br />

`RefCell` is the solution when Rust's compile-time borrowing rules are too restrictive for your code, allowing you to **add mutability to data that would otherwise be immutable**.
