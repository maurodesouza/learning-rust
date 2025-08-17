use std::fmt::{Debug};

trait Descrirable {
    // Or Define only the contract
    // fn bio(&self) -> ()

    // Define a default function

    fn describe(&self) -> () {
        println!("There is no describe implemented.")
    }
}

struct Person {
    name: String
}

struct Car {}

impl Descrirable for Person {
    fn describe(&self) -> () {
         println!("Hello, I'm {}", self.name);
    }
}

impl Descrirable for Car {}

// =========================================================================

// Who implements the Test trait, need to be Debug + PartialEq + PartialOrd

trait Test: Debug + PartialEq + PartialOrd {
    fn test(&self) -> String {
        String::new()
    }
}

#[derive(Debug, PartialEq, PartialOrd)]
struct MyStruct {
    field: String
}

impl Test for MyStruct {}

// Trait Bounds VS Trait Objects

// Static dispatch
fn _function_with_trait_bounds<T: Descrirable>(item: &T) {
    item.describe();
}

/**
 * For each concrete type used, the compiler generates a specialized copy of the function.
 * Example:
 * print_static(&car);    // specialized function for Car
 * print_static(&person); // specialized function for Person
 *
 * Benefit: maximum performance (direct call, no indirection).
 * Limitation: the type must be known at compile time.
 */

// Dynamic dispatch
fn _function_with_trait_object(item: &dyn Descrirable) {
    item.describe();
}
/**
 * Only one function is generated, but each concrete type has its own vtable (method table) created at compile time.
 * The function uses the fat pointer to call the correct method at runtime.
 *
 * Benefit: flexible, allows mixing different types implementing the trait in the same structure.
 * Limitation: slight runtime cost due to indirection and no inlining.
 */

// Blanket implementations

trait Print {
    fn hello(&self) -> () {
        println!("Hello!!")
    }
}

impl <T: Descrirable> Print for T {}

pub fn exec() {
    let car = Car {};
    let person = Person { name: "John Jones".to_string() };

    car.describe();
    person.describe();

    let test = MyStruct { field: "any".to_string() };

    test.test();

    car.hello();
    person.hello();
}
