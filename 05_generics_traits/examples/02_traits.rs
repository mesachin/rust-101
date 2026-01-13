// 02_traits.rs
// Goal: Implement the 'Speak' trait for Dog and Cat.

trait Speak {
    fn say(&self);
}

struct Dog;
struct Cat;

// TODO: Implement the Speak trait for Dog.
// impl Speak for Dog ...

// TODO: Implement the Speak trait for Cat.
// impl Speak for Cat ...

fn main() {
    let dog = Dog;
    let cat = Cat;

    dog.say(); // Should print "Woof!"
    cat.say(); // Should print "Meow!"
}
