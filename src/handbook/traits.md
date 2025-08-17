# Rust Traits - Concepts and Examples

<br/>

## 1. **Defining Traits**
A trait defines a **contract** that types can implement.

```rust
trait Describable {
    fn describe(&self);
}

struct Person {
    name: String
}

impl Describable for Person {
    fn describe(&self) {
        println!("Hello, I'm {}", self.name);
    }
}
```

## 2. **Default Methods**

Traits can provide **default implementations** that types can override.

```rust
trait Describable {
    fn describe(&self) {
        println!("No description available.");
    }
}

struct Car {}

impl Describable for Car {} // uses default describe()
```

## 3. **Static Dispatch**

Generics with trait bounds: the compiler **generates a specialized function** for each concrete type.

```rust
fn print_static<T: Describable>(item: &T) {
    item.describe();
}

let car = Car {};
let person = Person { name: "Alice".to_string() };

print_static(&car);    // specialized for Car
print_static(&person); // specialized for Person
```

**Pros:** maximum performance, inlined calls
**Cons:** type must be known at compile time

## 4. **Dynamic Dispatch**

Trait objects (`&dyn Trait` or `Box<dyn Trait>`): uses a **fat pointer + vtable** for runtime method resolution.

```rust
fn print_dynamic(item: &dyn Describable) {
    item.describe();
}

let items: Vec<Box<dyn Describable>> = vec![Box::new(car), Box::new(person)];

for item in items {
    print_dynamic(&*item);
}
```

**Pros:** flexible, allows heterogeneous collections
**Cons:** small runtime cost, no inlining

## 5. **Trait Bounds / Supertraits**

Traits can **require other traits** to be implemented.

```rust
use std::fmt::Debug;

trait Test: Debug + PartialEq + PartialOrd {
    fn test(&self) -> String {
        String::new()
    }
}

#[derive(Debug, PartialEq, PartialOrd)]
struct MyStruct { field: String }

impl Test for MyStruct {}
```

## 6. **Blanket Implementations**

Implement a trait for **all types that satisfy another trait**.

```rust
trait Print {
    fn hello(&self) {
        println!("Hello!");
    }
}

impl<T: Describable> Print for T {}

let car = Car {};
car.hello(); // works because Car implements Describable
```

## 7. **Object Safety**

Not every trait can be turned into a **trait object** (`&dyn Trait` or `Box<dyn Trait`).
A trait is **object safe** if the compiler can safely generate a vtable for it.

### Rules for Object Safety

1. Methods **cannot return `Self`**
   - Because at runtime, the concrete type is unknown.
2. Methods **cannot be generic**
   - Because a vtable must be fixed, and generics require code generation at compile time.

### ✅ Object Safe Trait
```rust
trait Describable {
    fn describe(&self);
}

fn call_describe(x: &dyn Describable) {
    x.describe();
}
```

This works because `describe()` does not return `Self` and has no generics.

### ❌ Not Object Safe Trait

```rust
trait Bad {
    fn clone_self(&self) -> Self; // returns Self      → not object safe
    fn some<T>(&self, arg: T);    // Uses generic type → not object safe
}

struct Foo;

impl Bad for Foo {
    fn clone_self(&self) -> Self {
        Foo
    }
}

fn main() {
    let foo = Foo;
    // let obj: &dyn Bad = &foo; // ERROR: Bad is not object safe
}
```
👉 **Summary:**

* **Object safe traits** → can be used with dynamic dispatch (`&dyn Trait`).
* **Non-object safe traits** → can only be used with static dispatch (`T: Trait`).

## 8. **Overriding Default Methods**

A type can override the default method provided by a trait.

```rust
impl Describable for Person {
    fn describe(&self) {
        println!("Hello, I'm {}", self.name);
    }
}
```

## Summary Table

| Concept                    | When to Use                                      | Example                              |
| -------------------------- | ------------------------------------------------ | ------------------------------------ |
| Default Methods            | Provide common behavior                          | `fn describe(&self) {}`              |
| Static Dispatch            | Max performance, known type at compile time      | `fn foo<T: Trait>(x: &T)`            |
| Dynamic Dispatch           | Heterogeneous types, runtime flexibility         | `fn foo(x: &dyn Trait)`              |
| Trait Bounds / Supertraits | Restrict which types can implement a trait       | `trait Test: Debug + PartialEq`      |
| Blanket Implementation     | Implement trait for all types with another trait | `impl<T: Describable> Print for T`   |
| Object Safety              | Required for trait objects                       | Avoid `fn clone_self(&self) -> Self` |
