// A program that converts celsius to farenhieth and farenhiet back to celsius
use std::io;

fn read_input() -> f64{
    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("invalid input");

    let number = input
        .trim()
        .parse()
        .expect("invalid input");

    number
        
}

fn celsius_to_farenhiet(c: f64) -> f64{
    let celsius = c * 1.8;
    celsius + 32.0
 }

fn farenhiet_to_celsius(f: f64) -> f64{
    let farenhiet = f - 32.0;
    farenhiet * 5.0/9.0
}


fn main() {
    let input = read_input();
    let celsius = celsius_to_farenhiet(input);
    let farenhiet = farenhiet_to_celsius(input);

    println!("The values of the conversion is  \n> {}\n\n> {} ", celsius, farenhiet);
}
