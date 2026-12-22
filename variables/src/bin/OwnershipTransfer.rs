fn main(){
    let s1 = String::from("Parthip");

    let s2 = s1;

    println!("{}", s2);
    //if needed to use the same variable to remain usable, use .clone()

    let s3 = String::from ("NewString");

    let s4 = s3.clone();

    println!("{}",s3);
    println!("{}",s4);
    //Now the double error doesn't show


    //Copy vs Move

    let x = 10;

    let y = x;

    println!("x: {}", x);
    println!("y: {}", y);

    
}
