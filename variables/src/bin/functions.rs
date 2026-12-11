fn main(){
my_function(11, 33);
}
fn my_function(x: i32, y: i32) -> i32{//Spevify the return type of the sum here it is i32 ie; integer
    println!("The value of x is {}",x);
    println!("The value of y is {}",y);
    let sum = x+y;
    println!("{}",sum);
    sum
    }
