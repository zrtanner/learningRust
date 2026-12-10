fn main() {
    use std::{thread, time::Duration};
    let text = "Hello, world!";
    let mut output = String::new();
    let mut number: u32 = 32;
    let mut index: usize = 0;

    while text != output {
        let current_character = char::from_u32(number).unwrap();
        number += 1;

        println!("{output}{current_character}");

        if text.chars().nth(index) == Some(current_character) {
            output.push(current_character);
            index += 1;
            number = 32;
        }

        thread::sleep(Duration::from_millis(5));
    }
}