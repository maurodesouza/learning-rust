# learning-rust

## Overview

This project is my hands-on guide to **reading and writing Rust**. It's split
into small lessons ("classes"), each one focused on a single topic. Lessons live
under `src/classes/` and run one at a time from `src/main.rs`, so you can open a
lesson, tweak the code, run it and see what happens.

Most lessons use `assert_eq!` instead of prints, so if the program runs without
panicking, every assumption in the file is true.

This README is a **quick recap** of the lessons. Read it when you forget how
something works, then jump into the lesson file for the full example.

> Some topics have deeper notes in [`src/handbook/`](src/handbook/) (traits,
> lifetimes and smart pointers).

## Contents

**Basics**

1. [Variables and Mutability](#1-variables-and-mutability)
2. [Scopes and Shadowing](#2-scopes-and-shadowing)
3. [Scalar Types](#3-scalar-types)
4. [Compound Types](#4-compound-types)
5. [Functions](#5-functions)
6. [Flow Control](#6-flow-control)
7. [Copy and Move](#7-copy-and-move)
8. [References and Borrowing](#8-references-and-borrowing)
9. [Slices](#9-slices)
10. [Structs](#10-structs)
11. [Enums](#11-enums)
12. [Match](#12-match)
13. [Option](#13-option)
14. [If Let](#14-if-let)
15. [Modules](#15-modules)
16. [Vectors](#16-vectors)
17. [HashMap](#17-hashmap)
18. [Generics](#18-generics)
19. [Traits](#19-traits)
20. [Lifetimes](#20-lifetimes)

**Smart Pointers**

21. [Box](#21-box)
22. [Rc](#22-rc)
23. [RefCell](#23-refcell)
24. [Arc](#24-arc)

**Closures**

25. [Defining a Closure](#25-defining-a-closure)
26. [Immutable Reference](#26-immutable-reference)
27. [Mutable Reference](#27-mutable-reference)
28. [Moving Ownership](#28-moving-ownership)

**Threads**

29. [Creating Threads](#29-creating-threads)
30. [Finishing Threads](#30-finishing-threads)
31. [Passing Data to Threads](#31-passing-data-to-threads)
32. [Channels](#32-channels)
33. [Mutex](#33-mutex)
34. [Arc with Mutex](#34-arc-with-mutex)
35. [Barrier](#35-barrier)
36. [RwLock](#36-rwlock)
37. [Condvar](#37-condvar)

**Extras**

- [Exercises](#exercises)
- [Which one do I use?](#which-one-do-i-use)
- [How to run](#how-to-run)

---

# Basics

## 1. Variables and Mutability

> Lesson file: [`src/classes/basic/1-variables-and-mutability.rs`](src/classes/basic/1-variables-and-mutability.rs)

Everything is **immutable by default**. If you want to change it, say so with `mut`.

```rust
let my_var = 23;        // immutable
let mut my_mutable = 12; // mutable
my_mutable = 5;          // ok

const MY_CONSTANT: i32 = 1; // constant: always needs the type, UPPER_CASE name
```

- `let` can be declared again with the same name (that's **shadowing**, see next class).
- `const` is a compile-time value, it can never change.

[Back to top](#learning-rust)

## 2. Scopes and Shadowing

> Lesson file: [`src/classes/basic/2-scopes-and-shadowing.rs`](src/classes/basic/2-scopes-and-shadowing.rs)

**Shadowing** = declaring a new variable with the same name. The new one hides
the old one, and it can even have **another type**.

```rust
let foo = 5;
let foo = foo + 1;   // 6

{
    let foo = foo * 2; // 12, only inside this scope
}

// foo is 6 again here

let foo = "string";  // ok, it's a brand new variable
```

With `mut` you can change the value, but **not the type**:

```rust
let mut baa = 5;
// baa = "";        // error: wrong type
let baa = "baa";    // ok: shadowing
```

Blocks `{ }` are expressions, the last line (no `;`) is the returned value:

```rust
let my_value = { 2 * 2 }; // 4
```

[Back to top](#learning-rust)

## 3. Scalar Types

> Lesson file: [`src/classes/basic/3-scalar-types.rs`](src/classes/basic/3-scalar-types.rs)

| Type | Kind | Notes |
| --- | --- | --- |
| `i8` `i16` `i32` `i64` `i128` `isize` | signed integers | `i32` is the default |
| `u8` `u16` `u32` `u64` `u128` `usize` | unsigned integers (no negatives) | `usize` is used for indexes and lengths |
| `f32` `f64` | floats | `f64` is the default |
| `bool` | `true` / `false` | |
| `char` | a single character, 4 bytes | `'c'`, `'✨'` (single quotes!) |

> The number in the name is the size in bits. `isize`/`usize` depend on the
> machine (32 or 64 bits).

Tip: `1_000_000` is valid, the `_` is just for readability.

[Back to top](#learning-rust)

## 4. Compound Types

> Lesson file: [`src/classes/basic/4-compound-types.rs`](src/classes/basic/4-compound-types.rs)

### Tuple

Fixed size, can mix types.

```rust
let tuple = ('a', 400, true);

tuple.0; // 'a'
let (char, value, flag) = tuple; // destructuring
```

### Array

Fixed size, **same type** for every element.

```rust
let arr = [1, 2, 3, 4, 5];
let arr = [5; 5];  // [5, 5, 5, 5, 5]

arr[3];
```

> Need something that grows? Use a `Vec` (class 16).

Print with `{:?}` (debug format), because tuples and arrays don't implement the
"pretty" `{}` format.

[Back to top](#learning-rust)

## 5. Functions

> Lesson file: [`src/classes/basic/5-functions.rs`](src/classes/basic/5-functions.rs)

```rust
fn my_function() {}

fn with_params(value: u8, label: &str) {} // params always need the type

fn sum(a: i32, b: i32) -> i32 {
    a + b  // no `;` = this is the return value
}
```

You can use `return` too, but the "last expression" style is the Rust way.

Functions can return closures:

```rust
fn closure(a: i32) -> impl Fn() -> i32 {
    move || a * 2
}

let function = closure(7);
function(); // 14
```

[Back to top](#learning-rust)

## 6. Flow Control

> Lesson file: [`src/classes/basic/6-flow-control.rs`](src/classes/basic/6-flow-control.rs)

### if / else

No parentheses needed. And `if` is an expression, so it returns values (like a ternary):

```rust
if number > 6 && number < 10 { ... } else { ... }

let text = if number % 3 == 0 { "divisible by 3" } else { "not divisible" };
```

### while

```rust
while value != 0 {
    value -= 1
}

// While the pattern matches, keep going
while let Some(value) = old_vec.pop() {
    new_vec.push(value);
}
```

### for

```rust
for i in 0..5 {}    // 0, 1, 2, 3, 4
for i in 0..=5 {}   // 0 to 5 (inclusive)
for _ in 0..10 {}   // don't care about the value
for item in &vec {} // iterate over a collection
```

### loop

Loops forever until `break`. It can **return a value** through `break`, and you
can name loops to break the outer one:

```rust
let result = 'outer: loop {
    loop {
        if done {
            break 'outer amount; // breaks the outer loop and returns `amount`
        }
    }
};
```

[Back to top](#learning-rust)

## 7. Copy and Move

> Lesson file: [`src/classes/basic/7-copy-and-move.rs`](src/classes/basic/7-copy-and-move.rs)

This is **the** Rust thing. When you do `let y = x`, one of two things happens:

- **Copy**: `x` is copied, both are still valid.
- **Move**: the ownership goes to `y`, and `x` **can't be used anymore**.

```rust
let x = 10;
let y = x;      // copy, x is still ok

let x = String::from("Hello");
let y = x;      // move, x is dead now
// println!("{x}"); // error: borrow of moved value

let y = x.clone(); // want a real copy? clone it
```

**What is Copy?**

- All scalar types (`i32`, `f64`, `bool`, `char`...)
- Immutable references (`&T`)
- Arrays and tuples, if everything inside is Copy
- Structs and enums, if all fields are Copy **and** you add `#[derive(Copy, Clone)]`

Everything else (`String`, `Vec`, your structs without derive...) **moves**.

[Back to top](#learning-rust)

## 8. References and Borrowing

> Lesson file: [`src/classes/basic/8-ref-and-borrowing.rs`](src/classes/basic/8-ref-and-borrowing.rs)

Don't want to give the ownership away? **Borrow** it with a reference.

```rust
fn count(s: &String) -> usize { s.chars().count() } // read only
fn add_suffix(s: &mut String, suffix: &str) { s.push_str(suffix); } // can change

let mut string = String::from("hello");

count(&string);
add_suffix(&mut string, " opa!");
```

**The rules:**

- Many `&T` (readers) at the same time, **or**
- Only one `&mut T` (writer).
- Never both at the same time.

[Back to top](#learning-rust)

## 9. Slices

> Lesson file: [`src/classes/basic/9-slice.rs`](src/classes/basic/9-slice.rs)

A slice is a reference to **a piece** of a string or array.

```rust
let string = String::from("I am learning rust!");

&string[..2];    // "I "            (start to 2)
&string[2..=5];  // "am l"          (2 to 5, inclusive)
&string[14..];   // "rust!"         (14 to the end)
&string[..];     // the whole thing

let arr = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
&arr[8..];       // &[9, 10]
```

> `&str` is a string slice. That's why functions usually take `&str` instead of `&String`.

[Back to top](#learning-rust)

## 10. Structs

> Lesson file: [`src/classes/basic/10-structs.rs`](src/classes/basic/10-structs.rs)

### Normal struct

```rust
#[derive(Default)]
struct User {
    name: String,
    email: String,
    age: Option<u32>,
}

let user = User {
    name: String::from("John Joe"),
    email: String::from("example@email.com"),
    ..Default::default()   // the rest with default values (needs #[derive(Default)])
};

let user2 = User { name: String::from("Other"), ..user }; // copy the rest from `user`
```

> Careful: `..user` **moves** the non-Copy fields, so `user` can be partially dead after it.

### Tuple struct and unit struct

```rust
struct RGB(u32, u32, u32);   // fields without names, rgb.0, rgb.1...
struct Points(u32, u32, u32); // same shape, but a DIFFERENT type than RGB
struct Empty;                 // no fields at all
```

### Methods (`impl`)

```rust
impl Person {
    fn create_person(age: u8) -> Self {    // no self = associated fn (like static)
        Self { age: Some(age) }
    }

    fn is_legal_age(&self) -> bool {       // &self = read
        self.age.unwrap_or_default() >= 18
    }

    fn update_age(&mut self, new_age: u8) { // &mut self = change
        self.age = Some(new_age)
    }
}

let mut person = Person::create_person(20);
person.is_legal_age();

Person::update_age(&mut person, 2); // same as person.update_age(2)
```

[Back to top](#learning-rust)

## 11. Enums

> Lesson file: [`src/classes/basic/11-enums.rs`](src/classes/basic/11-enums.rs)

Enums in Rust are super powerful because **each variant can carry data**.

```rust
enum Status { ACTIVE, WAITING, FINISHED } // simple

enum Event {
    Update { entity: String, field: Fields, value: Value }, // like a struct
    Ping,                                                   // nothing
    Delete(String, i32),                                    // like a tuple
}
```

Enums can have methods too (`impl Event { ... }`), and you read the data with `match`:

```rust
match self {
    Event::Update { entity, field, value } => { ... }
    Event::Ping => { ... }
    Event::Delete(entity, id) => { ... }
}
```

[Back to top](#learning-rust)

## 12. Match

> Lesson file: [`src/classes/basic/12-match.rs`](src/classes/basic/12-match.rs)

`match` is a `switch` on steroids. It **must cover every case**, otherwise it
doesn't compile.

```rust
match number {
    7 | 8 | 11 => {}       // or
    9..11 => {}            // range (9, 10)
    ..7 => {}              // less than 7
    12.. => {}             // 12 or more
}

match value {
    Some(x @ 11..20) => {}          // `@` = match a pattern AND keep the value in x
    Some(x) if x % 2 == 0 => {}     // guard: extra condition
    Some(x) => {}
    None => {}
}

match tuple {
    (0, 20..=30) => {}
    (x, y) => {}                     // catch everything else
}

match arr {
    [first @ (16 | 17), rest @ ..] => {} // `..` = the rest of the array
    [a, b, c] => {}
}

match rectangle {
    Shapes::Rectangle { x: opa, y: eae } => {} // rename fields
}
```

> Use `_ => {}` as the "default" case.

[Back to top](#learning-rust)

## 13. Option

> Lesson file: [`src/classes/basic/13-option.rs`](src/classes/basic/13-option.rs)

Rust has **no null**. A value that may not exist is an `Option<T>`: it's either
`Some(value)` or `None`.

```rust
let option: Option<u8> = Some(33);
let empty: Option<u8> = None;
```

### Checking

```rust
option.is_some();                   // true
option.is_none();                   // false
option.is_some_and(|v| v == 33);    // true
option.is_none_or(|v| v < 40);      // true
```

### Getting the value out

```rust
option.unwrap();                // 33, PANICS if None
option.expect("message");       // same, but with your message
empty.unwrap_or(5);             // 5
empty.unwrap_or_default();      // 0
empty.unwrap_or_else(|| 8 + 2); // 10 (lazy)
```

### Transforming

```rust
option.map(|x| format!("Hello {x}"));       // Some("Hello 33")
option.map_or(default, |x| ...);            // value, or default if None
option.filter(|x| *x > 5);                  // Some(33), or None if it fails
```

### Combining

| Method | Result |
| --- | --- |
| `a.and(b)` | `b` if both are `Some`, otherwise `None` |
| `a.or(b)` | `a` if it's `Some`, otherwise `b` |
| `a.xor(b)` | `Some` only if **exactly one** of them is `Some` |

### Pipeline

`and_then` chains functions that return `Option`. If any step returns `None`,
the rest is skipped. `inspect` lets you peek in the middle:

```rust
option
    .and_then(divide_by_two)
    .inspect(|v| println!("[Step 1]: {v}"))
    .and_then(multiply_by_five)
    .and_then(is_bigger_than_forty)
    .or_else(get_default_value) // fallback if something returned None
    .unwrap();
```

### Changing in place

```rust
let mut my_option = Some(1);

my_option.replace(5);   // puts 5, returns the old Some(1)
my_option.take();       // returns Some(5), leaves None behind
my_option.take_if(|x| *x > 3); // takes only if the condition is true
```

### Borrowing what's inside

```rust
my_option.as_ref();  // Option<&T>: read without moving the value
my_option.as_mut();  // Option<&mut T>: change the value inside
```

[Back to top](#learning-rust)

## 14. If Let

> Lesson file: [`src/classes/basic/14-if-let.rs`](src/classes/basic/14-if-let.rs)

When you only care about **one** case of a `match`, use `if let`:

```rust
// instead of this
match option {
    Some(ref string) => println!("{string}"),
    None => ()
}

// do this
if let Some(string) = option.as_ref() {
    println!("{string}");
}
```

> `ref` or `.as_ref()` borrow the value, so `option` is still usable after.
> Without them, the `String` would be moved out.

[Back to top](#learning-rust)

## 15. Modules

> Lesson file: [`src/classes/basic/15-modules.rs`](src/classes/basic/15-modules.rs) · Notes: [`src/modules/README.md`](src/modules/README.md)

```rust
mod name; // looks for name.rs or name/mod.rs

#[path = "relative/path/to/file.rs"] // or load any file directly
mod name;
```

Everything is **private by default**, use `pub` to expose it.

```rust
use crate::path::to::module;            // from the crate root
use super::something;                   // from the parent module
use self::something;                    // from the current module

use crate::path::*;                     // everything public
use crate::path::{ func1, module };     // pick what you want
use crate::modules::path as banana;     // rename
use crate::path::to::module::call as renamed_function;
```

> This project uses `#[path]` a lot, check `src/classes/basic/mod.rs` to see
> how files like `1-variables-and-mutability.rs` become `class1`.

[Back to top](#learning-rust)

## 16. Vectors

> Lesson file: [`src/classes/basic/16-vectors.rs`](src/classes/basic/16-vectors.rs)

A `Vec<T>` is a growable array.

```rust
let v: Vec<u32> = Vec::new();
let v = vec![1, 2, 3];

for int in &mut v { *int += 10; } // change every item (* = "the value behind the ref")
```

### Reading

```rust
&v[0];              // panics if out of range
v.get(0);           // Option<&T>, safe
v.first();  v.last();
v.last_chunk::<2>(); // Some(&[4, 5]), or None if the vec is too small
```

### Removing (all of them change the original vec)

| Method | What it does |
| --- | --- |
| `pop()` | removes the last, returns `Option<T>` |
| `remove(i)` | removes at index, shifts the rest |
| `swap_remove(i)` | removes at index, puts the last item in its place (faster) |
| `retain(\|x\| ...)` | keeps only what passes (like `filter`, but in place) |
| `drain(0..=2)` | removes a range and gives it back to you |
| `truncate(n)` | keeps only the first `n` |
| `split_off(n)` | like truncate, but returns the cut part |
| `clear()` | removes everything |

### Adding

| Method | What it does |
| --- | --- |
| `push(x)` | adds to the end |
| `insert(i, x)` | adds at index |
| `append(&mut other)` | moves everything from `other` (it ends empty) |
| `extend(&other)` | copies from `other` (it stays the same) |
| `splice(range, items)` | replaces a range, returns the old items |
| `resize(n, value)` | grows (filling with `value`) or shrinks |
| `resize_with(n, \|\| ...)` | same, but the value comes from a closure |

[Back to top](#learning-rust)

## 17. HashMap

> Lesson file: [`src/classes/basic/17-hash-map.rs`](src/classes/basic/17-hash-map.rs)

```rust
use std::collections::HashMap;

let mut scores = HashMap::new();

scores.insert("test", 20);
scores.get("test");          // Some(&20)
scores.contains_key("test"); // true
scores.remove("test");

for (key, value) in scores.iter() {}
for val in scores.values_mut() { *val *= 2 }
```

The **entry API** is the cool part, it handles "if exists, else" for you:

```rust
scores.entry(key).or_insert(0); // returns &mut to the value

// Counter pattern (used a lot in the exercises and threads)
map.entry(word)
    .and_modify(|count| *count += 1)
    .or_insert(1);
```

[Back to top](#learning-rust)

## 18. Generics

> Lesson file: [`src/classes/basic/18-generics.rs`](src/classes/basic/18-generics.rs)

Write once, use with many types.

```rust
fn first_el<T>(arr: &[T]) -> &T { &arr[0] }

// T must be comparable
fn greater<T: PartialOrd>(a: T, b: T) -> T { if a > b { a } else { b } }
```

### Three ways to say "T must implement X"

```rust
fn show<T: Clone + Debug>(arg: &T) {}            // inline
fn show(arg: &(impl Clone + Debug)) {}          // impl shortcut
fn show<T>(arg: &T) where T: Clone + Debug {}   // where (good for long lists)

fn return_cloneable() -> impl Clone { ... }     // return "something that is Clone"
```

### Structs with generics

```rust
struct Point<T> { x: T, y: T }

impl<T: Add<Output = T> + Copy> Point<T> {
    fn sum(&self) -> T { self.x + self.y } // only for types that can be added
}

impl Point<&str> {
    fn concat(&self) -> String { ... }       // only for Point<&str>
}
```

> So `Point { x: 1, y: 9 }.sum()` works, but `.concat()` doesn't even exist for it.

### Const generics (a value as generic)

```rust
struct Array<T, const N: usize> { data: [T; N] }

let my_array = Array::<i32, 5>::new(10); // [10, 10, 10, 10, 10]
```

[Back to top](#learning-rust)

## 19. Traits

> Lesson file: [`src/classes/basic/19-traits.rs`](src/classes/basic/19-traits.rs) · Notes: [`src/handbook/traits.md`](src/handbook/traits.md)

A trait is a **contract** (like an interface).

```rust
trait Describable {
    fn bio(&self);                 // only the contract
    fn describe(&self) {           // with a default implementation
        println!("There is no describe implemented.")
    }
}

impl Describable for Person {
    fn describe(&self) { println!("Hello, I'm {}", self.name); }
}

impl Describable for Car {} // uses the default
```

### Supertraits

"To implement `Test`, you must also be `Debug + PartialEq + PartialOrd`":

```rust
trait Test: Debug + PartialEq + PartialOrd {}
```

### Static vs dynamic dispatch

```rust
fn static_fn<T: Describable>(item: &T) {}   // compiler creates a copy per type, fastest
fn dynamic_fn(item: &dyn Describable) {}    // one function, resolved at runtime (vtable)
```

> Use `dyn` when you need to mix different types in the same place, like
> `Vec<Box<dyn Describable>>`.

### Blanket implementation

Implement a trait for **every** type that implements another one:

```rust
impl<T: Describable> Print for T {}

car.hello(); // works, because Car is Describable
```

[Back to top](#learning-rust)

## 20. Lifetimes

> Lesson file: [`src/classes/basic/20-lifetime.rs`](src/classes/basic/20-lifetime.rs) · Notes: [`src/handbook/lifetime.md`](src/handbook/lifetime.md)

Lifetimes tell the compiler **how long a reference is valid**. You only write
them when the compiler can't figure it out alone, usually when a function takes
2+ references and returns one.

```rust
fn largest<'a>(arg1: &'a str, arg2: &'a str) -> &'a str {
    if arg1 > arg2 { arg1 } else { arg2 }
}
```

`'a` means: "the result lives as long as the **shortest** of the two args".

```rust
let value1 = "testing-1".to_string();
let result: &str;
{
    let value2 = "testing-2".to_string();
    result = largest(&value1, &value2);
    println!("{result}"); // ok
}
// println!("{result}"); // error: value2 is already dead
```

> `'static` = lives for the whole program (string literals like `"hello"` are `&'static str`).

[Back to top](#learning-rust)

---

# Smart Pointers

## 21. Box

> Lesson file: [`src/classes/smart_pointers/box.rs`](src/classes/smart_pointers/box.rs) · Notes: [`src/handbook/smart-pointers/box.md`](src/handbook/smart-pointers/box.md)

`Box<T>` puts the value on the **heap**. Single owner, works like a normal value.

```rust
let mut value = Box::new(5);
*value += 10; // use * to reach the value
```

**When do I need it?**

- Recursive types (`enum List { Node(i32, Box<List>), Empty }`)
- Trait objects (`Vec<Box<dyn Animal>>`)
- Really big values you don't want on the stack

[Back to top](#learning-rust)

## 22. Rc

> Lesson file: [`src/classes/smart_pointers/rc.rs`](src/classes/smart_pointers/rc.rs) · Notes: [`src/handbook/smart-pointers/rc.md`](src/handbook/smart-pointers/rc.md)

`Rc<T>` (Reference Counted) = **many owners** of the same value. The value is
only dropped when the last owner dies.

```rust
use std::rc::Rc;

let var1 = Rc::new(String::from("hello"));
let var2 = Rc::clone(&var1); // doesn't copy the String, just +1 in the counter

Rc::strong_count(&var1); // 2 (doesn't matter which rc you ask, it's all the same!)
drop(var2);              // -1
```

> Read only, and **single thread** only. Need to change it? `Rc<RefCell<T>>`.
> Need threads? `Arc<T>`.

[Back to top](#learning-rust)

## 23. RefCell

> Lesson file: [`src/classes/smart_pointers/ref-cell.rs`](src/classes/smart_pointers/ref-cell.rs) · Notes: [`src/handbook/smart-pointers/ref-cell.md`](src/handbook/smart-pointers/ref-cell.md)

`RefCell<T>` lets you **change a value even when it's not `mut`** (interior
mutability). The borrow rules are checked at **runtime** instead of compile time.

```rust
use std::cell::RefCell;

let value = RefCell::new(5);

*value.borrow_mut() *= 2; // write
*value.borrow();          // read: 10
```

> If you break the rules (two `borrow_mut()` at the same time) it compiles, but **panics**.

The classic combo, many owners that can all change the value:

```rust
let value = Rc::new(RefCell::new(10));

increase_five(Rc::clone(&value));   // *value.borrow_mut() += 5
multiply_by_six(Rc::clone(&value)); // *value.borrow_mut() *= 6

*value.borrow(); // 90
```

[Back to top](#learning-rust)

## 24. Arc

> Lesson file: [`src/classes/smart_pointers/arc.rs`](src/classes/smart_pointers/arc.rs) · Notes: [`src/handbook/smart-pointers/arc.md`](src/handbook/smart-pointers/arc.md)

`Arc<T>` (Atomic Rc) = `Rc`, but **thread safe**. Same API, a little slower.

```rust
use std::sync::{Arc, Mutex};

let pocket = Arc::new(Mutex::new(Pocket { cash: 0 }));

for _ in 0..TOTAL_THREADS {
    let cloned_pocket = Arc::clone(&pocket); // one clone per thread

    thread::spawn(move || {
        let mut pocket = cloned_pocket.lock().unwrap();
        pocket.cash += 100;
    });
}
```

> Like `Rc`, it's read only. To change it across threads, put a `Mutex` or
> `RwLock` inside (more in the threads section).

[Back to top](#learning-rust)

---

# Closures

## 25. Defining a Closure

> Lesson file: [`src/classes/closures/defining-a-closure.rs`](src/classes/closures/defining-a-closure.rs)

A closure is an anonymous function that can **capture variables** around it.

```rust
let my_closure = || 10;
let my_closure = |x, y| { x + y };
let my_closure = |x, y| x + y;   // without brackets (like JS () => )

my_closure(5, 5); // 10
```

Types are inferred, but you can write them: `|x: usize| ...`.

[Back to top](#learning-rust)

## 26. Immutable Reference

> Lesson file: [`src/classes/closures/immutable-reference.rs`](src/classes/closures/immutable-reference.rs)

If the closure only **reads** a variable, it borrows it as `&T` (it's an `Fn`).

```rust
let value = 5;
let my_closure = |x| value + x;
my_closure(5); // 10
```

> While the closure is alive, you can't change `value`, it's borrowed.

[Back to top](#learning-rust)

## 27. Mutable Reference

> Lesson file: [`src/classes/closures/mutable-reference.rs`](src/classes/closures/mutable-reference.rs)

If the closure **changes** a variable, it borrows it as `&mut T` (it's an
`FnMut`), and the closure itself must be `mut`.

```rust
let mut value = 5;
let mut my_closure = |x| { value += x; value };
my_closure(5); // 10
```

[Back to top](#learning-rust)

## 28. Moving Ownership

> Lesson file: [`src/classes/closures/move-ownership.rs`](src/classes/closures/move-ownership.rs)

If the closure **consumes** a variable, it takes the ownership (it's an
`FnOnce`, can only be called **once**).

```rust
let value = String::from("hello");
let my_closure = |x| { let y = value; y + x };

my_closure(" world"); // "hello world"
// my_closure("again"); // error: FnOnce
// value;               // error: moved
```

Use `move` to **force** the closure to own what it captures (you need this with threads!):

```rust
// Copy types: the closure gets its OWN copy
let mut value = 5;
let mut my_closure = move |x| { value += x; value };
my_closure(5); my_closure(5); my_closure(5);

value;           // still 5
my_closure(5);   // 25

// Move types: the original is gone
let arr = vec![1, 2, 3];
let my_closure = move |x: usize| arr[x];
// arr; // error: moved into the closure
```

### Summary

| Trait | Captures as | Can be called |
| --- | --- | --- |
| `Fn` | `&T` (read) | many times |
| `FnMut` | `&mut T` (change) | many times |
| `FnOnce` | `T` (consume) | once |

[Back to top](#learning-rust)

---

# Threads

## 29. Creating Threads

> Lesson file: [`src/classes/threads/creating-threads.rs`](src/classes/threads/creating-threads.rs)

```rust
use std::thread;

let handle = thread::spawn(|| { /* work */ });
handle.join().unwrap(); // wait for it to finish
```

Many threads, the usual pattern:

```rust
let mut handles = Vec::new();

for _ in 0..TOTAL_THREADS {
    handles.push(thread::spawn(thread_closure));
}

for handle in handles {
    handle.join().unwrap();
}
```

With a custom name:

```rust
thread::Builder::new()
    .name("Thread 1".to_string())
    .spawn(thread_closure)
    .unwrap();

thread::current().name(); // Some("Thread 1")
thread::current().id();   // ThreadId(2)
```

> The order the threads run is **not** guaranteed.

[Back to top](#learning-rust)

## 30. Finishing Threads

> Lesson file: [`src/classes/threads/finishing-threads.rs`](src/classes/threads/finishing-threads.rs)

`join()` waits **and** gives you what the thread returned:

```rust
let handle = thread::spawn(|| "Hello World!".to_string());
let value = handle.join().unwrap(); // "Hello World!"
```

Waiting without blocking the main thread:

```rust
while !handle.is_finished() {
    println!("Waiting thread...");
    thread::sleep(Duration::from_millis(50));
}
```

[Back to top](#learning-rust)

## 31. Passing Data to Threads

> Lesson file: [`src/classes/threads/passing-data-to-threads.rs`](src/classes/threads/passing-data-to-threads.rs)

### With `move`

A normal thread can outlive the function, so it **must own** what it uses:

```rust
let copy_var = 5;
let move_var = String::from("hello");

thread::spawn(move || copy_var + 5);         // copy_var still valid after
thread::spawn(move || move_var + " world");  // move_var is gone
```

### With `thread::scope` (borrowing!)

Scoped threads are guaranteed to end before the scope ends, so they can
**borrow** normally, no `move` needed. And they're joined automatically.

```rust
let move_var = vec![1, 2, 3];

let total = thread::scope(|scope| {
    let handle = scope.spawn(|| move_var.iter().sum::<i32>()); // just borrowing
    handle.join().unwrap()
});
```

> Named + scoped: `thread::Builder::new().name(..).spawn_scoped(scope, || ...)`.

[Back to top](#learning-rust)

## 32. Channels

> Lesson file: [`src/classes/threads/channels.rs`](src/classes/threads/channels.rs)

Channels send messages between threads. `mpsc` = **multiple producers, single consumer**.

```rust
use std::sync::mpsc;

let (sender, receiver) = mpsc::channel::<String>();

sender.send("Hello".to_string()).unwrap();

receiver.recv();                                   // blocks until a message arrives
receiver.try_recv();                               // doesn't block: Err(Empty) if nothing
receiver.recv_timeout(Duration::from_millis(500)); // waits at most 500ms: Err(Timeout)
```

Iterating over the receiver runs **until every sender is dropped**:

```rust
for message in receiver {
    println!("Message from receiver: {message}")
}
```

Many senders, just clone it:

```rust
for _ in 0..TOTAL_THREADS {
    let sender_clone = sender.clone();
    thread::spawn(move || sender_clone.send(payload).unwrap());
}

drop(sender); // IMPORTANT: drop the original, or the receiver loop never ends
```

[Back to top](#learning-rust)

## 33. Mutex

> Lesson file: [`src/classes/threads/mutex.rs`](src/classes/threads/mutex.rs)

A `Mutex` lets **only one thread at a time** touch the value.

```rust
use std::sync::Mutex;

let mutex = Mutex::new(String::from("hello"));

{
    let mut guard = mutex.lock().unwrap(); // locks
    guard.push_str(" world!");
} // unlocks automatically here, at the end of the scope!
```

> Keep the guard scope small. While you hold it, every other thread waits.

### Poisoned mutex

If a thread **panics while holding the lock**, the mutex becomes "poisoned" and
`lock()` returns `Err`.

```rust
// Get the value anyway
let amount = mutex.lock().unwrap_or_else(|poisoned| poisoned.into_inner());

// Or clean it and keep going
if mutex.lock().is_err() {
    mutex.clear_poison();
}
```

[Back to top](#learning-rust)

## 34. Arc with Mutex

> Lesson file: [`src/classes/threads/arc-with-mutex.rs`](src/classes/threads/arc-with-mutex.rs)

The combo you'll use the most: `Arc` to **share** + `Mutex` to **change**.

```rust
let total = Arc::new(Mutex::new(0));

for _ in 0..TOTAL_THREADS {
    let total_clone = Arc::clone(&total);

    thread::spawn(move || {
        *total_clone.lock().unwrap() += value;
    });
}
```

This lesson also mixes it with a channel: workers update the shared state and
send their thread id, and a receiver thread builds a `HashMap` with how much
each thread generated.

[Back to top](#learning-rust)

## 35. Barrier

> Lesson file: [`src/classes/threads/barrier.rs`](src/classes/threads/barrier.rs)

A `Barrier` makes threads **wait for each other** at a point. Nobody passes
until all of them arrive.

```rust
use std::sync::{Arc, Barrier};

let barrier = Arc::new(Barrier::new(TOTAL_THREADS)); // how many to wait for

// inside each thread
let info = barrier.wait(); // blocks until everyone is here

if info.is_leader() {
    // exactly ONE thread gets here, good for the final computation
}
```

[Back to top](#learning-rust)

## 36. RwLock

> Lesson file: [`src/classes/threads/rw_lock.rs`](src/classes/threads/rw_lock.rs)

Like a `Mutex`, but smarter: **many readers at the same time**, or **one writer**.
Great for things that are read a lot and changed rarely (like a config).

```rust
use std::sync::{Arc, RwLock};

let config = Arc::new(RwLock::new(config));

let rw_config = config.read().unwrap();      // many threads can read together
let mut rw_config = config.write().unwrap(); // exclusive, waits for all readers
rw_config.volume = 50;
```

> Same rules as borrowing (`&T` vs `&mut T`), but at runtime and across threads.

[Back to top](#learning-rust)

## 37. Condvar

> Lesson file: [`src/classes/threads/condvar.rs`](src/classes/threads/condvar.rs)

A `Condvar` (condition variable) lets a thread **sleep until someone tells it
something changed**, instead of checking in a loop all the time. It always
works together with a `Mutex`.

Classic producer/consumer:

```rust
let condvar = Arc::new(Condvar::new());
let queue = Arc::new(Mutex::new(Vec::new()));

// Producer
queue.lock().unwrap().push(value);
condvar.notify_all(); // or notify_one()

// Consumer: sleeps while the queue is empty (or until 3s pass)
let (mut guard, timeout) = condvar
    .wait_timeout_while(queue.lock().unwrap(), Duration::from_secs(3), |q| q.is_empty())
    .unwrap();

if !timeout.timed_out() {
    let value = guard.pop().unwrap();
}
```

> `wait` / `wait_while` exist too, without the timeout.

[Back to top](#learning-rust)

---

# Extras

## Exercises

> Folder: [`src/exercises/`](src/exercises/)

Small programs to practice. They run when `CURRENT_CLASS` doesn't match any
class, and you pick one with `CURRENT_EXERCISE` in [`src/exercises/index.rs`](src/exercises/index.rs).

| Exercise | What it practices |
| --- | --- |
| [`factorial`](src/exercises/factorial.rs) | `while`, `for`, `.product()`, `.fold()`, recursion, `match` |
| [`prime_numbers`](src/exercises/prime_numbers.rs) | iterators (`any`, `all`, `fold`, `filter_map`), sieve of Eratosthenes |
| [`catch_typed_words`](src/exercises/catch_typed_words.rs) | reading input with `io::stdin()`, `split_whitespace`, vectors |
| [`count_words`](src/exercises/count_words.rs) | reading a file with `BufReader`, `HashMap` entry API, sorting |
| [`guess_the_number`](src/exercises/guess_the_number.rs) | `rand`, parsing with `.parse()`, `Result` with `match`, `loop` |

Reading input, the pattern:

```rust
let mut input = String::new();
io::stdin().read_line(&mut input).expect("Something went wrong.");

let value: Result<i32, _> = input.trim().parse();
```

[Back to top](#learning-rust)

## Which one do I use?

A cheat sheet for when I forget everything again 😅

| I need to... | Use |
| --- | --- |
| Read a value without taking it | `&T` |
| Change a value without taking it | `&mut T` |
| Store something on the heap / recursive type / `dyn Trait` | `Box<T>` |
| Many owners, single thread | `Rc<T>` |
| Many owners that can change it, single thread | `Rc<RefCell<T>>` |
| Many owners, many threads | `Arc<T>` |
| Change it across threads | `Arc<Mutex<T>>` |
| Change it across threads, but it's read way more than written | `Arc<RwLock<T>>` |
| Send data from one thread to another | `mpsc::channel` |
| Make threads wait for each other | `Barrier` |
| Make a thread sleep until something happens | `Condvar` + `Mutex` |
| Borrow local data inside threads | `thread::scope` |

[Back to top](#learning-rust)

## How to run

Pick the lesson by changing `CURRENT_CLASS` in [`src/main.rs`](src/main.rs):

```rust
const CURRENT_CLASS: u8 = 37;
```

Then run:

```bash
cargo run
```

Any number that isn't a class (like `0`) runs the exercises instead.

> Linux needs a C linker (`cc`) to build the dependencies. If you get
> `linker 'cc' not found`, install it with `sudo apt install build-essential`.

[Back to top](#learning-rust)
