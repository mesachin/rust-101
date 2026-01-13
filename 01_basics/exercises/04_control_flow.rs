// 04_control_flow.rs
// Goal: Use if/else and loops.

fn main() {
    // 1. If/Else
    let n = 5;
    // TODO: if n is greater than 0, print "positive". Else print "non-positive".
    
    // 2. Loop (infinite loop)
    let mut counter = 0;
    loop {
        counter += 1;
        if counter == 3 {
             println!("breaking at 3");
             break; // exist the loop
        }
    }

    // 3. While Loop
    while counter > 0 {
        println!("Countdown: {}", counter);
        counter -= 1;
    }

    // 4. For Loop
    let a = [10, 20, 30, 40, 50];
    // TODO: Iterate over `a` and print each element.
    // for element in a.iter() ...
}
