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
                .read(&mut std::io::stdout())
                .map_err(|e| e.to_string())?;
        }
        Command::Todo(TodoCommand::Clear) => {
            let todo_file = file_structure.todo_file();
            todo_file.write(&[]).map_err(|e| e.to_string())?;
        }
        Command::Todo(TodoCommand::Remove { query }) => {
            let todo_file = file_structure.todo_file();
            let mut buf: Vec<u8> = vec![];
            todo_file.read(&mut buf).map_err(|e| e.to_string())?;
            let content = String::from_utf8(buf).map_err(|e| e.to_string())?;
            let mut todos: Vec<String> = content.lines().map(ToString::to_string).collect();
            let matches: Vec<&String> = todos.iter().filter(|v| v.contains(&query)).collect();
            println!("Matched the following TODOs based on your argument, confirm? [y/n]");
            for v in matches {
                println!("{v}");
            }

            let stdin = std::io::stdin();
            let mut buf = String::new();
            stdin.read_line(&mut buf).map_err(|e| e.to_string())?;
            let buf = buf.trim();
            if buf == "yes" || buf == "y" {
                todos.retain(|v| !v.contains(&query));
                todo_file.write(&todos).map_err(|e| e.to_string())?;
            }
        }
        Command::Note(NoteCommand::Print) => {
            file_structure
                .note_dir()
                .print()
                .map_err(|e| e.to_string())?;
        }
        Command::Note(NoteCommand::New {
            note,
            file_name,
            directory_name,
        }) => {
            file_structure
                .note_dir()
                .append(&file::NoteEntry {
                    note,
                    location: file::NoteLocation {
                        file_name,
                        directory_name,
                    },
                })
                .map_err(|e| e.to_string())?;
        }
        Command::Note(NoteCommand::Read {
            file_name,
            directory_name,
        }) => {
            file_structure
                .note_dir()
                .read(
                    file::NoteLocation {
                        file_name: file_name.clone(),
                        directory_name: directory_name.clone(),
                    },
                    &mut std::io::stdout(),
                )
                .map_err(|e| {
                    // TODO: Custom error type.
                    if let Some(io_err) = e.downcast_ref::<std::io::Error>()
                        && io_err.kind() == std::io::ErrorKind::NotFound
                    {
                        format!("{}/{} not found", &directory_name, &file_name)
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
                .find(&query, case_sensitive, &mut std::io::stdout())
                .map_err(|e| e.to_string())?;
        }
        Command::Note(NoteCommand::Remove {
            file_name,
            directory_name,
            query,
        }) => {
            // file_structure.note_dir().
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
