fn main() {
    let bob;
    bob = Student {
        name: None,
        age: 16,
        grades: vec![],
    };
    //bob.greet();
    //Student::greet(&bob);

    //let result  = MyResult::Success(String:: from("Alice"));
    let result = MyResult::Failure(12);
    match result {
        MyResult::Success(name) => println!("Hello, {name}!"),
        MyResult::Failure(code) => println!("Exited with status {code}."),
    }

    match bob.name {
        Some(name) => println!("Hey {name}!"),
        None => println!("..."),
    }

    let port: Option<u32> = Some(123);
    println!(
        "Hosting on port {}...",
        port.unwrap_or_else(|| {
            println!("Getting port number...");
            8080
        })
    );

    //println!("Hey {}!", bob.name.expect("People should have names."));
}

struct Student {
    name: Option<String>,
    age: u32,
    grades: Vec<u32>,
}

struct Vec3<T>(T, T, T);

impl Student {
    fn greet(&self) {
        //println!("Hello! I'm {}.", self.name);
    }
}

enum MyResult {
    Success(String),
    Failure(u32),
}
