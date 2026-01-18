
use std::{cmp::PartialOrd, fmt::{Debug, Display}};
fn largest<T: PartialOrd + Copy>(list: &[T]) -> T {
    let mut largest = list[0];

    for &elem in list {
        if elem > largest {
            largest = elem;
        }
    }
    /* `T` value */
    largest
}
pub struct Point<T> {
    x: T,
    y: T,
}

impl <T> Point<T> {
    pub fn x(&self) -> &T{
        &self.x
    }
}

pub fn generics_learning() {
    let number_lists = vec![102,32,45,345,87];
    println!("the largest is {}", largest(&number_lists));
    let character_list = vec!['c','a','l','g'];
    println!("The largest is {}", largest(&character_list));
    let integer = Point { x: 5, y:10};
    println!("p.x= {}", integer.x())
}

fn some_function<T,U>(t:&T, u:&U) 
where T: Display + Clone , U : Debug + Clone {

}