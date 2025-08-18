# Rust `Rc` - Concepts and Examples

<br/>

## 1. **What is Rc?**

`Rc<T>` (Reference Counted) is a **smart pointer** that allows multiple owners for the same value in the heap. It keeps a **reference count** to manage memory.

```rust
use std::rc::Rc;

let a = Rc::new(5);
let b = Rc::clone(&a); // increase reference count
```

* Both `a` and `b` point to the **same heap value**.
* The value is only dropped when all `Rc` owners go out of scope.

## 2. **Multiple Owners**

`Rc` allows a value to have **multiple owners**, which is useful for **shared data structures** like trees or graphs.

```rust
struct Node {
    value: i32,
    next: Option<Rc<Node>>,
}

let a = Rc::new(Node { value: 1, next: None });
let b = Rc::new(Node { value: 2, next: Some(Rc::clone(&a)) });
let c = Rc::new(Node { value: 3, next: Some(Rc::clone(&a)) });
```

* Here, `a` has **three owners**: the original `a` and the `next` pointers in `b` and `c`.

## 3. **Stack vs Heap Visualization**

### Reference (`&T`)

```rust
let x = 10;
let r1 = &x;
let r2 = &x;
```

```
Stack:
  x: 10
  r1: -> x
  r2: -> x

Heap:
  (none)
```

* Temporary “windows” into `x`.
* Lifetime bound by `x`.
* No reference counting.

### Rc<T>

```rust
let a = Rc::new(10);
let b = Rc::clone(&a);
let c = Rc::clone(&a);
```

```
Stack:
  a: Rc -> heap_value
  b: Rc -> heap_value
  c: Rc -> heap_value

Heap:
  heap_value: 10
  strong_count: 3
```

* Value only destroyed when `strong_count` reaches 0.
* Multiple owners can exist independently of scope.

## 4. **Mutability**

* `Rc<T>` is **immutable by default**.
* For shared mutable data, combine `Rc<T>` with `RefCell<T>`.

```rust
use std::rc::Rc;
use std::cell::RefCell;

let shared = Rc::new(RefCell::new(5));
*shared.borrow_mut() += 1;
```

## 5. **Summary Table**

| Concept    | `&T`                    | `Rc<T>`                                   |
| ---------- | ----------------------- | ----------------------------------------- |
| Owners     | Single owner            | Multiple owners                           |
| Lifetime   | Compile-time            | Runtime (reference count)                 |
| Mutability | Follows borrowing rules | Immutable by default, use RefCell for mut |
| Use case   | Temporary borrowing     | Shared ownership (trees, graphs)          |

<br />

`Rc<T>` is essentially a **way to share ownership safely in Rust**, while `&T` is just a **temporary reference with strict lifetime rules**.
