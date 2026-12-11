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

}