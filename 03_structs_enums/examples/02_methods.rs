// 02_methods.rs
// Goal: Implement the `area` method.

#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    // TODO: Complete the area method. It should return the area (width * height).
    // Remember to use `&self` to borrow the struct.
    // fn area...
}

fn main() {
    let rect = Rectangle {
        width: 30,
        height: 50,
    };

    println!(
        "The area of the rectangle is {} square pixels.",
        rect.area()
    );
}
