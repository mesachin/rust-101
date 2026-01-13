// 01_vectors.rs
// Goal: Helper function to sum elements in a vector.

fn sum_vec(v: &Vec<i32>) -> i32 {
    let mut count = 0;
    // TODO: Iterate over the vector and add to count.
    // for i in v ...
    count
}

fn main() {
    let my_vec = vec![1, 2, 3, 4, 5];
    let result = sum_vec(&my_vec);
    println!("Sum is {}", result);
    assert_eq!(result, 15);
}
