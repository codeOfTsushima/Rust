// Bring in the standard input/output library so we can read what the user types
use std::io;

// Every Rust program starts running from main()
fn main() {

    println!("Guess the number");

    println!("Please input your guess");

    // Make a mutable (changeable) empty String to hold whatever the user types
    let mut guess = String::new();

    // Grab standard input, read a full line into `guess` (passing a mutable
    // reference `&mut` so it can actually modify it), and crash with a clear
    // message if reading fails for some reason
    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");

    // Print the guess back out (`{}` acts as a placeholder for `guess`)
    println!("You guessed: {}", guess);
}