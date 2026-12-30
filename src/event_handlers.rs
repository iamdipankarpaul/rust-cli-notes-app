use std::{
    fs::{self, OpenOptions, read_to_string},
    io::{self, Write},
};

use crate::{NOTE_FILE, user_input::get_user_input};

pub fn add_note(new_note: &str) -> io::Result<()> {
    if new_note.trim().is_empty() {
        println!("Error: Note cannot be empty.");
        return Ok(());
    }

    let mut file = OpenOptions::new()
        .append(true)
        .create(true)
        .open(NOTE_FILE)?;

    writeln!(file, "{new_note}")?;

    println!("~~~ Note added successfully!");

    Ok(())
}

pub fn read_notes() {
    match read_to_string(NOTE_FILE) {
        Ok(notes) if notes.is_empty() => {
            println!("No notes found.");
        }
        Ok(notes) => {
            println!("~~ All notes ~~\n{}", notes);
        }
        Err(error) => {
            if error.kind() == io::ErrorKind::NotFound {
                println!("No notes found.");
            } else {
                println!("Error: {}", error);
            }
        }
    }
}

pub fn delete_all_notes() {
    match fs::exists(NOTE_FILE) {
        Ok(true) => {
            // Continue with deletion.
        }
        Ok(false) => {
            println!("No notes found.");
            return;
        }
        Err(error) => {
            println!("Error checking file: {}", error);
            return;
        }
    }

    let choice = get_user_input("Are you sure you want to delete all notes? (y/n):");

    match choice.trim().to_lowercase().as_str() {
        "y" | "yes" => {
            match OpenOptions::new()
                .write(true)
                .truncate(true)
                .open(NOTE_FILE)
            {
                Ok(_) => println!("~~~ All notes deleted successfully!"),
                Err(error) => println!("Error: {}", error),
            }
        }
        "n" | "no" => {
            println!("~~~ Operation cancelled.");
        }
        _ => {
            println!("Invalid choice. Please enter y or n.");
        }
    }
}

pub fn delete_one_note() -> io::Result<()> {
    let mut content = String::new();

    match read_to_string(NOTE_FILE) {
        Ok(notes) if notes.is_empty() => {
            println!("No notes found.");
        }
        Ok(notes) => {
            content = notes;
        }
        Err(error) => {
            if error.kind() == io::ErrorKind::NotFound {
                println!("No notes found.");
            } else {
                println!("Error: {}", error);
            }
        }
    }

    let mut note_list: Vec<String> = content.lines().map(String::from).collect();

    println!("~~ All notes ~~");
    for (index, note) in note_list.iter().enumerate() {
        println!("{}. {}", index + 1, note);
    }

    let input = get_user_input("What note do you want to delete?");

    let choice = input.trim().parse::<usize>();

    match choice {
        Ok(num) => {
            if num > 0 && num <= note_list.len() {
                note_list.remove(num - 1);
                fs::write(NOTE_FILE, note_list.join("\n"))?;
                println!("~~~ Note Deleted successfully.");
            } else {
                println!("Please choose a valid number.");
                return Ok(());
            }
        }
        Err(error) => println!("Error: {}", error),
    }

    Ok(())
}
