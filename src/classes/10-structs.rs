#[derive(Default)]
struct User {
    name: String,
    email: String,
    age: Option<u32>,
    nickname: Option<String>,
}

#[derive(Default)]
struct Person {
    age: Option<u8>
}

impl Person {
    fn create_person(age: u8) -> Self {
        Self {
            age: Some(age)
        }
    }

    fn is_legal_age(&self) -> bool {
        self.age.unwrap_or_default() >= 18
    }

    fn update_age(&mut self, new_age: u8) {
        self.age = Some(new_age)
    }
}

#[derive(Debug)]
struct RGB(u32, u32, u32);

#[derive(Debug)]
struct Points(u32, u32, u32);

#[derive(Debug)]
struct Empty;

pub fn exec() {
    let user = User {
        name: String::from("John Joe"),
        email: String::from("example@email.com"),
        age: None,
        nickname: None,
    };

    println!("name: {}, email: {}, nickname: {:?}, age: {:?}", user.name, user.email, user.nickname, user.age);

    let user = User {
        name: String::from("John Joe"),
        email: String::from("example@email.com"),
        ..Default::default()
    };

    println!("name: {}, email: {}, nickname: {:?}, age: {:?}", user.name, user.email, user.nickname, user.age);

    let user = User {
        name: String::from("John Joe"),
        email: String::from("example@email.com"),
        age: Some(23),
        ..Default::default()
    };

    println!("name: {}, email: {}, nickname: {:?}, age: {:?}", user.name, user.email, user.nickname, user.age);

    let mut user1 = User {
        name: String::from("John Joe"),
        email: String::from("example@email.com"),
        age: Some(23),
        nickname: Some(String::from("nickname")),
    };

    let _user2 = User {
        name: String::from("John Joe"),
        ..user1
    };

    let user3 = User {
        email: String::from("johnjoe@email.com"),
         nickname: Some(String::from("johnjoe")),
        ..user1
    };

    user1 = User {
        ..user3
    };

    println!("name: {}, email: {}, nickname: {:?}, age: {:?}", user1.name, user1.email, user1.nickname, user1.age);


    let rgb = RGB(1, 2, 3);
    let points = Points(1, 2, 3);

    // let color: RGB = points; // throw and error.

    println!("tuple struct RGB: {} {} {}", rgb.0, rgb.1, rgb.2);
    println!("tuple struct Points: {} {} {}", points.0, points.1, points.2);

    let empty = Empty;

    println!("The value of empty is: {:?}", empty);



    let mut person1 = Person {
        ..Default::default()
    };

    let mut person2 = Person {
        age: Some(2),
    };

    let mut person3 = Person {
        age: Some(19)
    };

    println!("\nIs in legal age?\n");
    println!("Person 1: {}", person1.is_legal_age());
    println!("Person 2: {}", person2.is_legal_age());
    println!("Person 3: {}", person3.is_legal_age());


    person1.update_age(20);
    person2.update_age(18);
    person3.update_age(16);

    println!("\nIs in legal age?\n");

    println!("Person 1: {}", person1.is_legal_age());
    println!("Person 2: {}", person2.is_legal_age());
    println!("Person 3: {}", person3.is_legal_age());

    let mut person = Person::create_person(20);

    let is_legal_age = Person::is_legal_age(&person);
    println!("\nPerson is in legal age: {}", is_legal_age);

    Person::update_age(&mut person, 2);

    let is_legal_age = Person::is_legal_age(&person);
    println!("Person is in legal age: {}", is_legal_age);
}