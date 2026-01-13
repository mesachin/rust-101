// 03_enums.rs
// Goal: Use match to handle different enum variants.

enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}

fn process_message(msg: Message) {
    // TODO: Use match to handle all variants.
    // Quit -> print "Quitting"
    // Move -> print "Moving to x: {}, y: {}"
    // Write -> print "Writing: {}"
    // ChangeColor -> print "Changing color to R:{} G:{} B:{}"
    match msg {
        Message::Quit => {
             println!("Quitting");
        }
        // Handle the rest...
        Message::Move { x, y } => {
            println!("Moving to x: {}, y: {}", x, y);
        }
        Message::Write(msg) => {
            println!("Writing: {}", msg);
        }
        Message::ChangeColor(r, g, b) => {
            println!("Changing color to R:{} G:{} B:{}", r, g, b);
        }
    }
}

fn main() {
    let msg1 = Message::Move { x: 10, y: 20 };
    let msg2 = Message::Write(String::from("hello"));
    let msg3 = Message::ChangeColor(255, 0, 0);
    let msg4 = Message::Quit;

    process_message(msg1);
    process_message(msg2);
    process_message(msg3);
    process_message(msg4);
}
