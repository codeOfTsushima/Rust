fn main(){
    // let number  = 5;

    // if number<10{
    //     println!("First condition was true");
    // }else if  number < 22{
    //     println!("Second condition was true")
    // }else {
    //     println!("Condtion was false")
    // }

//Loop function
let mut counter = 0;
let result = loop{
    counter += 1;

    if counter ==10{
        break counter;
    }

};
println!("The result is {}", result);

//While loop
let mut countdown = 5;

    while countdown > 0 {
        println!("{countdown}...");
        countdown -= 1;
    }

    println!("Liftoff!");
//For loop

    for n in 1..5 {//1..5 -> 1 to 5
        print!("{n} ");
    }
    println!();

    for n in 1..=5 {
        print!("{n} ");
    }
    println!();
 

    //iter

    let a = [10,20,30,40];

    for element in a.iter(){
        println!("The value is: {}", element);
    }
}

