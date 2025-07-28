#[derive(Debug)]
enum Status {
    ACTIVE,
    WAITING,
    FINISHED,
}

#[derive(Debug)]
enum Value {
    Number(i32),
    Text(String)
}

#[derive(Debug)]
enum Fields {
    AGE,
    NICKNAME,
}

enum Event {
    Update{ entity: String, field: Fields, value: Value },
    Ping,
    Delete(String, i32)
}

impl Event {
    fn send(&self) {
        fn get_message(arg1: &Fields, arg2: &String, arg3: &str, arg4: &String) -> String {
            format!("[UPDATE EVENT]: The field '{:?}' of entity {:?} was updated with (type: {:?}, value: {:?})", arg1, arg2, arg3, arg4)
        }

        match &self {
            Event::Update { entity, field, value } => {

                match value {
                    Value::Number(number) => {
                        let message = get_message( field,entity, "number", &number.to_string());
                        println!("{}", message)
                    }

                    Value::Text(text) => {
                        let message = get_message(field, entity, "text", text);

                        println!("{}", message)
                    }
                }
            }

            Event::Ping => {
                println!("[PING EVENT]: ping send successfully")
            }

            Event::Delete (entity, id) => {
                println!("[DELETE EVENT]: The entity '{}' with id '{}' was deleted successfully'", entity, id)
            }
        }
    }
}

pub fn exec() {
    let status = Status::ACTIVE;
    println!("The value of state: {:?}", status);

    let status = Status::WAITING;
    println!("The value of state: {:?}", status);

    let status = Status::FINISHED;
    println!("The value of state: {:?}", status);

    let event = Event::Update { entity: String::from("person"), field: Fields::AGE, value: Value::Number(12) };
    event.send();

    
    let event = Event::Update { entity: String::from("person"), field: Fields::NICKNAME, value: Value::Text(String::from("johnjoe")) };
    event.send();

    let event = Event::Ping;
    event.send();

    let event = Event::Delete (String::from("person"), 123);
    event.send();
}   

