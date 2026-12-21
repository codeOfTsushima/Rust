//---Ownership rules-----
//1. Each value in rust has a variable that's called it's owner.
//2. There can only be one owner at a time. 
//3. When the owner goes out of scope, the value will be dropped.

fn main() {
    let x = 10;
    let y = 20;

    let result = x + y;

    println!("{}", result);
}//The integer value is known therefore it's in the stack rather than in heap memory
