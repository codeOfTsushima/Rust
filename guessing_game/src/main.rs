// Bring in the standard input/output library so we can read what the user types
use std::io;
//Add random number dependency in cargo.toml for rand function
use rand::RngExt;
//standard library template that is used to compare 
use std::cmp::Ordering; 

use colored::*;

// Every Rust program starts running from main()
fn main() {

    println!("Guess the number");
    let secret_number = rand::rng().random_range(1..=100);

    println!("The secret number is {}", secret_number);

    loop{

    
         
    println!("Please input your guess");

    // Make a mutable (changeable) empty String to hold whatever the user types
    let mut guess = String::new();

    // Grab standard input, read a full line into `guess` (passing a mutable
    // reference `&mut` so it can actually modify it), and crash with a clear
    // message if reading fails for some reason
    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");

    //Used to compare string to i32, trim and parse the variable
    let guess = guess.trim().parse::<i32>().expect("Please type a number!");  
    
    println!("You guessed: {}", guess);

    match guess.cmp(&secret_number){
        Ordering::Less => println!("{}","Too low".red()),
        Ordering::Greater => println!("{}","Too high".red()),
        
        Ordering::Equal => {println!("{}","You win".green());
        break;
    },
}

}
}