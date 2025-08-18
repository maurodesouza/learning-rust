# Rust Box - Concepts and Examples

<br/>

## 1. **What is a Box?**

`Box<T>` is a **smart pointer** that stores a value of type `T` on the **heap** instead of the stack. The stack stores only a fixed-size pointer to the heap value.

```rust
let x = Box::new(5); // 5 is stored in the heap
```

## 2. **Heap Allocation**

Use `Box` when you want explicit heap allocation.

* Useful for **large values** or when you want to **avoid copying**.

```rust
let large_array = Box::new([0u8; 1024 * 1024]); // 1MB array on the heap
```

## 3. **Recursive Types**

Rust requires types to have a **known size at compile time**.
A recursive type like a linked list or tree would have infinite size without `Box`.

```rust
enum List {
    Node(i32, Box<List>),
    Empty,
}
```

`Box` ensures the enum has a fixed size (just a pointer).

## 4. **Trait Objects**

When you want **polymorphism at runtime** (`dyn Trait`), `Box` provides a fixed-size pointer, and a vtable handles dynamic dispatch.

```rust
trait Animal {
    fn speak(&self);
}

struct Cat;
impl Animal for Cat {
    fn speak(&self) { println!("Meow"); }
}

struct Dog;
impl Animal for Dog {
    fn speak(&self) { println!("Woof"); }
}

let animals: Vec<Box<dyn Animal>> = vec![Box::new(Cat), Box::new(Dog)];

for animal in animals {
    animal.speak(); // dynamically calls correct method
}
```

## 5. **Comparison: Box vs Collections**

* `Vec`, `HashMap`, and `String` already manage heap allocation internally.
* You need `Box` mainly for:

  1. **User-defined recursive types** (trees, linked lists)
  2. **Trait objects** for heterogeneous collections
  3. **Explicit heap allocation** for very large structs

```rust
struct Huge {
    data: [u8; 10_000_000],
}

let h = Box::new(Huge { data: [0; 10_000_000] }); // large value on heap
```

## 6. **Summary Table**

| Concept                | When to Use                               | Example                                     |
| ---------------------- | ----------------------------------------- | ------------------------------------------- |
| Heap Allocation        | Store large or non-copyable values        | `Box::new([0; 1024*1024])`                  |
| Recursive Types        | Create self-referential structures        | `enum List { Node(i32, Box<List>), Empty }` |
| Trait Objects          | Runtime polymorphism, heterogeneous types | `Box<dyn Animal>`                           |
| Explicit Large Structs | Avoid stack overflow                      | `Box::new(Huge { data: [...] })`            |

<br/>

`Box` is essentially a **tool for heap storage** and **type-size flexibility**, used whenever stack allocation is insufficient or type information is unknown at compile time.
