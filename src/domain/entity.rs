pub fn basic_closure() {
    let add = |a,b| a + b;
    let ans = add(3,9);
    println!("{}", ans)
}

    pub fn closure_variable() {
        // Simply remove the explicit type
        let selection = |x: i32, opt: &str| {
            match opt {
                "Square" => x * x,
                "Double" => x * 2,
                _ => x, // Note: match must be exhaustive
            }
        };
        let ans = selection(3,"Square");
        println!("{}", ans);
        ans;
    
}