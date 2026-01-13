// 01_macro_rules.rs
// Goal: Create a macro `my_vec!` that initializes a vector.

// TODO: Complete the macro definition.
// It should match `( $( $x:expr ),* )` which means:
// - `$( ... )*`: match zero or more times
// - `$x:expr`: match an expression and bind it to $x
// - `,`: separated by commas
macro_rules! my_vec {
    ( $( $x:expr ),* ) => {
        {
            let mut temp_vec = Vec::new();
            $(
                temp_vec.push($x);
            )*
            temp_vec
        }
    };
}

fn main() {
    let v = my_vec![1, 2, 3];
    println!("Vector: {:?}", v);
    assert_eq!(v, vec![1, 2, 3]);
    
    let v2: Vec<i32> = my_vec![];
    println!("Empty: {:?}", v2);
}
