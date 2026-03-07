mod command;
mod file;
mod notify;

use crate::command::{
    Command, HelpCommand, MSG_HELP_NOTE, MSG_HELP_REMIND, MSG_HELP_TODO, NoteCommand,
    RemindCommand, TodoCommand,
};

#[allow(clippy::too_many_lines)] // TODO: Handlers?
fn main() -> Result<(), String> {
    let mut args = std::env::args();

    let home_directory = std::env::home_dir().ok_or("$HOME is not set")?;
    let file_structure =
        file::RootDirectory::try_new(&home_directory).map_err(|e| e.to_string())?;

    let cmd = command::parse_command_from_args(&mut args)?;
    match cmd {
        Command::Help(HelpCommand::All) => {
            println!("{MSG_HELP_TODO}");
            println!("{MSG_HELP_NOTE}");
            println!("{MSG_HELP_REMIND}");
        }
        Command::Help(HelpCommand::Todo) => {
            println!("{MSG_HELP_TODO}");
        }
        Command::Help(HelpCommand::Note) => {
            println!("{MSG_HELP_NOTE}");
        }
        Command::Help(HelpCommand::Remind) => {
            println!("{MSG_HELP_REMIND}");
        }
        Command::Todo(TodoCommand::New { txt }) => {
            let todo_file = file_structure.todo_file();
            todo_file.append(&txt).map_err(|e| e.to_string())?;
        }
        Command::Todo(TodoCommand::List) => {
            let todo_file = file_structure.todo_file();
            todo_file
                .read_all(&mut std::io::stdout())
                .map_err(|e| e.to_string())?;
        }
        Command::Todo(TodoCommand::Clear) => {
            let todo_file = file_structure.todo_file();
            todo_file
                .write_all_truncate(&[])
                .map_err(|e| e.to_string())?;
        }
        Command::Todo(TodoCommand::Remove { query }) => {
            let (lines, remove_candidates) = file_structure
                .todo_file()
                .strip_needle_from_todos(&query)
                .map_err(|e| e.to_string())?;
            println!("Matched the following TODOs based on your argument, confirm? [y/n]");
            for v in remove_candidates {
                println!("{v}");
            }

            let stdin = std::io::stdin();
            let mut buf = String::new();
            stdin.read_line(&mut buf).map_err(|e| e.to_string())?;
            let buf = buf.trim();
            if buf == "yes" || buf == "y" {
                file_structure
                    .todo_file()
                    .write_all_truncate(&lines)
                    .map_err(|e| e.to_string())?;
            }
        }
        Command::Note(NoteCommand::Print) => {
            file_structure
                .note_dir()
                .print()
                .map_err(|e| e.to_string())?;
        }
        Command::Note(NoteCommand::New { note, path }) => {
            file_structure
                .note_dir()
                .append(&note, &path)
                .map_err(|e| e.to_string())?;
        }
        Command::Note(NoteCommand::Read { path }) => {
            file_structure
                .note_dir()
                .read_all(&mut std::io::stdout(), &path)
                .map_err(|e| {
                    if matches!(e.kind(), std::io::ErrorKind::NotFound) {
                        format!("{} not found", path.display())
                    } else {
                        e.to_string()
                    }
                })?;
        }
        Command::Note(NoteCommand::Find {
            query,
            case_sensitive,
        }) => {
            file_structure
                .note_dir()
                .find_lines_recursive(&query, case_sensitive, &mut std::io::stdout())
                .map_err(|e| e.to_string())?;
        }
        Command::Note(NoteCommand::Remove { path, query }) => {
            let (list, remove_candidates) = file_structure
                .note_dir()
                .strip_needle_from_note(&file::FindParams {
                    needle: &query,
                    case_sensitive: false,
                    path: &path,
                })
                .map_err(|e| e.to_string())?;

            println!("Matched the following lines based on your argument, confirm? [y/n]");
            for v in remove_candidates {
                println!("{v}");
            }

            let stdin = std::io::stdin();
            let mut buf = String::new();
            stdin.read_line(&mut buf).map_err(|e| e.to_string())?;
            let buf = buf.trim();
            if buf == "yes" || buf == "y" {
                file_structure
                    .note_dir()
                    .write_lines_truncated(&path, &list)
                    .map_err(|e| e.to_string())?;
            }
        }
        Command::Note(NoteCommand::Clear { path }) => {
            file_structure
                .note_dir()
                .remove_file(path)
                .map_err(|e| e.to_string())?;
        }
        Command::Remind(RemindCommand::Timed { title, delay_secs }) => {
            notify::remind(&notify::RemindParams {
                title,
                desc: "This notification will expire in 10 seconds".into(),
                notification_delay_secs: delay_secs,
                is_static: false,
            })?;
        }
        Command::Remind(RemindCommand::Static { title, delay_secs }) => {
            notify::remind(&notify::RemindParams {
                title,
                desc: "This notification has to be acknowledged.".into(),
                notification_delay_secs: delay_secs,
                is_static: true,
            })?;
        }
    }

    Ok(())
}
