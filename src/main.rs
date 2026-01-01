use std::io;
fn main() {
    // Self Check Milestone 1
    // println!("Enter a Number of Which you want to calculate the Farenhite equivalent");
    // let mut celsius: String = String::new();
    // io::stdin().read_line(&mut celsius).expect("Failed to load readline");
    // let celsius: f64= celsius.trim().parse().expect("NaN");

    // let farenhite: f64 = (celsius * 9.0)/5.0 + 32.0;
    // println!("The farenhite teamperature of {celsius}C is {farenhite}F");


    // Self Check Milestone 2 calculator
    // println!("Welcome to our calculator game");
    // println!("Type How many times you want to play this agme");

    // let mut times : String = String::new();
    // io::stdin().read_line(&mut times).expect("Failed to load readline");
    // let times: i8= times.trim().parse().expect("NaN");
    // let mut index : i8 = 0;

    // while index < times {
    //     let mut op: String = String::new();
    //     println!("Enter amongst Sum, Division, Multiplication, Substraction");
    //     println!("Type 1 for Sum");
    //     println!("Type 2 for Substraction");
    //     println!("Type 3 for Multiplication");
    //     println!("Type 4 for Division");

    //     io::stdin().read_line(&mut op).expect("Failed to load readline");
    //     let op: i8 = op.trim().parse().expect("NaN");
    //     println!("Now Type two Numbers");

    //     let mut num1 : String = String::new();
    //     io::stdin().read_line(&mut num1).expect("Failed to load readline");
    //     let num1: f64= num1.trim().parse().expect("NaN");

    //     let mut num2 : String = String::new();
    //     io::stdin().read_line(&mut num2).expect("Failed to load readline");
    //     let num2: f64= num2.trim().parse().expect("NaN");
    //     if op == 1 {
    //         let result : f64 = num1 + num2;
    //         println!("The answer is {result}");
    //     }
        
    //     else if op == 2 {
    //         let result : f64 = num1 - num2;
    //         println!("The answer is {result}");
    //     }
        
    //     else if op == 3 {
    //         let result : f64 = num1 * num2;
    //         println!("The answer is {result}");
    //     }
    //     else if op == 4{
    //         let result : f64 = num1 / num2;
    //         let remainder : f64 = num1 % num2;
    //         println!("The answer is {result} & remainder is {remainder}");
    //     } 
    //     else {
    //         println!("operand does not match");
    //         break;
    //     }
    //     index = index + 1;
    // }

    // Self Check Milestone 3
    println!("Welcome to the game of fibanocci");
    println!("Enter a number till which you want us to say the fibanocci series");
    let mut time : String = String::new();
    io::stdin().read_line(&mut time).expect("Failed to load readline");
    let time: usize = time.trim().parse().expect("NaN");
    
    let mut idx: usize = 2;

    if time == 1 {
        println!("0");
    } else if time == 2 {
        println!("0 1");
    }else {
        println!("0");
        println!("1");
    }

    let mut last = 1;
    let mut last_to_last = 0;

    while idx < time {
        let element = last + last_to_last;
        last_to_last = last;
        last = element;
        println!("{element}");
        idx = idx + 1;
    }
}

// Chapter 1: 

/*
Rust is a ahead of compiled language which means if a compiled program is given to someone they can run it without even installing Rust
This file is in the TOML (Tom’s Obvious, Minimal Language) format, which is Cargo’s configuration format.[cargo init]
In Rust, packages of code are referred to as crates.
*/
