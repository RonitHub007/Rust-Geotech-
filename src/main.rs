use std::io;
use std::cmp::Ordering;
use rand::Rng;

fn main() {
    println!("Guess the number!");

    let secret_number = rand::rng().random_range(1..=100);

    println!("The secret number is: {secret_number}");

    println!("Please input your guess.");

    let mut guess = String::new();

    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");
    let guess: u32 = guess.trim().parse().expect("Please type a number!");
    println!("You guessed: {guess}");
    match guess.cmp(&secret_number) {
        Ordering::Less => println!("Too small!"),
        Ordering::Greater => println!("Too big!"),
        Ordering::Equal => println!("You win!"),
    }
}

// Chapter 1: 

/*
Rust is a ahead of compiled language which means if a compiled program is given to someone they can run it without even installing Rust
This file is in the TOML (Tom’s Obvious, Minimal Language) format, which is Cargo’s configuration format.[cargo init]
In Rust, packages of code are referred to as crates.


Variables in Rust is immutable by nature but we can make them mutable by defining them mut

*/
