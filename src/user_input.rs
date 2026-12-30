use std::io;

pub fn get_user_input(question: &str) -> String {
    println!("{question}");

    let mut user_input = String::new();

    io::stdin()
        .read_line(&mut user_input)
        .expect("Error: Unable to read input!");

    user_input
}
