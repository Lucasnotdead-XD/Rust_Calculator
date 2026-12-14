use std::io;

fn main() {
    let mut x = String::new();
    let mut y = String::new();

    println!("Enter your first number: ");
    io::stdin().read_line(&mut x).expect("Failed to read line");
    let x: f32 = x.trim().parse().expect("Invaid input");

    println!("Enter your second number:");
    io::stdin().read_line(&mut y).expect("Failed to read line");
    let y: f32 = y.trim().parse().expect("Invalid input");

    println!("Enter your operator ( * / + - )");
    let mut operation = String::new();
    io::stdin()
        .read_line(&mut operation)
        .expect("Failed to read");
    let operation = operation.trim();

    let mut result: f32 = 0.0;

    if operation == "*" {
        result = x * y;
    } else if operation == "+" {
        result = x + y;
    } else if operation == "-" {
        result = x - y;
    } else if operation == "/" {
        if y == 0.0 {
            println!("Can't divide by zero");
        } else {
            result = x / y;
        }
    } else {
        println!("Invalid operator")
    }

    println!("The result of {} and {} is {}", x, y, result)
}
