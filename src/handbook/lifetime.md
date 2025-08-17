# Rust Lifetimes Cheat Sheet

## 1. **Named Lifetimes**
- Any name starting with `'` (e.g., `'a`, `'b`, `'foo`).
- Used to express how long references are valid and how they relate.

```rust
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}
````

## 2. **`'static` Lifetime**

* Special: reference lives for the **entire duration of the program**.
* Common examples:

  * String literals (`&'static str`).
  * Global constants.
  * Data intentionally leaked to live forever.

```rust
let s: &'static str = "I live forever!";
```

## 3. **Lifetime Elision (implicit lifetimes)**

Rust applies automatic rules so you don’t need to write `'a` everywhere.

Rules:

1. Each reference parameter gets its own lifetime.
2. If there is **only one reference parameter**, the return inherits it.
3. If there are multiple reference parameters, but one is `&self` or `&mut self`, the return inherits from `self`.

Example:

```rust
fn foo(x: &str) -> &str { x }
// Under the hood → fn foo<'a>(x: &'a str) -> &'a str
```

## 4. **Higher-Rank Trait Bounds (HRTB)**

* `for<'a>` means the function/closure works for **any lifetime `'a`**.
* Useful for functions, closures, and traits like `Fn`.

```rust
fn apply<F>(f: F)
where
    F: for<'a> Fn(&'a str),
{
    f("hello");
}
```

# ✅ Summary Table

| Lifetime kind    | Meaning/Usage                                        | Example                       |
| ---------------- | ---------------------------------------------------- | ----------------------------- |
| Named (`'a`)     | User-defined, connects lifetimes of refs/returns     | `fn foo<'a>(x: &'a str)`      |
| `'static`        | Valid for the whole program                          | `let s: &'static str = "hi";` |
| Elision          | Compiler infers lifetimes automatically              | `fn foo(x: &str) -> &str`     |
| HRTB (`for<'a>`) | Works for *any* lifetime, not tied to a specific one | `F: for<'a> Fn(&'a str)`      |
