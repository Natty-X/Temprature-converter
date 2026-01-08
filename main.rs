// A program that converts celsius to farenhieth and farenhiet back to celsius


fn celsius_to_farenhiet(c: f64) -> f64{
    let celsius = c * 1.8;
    celsius + 32.0
 }

fn farenhiet_to_celsius(f: f64) -> f64{
    let farenhiet = f - 32.0;
    farenhiet * 5.0/9.0
}


fn main() {
    let celsius = celsius_to_farenhiet(34.0);
    let farenhiet = farenhiet_to_celsius(67.0);

    println!("The values of the conversion is  \n> {}\n\n> {} ", celsius, farenhiet);
}
