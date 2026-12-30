pub enum NotesAppEvent {
    Add,
    Read,
    DeleteOne,
    DeleteAll,
    Quit,
    Invalid,
}

// pub fn parse_event(input: &str) -> NotesAppEvent {
//     match input.trim().to_lowercase().as_str() {
//         "a" | "add" => NotesAppEvent::Add,
//         "r" | "read" => NotesAppEvent::Read,
//         "d" | "delete" => NotesAppEvent::DeleteAll,
//         "q" | "quit" => NotesAppEvent::Quit,
//         _ => NotesAppEvent::Invalid,
//     }
// }

pub fn parse_event(input: &str) -> NotesAppEvent {
    match input.trim().to_lowercase().as_str() {
        "1" | "a" | "add" => NotesAppEvent::Add,
        "2" | "r" | "read" => NotesAppEvent::Read,
        "3" | "do" | "delete one" => NotesAppEvent::DeleteOne,
        "4" | "da" | "delete all" => NotesAppEvent::DeleteAll,
        "5" | "q" | "quit" => NotesAppEvent::Quit,
        _ => NotesAppEvent::Invalid,
    }
}
