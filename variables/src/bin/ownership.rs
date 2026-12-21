//---Ownership rules-----
//1. Each value in rust has a variable that's called it's owner.
//2. There can only be one owner at a time. 
//3. When the owner goes out of scope, the value will be dropped.

fn main() {
    let x = 10;
    let y = 20;

    let result = x + y;

    println!("{}", result);
//The integer value is known therefore it's in the stack rather than in heap memory


//Now consider a string

    let name = String::from("Parthip");

    println!("{}", name);

//A String contains three important pieces of information:
// - Pointer: points to the string data on the heap.
// - Length: number of bytes currently used.
// - Capacity: amount of heap memory allocated.
// The actual string data is stored on the heap, while the String structure itself is stored on the stack.


//String type and memory allocation

//String vs &str


    let name = String::from("Parthip");
    let university = "Parul University";

    println!("{}", name);
    println!("{}", university);
//- String: An owned, growable string allocated on the heap.
// - &str: A string slice, which is a reference to string data. It does not own that data.

}