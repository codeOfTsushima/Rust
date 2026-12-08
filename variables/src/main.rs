fn main() {
    //variables are immutable by default so use mut keyword
    let x = 5;
    println!("The value of x is {}", x);

    //The first x is shadowed by the second x

    let x = "Six";
    println!("The updated value of x is {}",x);
    //const varibales aren't mutable
    const SUBSCRIBER_COUNT: u32 = 32_4343;
    println!("Constant variable {}", SUBSCRIBER_COUNT);

}
