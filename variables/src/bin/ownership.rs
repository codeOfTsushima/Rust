//---Ownership rules-----
//1. Each value in rust has a variable that's called it's owner.
//2. There can only be one owner at a time. 
//3. When the owner goes out of scope, the value will be dropped.

fn main(){
    let s = "Hello";

}//s is not valid from here, because it is out of scope