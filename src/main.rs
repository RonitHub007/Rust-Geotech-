fn main() {
    // let multiplier = 10;
    // let closure = |x: i32| x * multiplier;
    // let result = closure(4);
    // // Closurres that borrows variable from environment are Fn closures
    // println!("{:?}", result);

    let mut multiplier = 10;
    let mut closure = | x: i32| {
        multiplier += 1;
        x * multiplier
    };
    let result = closure(4);
    println!("{:?}", result);
    println!("Value of multiplier: {:?}", multiplier);
}


