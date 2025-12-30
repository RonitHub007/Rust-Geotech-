    fn main() {
        // Learning 1 :
        // let x = 5;
        // let mut y = 7;

        // x = x + 1;
        // y = y * 2;

        // println!("X is {x} and Y is {y}");

        /*
        |
    3 |     let x = 5;
    |         - first assignment to `x`
    ...
    6 |     x = x + 1;
    |     ^^^^^^^^^ cannot assign twice to immutable variable
    |
    help: consider making this binding mutable
    |
    3 |     let mut x = 5;
    |         +++

    For more information about this error, try `rustc --explain E0384`.
        */

        // Learning 2 :
        // let  x = 5;
        // let mut y = 6;
        // println!("X is {x} and Y is {y}");

        // // Concept of shadowing , we can redeclare a immutable variable , it is called shadowing .
        // let x = x * 3;
        // y = y + 2;
        // println!("X is {x} and Y is {y}");
        /*
        Compiling Rust-Geotech- v0.1.0 (/Users/ronitroy/Documents/office/Rust-Geotech-)
        Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.08s
        Running `target/debug/Rust-Geotech-`
            X is 5 and Y is 6
            X is 15 and Y is 8
        */

        //Learning 3: 
        // let  mut x = 5;
        // let mut y = 6;
        // println!("X is {x} and Y is {y}");

        // // Concept of shadowing , we can redeclare a immutable variable , it is called shadowing .
        // let x = x * 3;
        // y = y + 2;
        // println!("X is {x} and Y is {y}");

        /*
        Compiling Rust-Geotech- v0.1.0 (/Users/ronitroy/Documents/office/Rust-Geotech-)
    warning: variable does not need to be mutable
    --> src/main.rs:45:10
    |
    45 |     let  mut x = 5;
    |          ----^
    |          |
    |          help: remove this `mut`
    |
    = note: `#[warn(unused_mut)]` (part of `#[warn(unused)]`) on by default

    warning: `Rust-Geotech-` (bin "Rust-Geotech-") generated 1 warning (run `cargo fix --bin "Rust-Geotech-" -p Rust-Geotech-` to apply 1 suggestion)
        Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.10s
        Running `target/debug/Rust-Geotech-`
    X is 5 and Y is 6
    X is 15 and Y is 8
        */

    }
    // Learning 4: Constant variable => CONST variable are by default immutabkle , we can not shadowing that and not even make them mutable to reuse
    // const a = 7
    // a= 8

    /*
    error: missing type for `const` item
    --> src/main.rs:75:8
    |
    75 | const a = 7
    |        ^
    |
    help: provide a type for the item
    |
    75 | const a: <type> = 7
    |        ++++++++
    */

        // Learning 5: Type change of a mutable variable is not possible 
        // let mut spaces = "   ";
        // spaces = spaces.len();
    
    // Chapter 1: 

    /*
    Rust is a ahead of compiled language which means if a compiled program is given to someone they can run it without even installing Rust
    This file is in the TOML (Tom’s Obvious, Minimal Language) format, which is Cargo’s configuration format.[cargo init]
    In Rust, packages of code are referred to as crates.
    */
