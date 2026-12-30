use std::io;

mod user_input;
use crate::user_input::get_user_input;
mod events;
use crate::events::{NotesAppEvent, parse_event};
mod event_handlers;
use crate::event_handlers::{add_note, delete_all_notes, delete_one_note, read_notes};

pub const NOTE_FILE: &str = "notes.txt";

fn main() {
    println!("Starting CLI Notes Application.");
    loop {
        println!("-------------------------");
        println!("Please choose between 1 to 5.");

        let menu_options = ["Add", "Read", "Delete One", "Delete All", "Quit"];
        for (index, option) in menu_options.iter().enumerate() {
            println!("{}. {}", index + 1, option);
        }
        println!("-------------------------");

        let mut input = String::new();

        io::stdin()
            .read_line(&mut input)
            .expect("Error: Unable to read input!");

        let choice = parse_event(&input);

        match choice {
            NotesAppEvent::Add => {
                let new_note = get_user_input("Please write your note:");
                match add_note(&new_note) {
                    Ok(()) => {}
                    Err(error) => println!("Error: {}", error),
                }
            }
            NotesAppEvent::Read => {
                read_notes();
            }
            NotesAppEvent::DeleteOne => {
                match delete_one_note() {
                    Ok(()) => {}
                    Err(error) => println!("Error: {}", error),
                };
            }
            NotesAppEvent::DeleteAll => {
                delete_all_notes();
            }
            NotesAppEvent::Quit => {
                break;
            } // what to do here?
            NotesAppEvent::Invalid => {
                println!("Invalid choice. Please enter one of the four options.");
            }
        }
    }
    println!("Quitting CLI Notes Application.");
}
