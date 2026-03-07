use std::path::PathBuf;

pub const MSG_HELP_TODO: &str = "
USAGE: todo [SUB COMMAND]

SUB COMMANDS:
    <todo>   - Adds <todo> to your TODOs.
    ls       - List TODOs. No args defaults to ls.
    rm <arg> - Remove one or more TODOs that match ARG.
    clear    - Clear all TODOs.

EXAMPLES:
    todo
    todo vaccuum
    todo rm vaccuum
    todo clear
";

pub const MSG_HELP_NOTE: &str = "
USAGE: note [PATH] | [SUB COMMAND] [OPTIONS]

SUB COMMANDS:
    find <query> [OPTIONS] - Find lines matching <query> in all your notes.
    rm <query>             - Remove lines matching `query` in the note file.
    clear                  - Remove the entire note file. If it is the only file left in the direcotory, also remove the directory.
    read                   - Read the contents of a note file. Can be omitted.

OPTIONS:
    -c: <query> is case sensitive.

EXAMPLES:
    note
    note music/songs.txt 'Actress - Turin'
    note movies/must-see.txt 'Victoria'
    note music/songs.txt
    note read music/songs.txt // This is equivalent to above.
    note find play
    note find Play -c
    note clear music/songs.txt
";

pub const MSG_HELP_REMIND: &str = "
USAGE: remind <title> <unit> <delay>

EXAMPLES:
    remind read -m 15
    remind dishes -s 10
    remind laundry -h 2
";

#[derive(Debug)]
pub enum Command {
    Todo(TodoCommand),
    Note(NoteCommand),
    Help(HelpCommand),
    Remind(RemindCommand),
}

#[derive(Debug)]
pub enum TodoCommand {
    New { txt: String },
    List,
    Clear,
    Remove { query: String },
}

#[derive(Debug)]
pub struct RemindCommand {
    pub title: String,
    pub delay_secs: u64,
}

#[derive(Debug)]
pub enum NoteCommand {
    New { note: String, path: PathBuf },
    Read { path: PathBuf },
    Find { query: String, case_sensitive: bool },
    Print,
    Clear { path: PathBuf },
    Remove { query: String, path: PathBuf },
}

#[derive(Debug)]
pub enum HelpCommand {
    All,
    Todo,
    Note,
    Remind,
}

/// Parses `args` and returns a [`Command`].
///
/// # Errors
///
/// Returns an error if `args` is empty.
pub fn parse_command_from_args(args: &mut std::env::Args) -> Result<Command, String> {
    if args.next().is_none() {
        return Err("args empty".into());
    }
    match args.next().as_deref() {
        None | Some("help") => parse_help_command(args).map(Command::Help),
        Some("todo") => parse_todo_command(args).map(Command::Todo),
        Some("note") => parse_note_command(args).map(Command::Note),
        Some("remind") => parse_remind_command(args).map(Command::Remind),
        Some(v) => Err(format!("`{v}` is unsupported")),
    }
}

/// Parses `args` and returns a [`TodoCommand`].
///
/// # Errors
///
/// Returns an error if `args` can't be parsed to a valid [`TodoCommand`].
fn parse_todo_command<I>(args: I) -> Result<TodoCommand, String>
where
    I: IntoIterator<Item = String>,
{
    let mut iter = args.into_iter();

    let Some(first) = iter.next() else {
        return Ok(TodoCommand::List);
    };

    match first.to_ascii_lowercase().as_str() {
        "ls" => Ok(TodoCommand::List),
        "rm" => {
            let query = iter.next().ok_or("`rm` needs an argument")?;
            if iter.next().is_some() {
                return Err("`rm` takes only one argument".into());
            }
            Ok(TodoCommand::Remove { query })
        }
        "clear" => {
            if iter.next().is_some() {
                return Err("`clear` takes no arguments".into());
            }
            Ok(TodoCommand::Clear)
        }
        txt => {
            if iter.next().is_some() {
                return Err("`todo <new_todo>` takes no arguments".into());
            }
            let txt = txt.into();
            Ok(TodoCommand::New { txt })
        }
    }
}

/// Parses `args` and returns a [`NoteCommand`].
///
/// # Errors
///
/// Returns an error if `args` can't be parsed to a valid [`NoteCommand`].
fn parse_note_command(args: impl IntoIterator<Item = String>) -> Result<NoteCommand, String> {
    let err_location_msg = "`note` expects a location, e.g: `music/songs.txt`";
    let mut iter = args.into_iter();
    let Some(first) = iter.next() else {
        return Ok(NoteCommand::Print);
    };

    let parse_path = |location: &str| -> Result<std::path::PathBuf, String> {
        let (directory_name, file_name) = location.split_once('/').ok_or(err_location_msg)?;
        if directory_name.is_empty() || file_name.is_empty() {
            return Err(err_location_msg.into());
        }
        if directory_name.contains('/') || file_name.contains('/') {
            return Err("forbidden character '/' in directory or file name".into());
        }
        let (pre, suf) = file_name
            .split_once('.')
            .ok_or("only .txt files supported for notes")?;
        if pre.chars().any(|c| !c.is_alphabetic()) {
            return Err("only alphabetic characters allowed in file name".into());
        }
        if suf != "txt" {
            return Err("only .txt files supported for notes".into());
        }

        Ok(PathBuf::from(format!("{directory_name}/{file_name}")))
    };

    match first.as_str() {
        "find" => {
            let mut case_sensitive = false;
            let query = iter.next().ok_or("`find` expects an argument")?;
            if query.is_empty() {
                return Err("query can not be empty".into());
            }
            if let Some(v) = iter.next().as_deref() {
                if v == "-c" {
                    case_sensitive = true;
                } else {
                    return Err(
                        "`find` only expects -c (case insensitive) as the second argument".into(),
                    );
                }
            }
            Ok(NoteCommand::Find {
                query,
                case_sensitive,
            })
        }
        "read" => {
            let path = iter.next().ok_or(err_location_msg)?;
            let path = parse_path(&path)?;
            if iter.next().is_some() {
                return Err("`note` read only takes one argument".into());
            }
            Ok(NoteCommand::Read { path })
        }
        "rm" => {
            let path = iter.next().ok_or(err_location_msg)?;
            let query = iter.next().ok_or("`note` rm needs a query")?;
            let path = parse_path(&path)?;
            if iter.next().is_some() {
                return Err("`note` rm only takes one argument".into());
            }
            Ok(NoteCommand::Remove { query, path })
        }
        "clear" => {
            let path = iter.next().ok_or(err_location_msg)?;
            let path = parse_path(&path)?;
            if iter.next().is_some() {
                return Err("`note` rm only takes one argument".into());
            }
            Ok(NoteCommand::Clear { path })
        }
        path => {
            let path = parse_path(path)?;
            let Some(note) = iter.next() else {
                return Ok(NoteCommand::Read { path });
            };
            if note.is_empty() {
                return Err("note can not be empty".into());
            }
            if iter.next().is_some() {
                return Err("a new `note` only takes one argument as a note line".into());
            }
            Ok(NoteCommand::New { note, path })
        }
    }
}

/// Parses `args` and returns a [`RemindCommand`].
///
/// # Errors
///
/// Returns an error if `args` can't be parsed to a valid [`RemindCommand`].
fn parse_remind_command(args: impl IntoIterator<Item = String>) -> Result<RemindCommand, String> {
    let mut iter = args.into_iter().map(|s| s.to_ascii_lowercase());

    let title = iter.next().ok_or("missing reminder title")?;

    let unit = iter
        .next()
        .ok_or("missing -h(ours), -m(inutes) or -s(econds) argument")?;
    let multiplier = match unit.as_str() {
        "-h" => 60 * 60,
        "-m" => 60,
        "-s" => 1,
        _ => return Err("invalid unit, expected -h, -m or -s".into()),
    };
    let value = iter
        .next()
        .ok_or("missing duration argument")?
        .parse::<u64>()
        .map_err(|_| "duration must be a number")?;
    let delay_secs = value * multiplier;
    if iter.next().is_some() {
        return Err("`remind` only expects <title> <duration>".into());
    }

    Ok(RemindCommand { title, delay_secs })
}

/// Parses `args` and returns a [`HelpCommand`].
///
/// # Errors
///
/// Returns an error if `args` can't be parsed to a valid [`HelpCommand`].
fn parse_help_command(args: impl IntoIterator<Item = String>) -> Result<HelpCommand, String> {
    let mut iter = args.into_iter().map(|s| s.to_ascii_lowercase());
    let Some(first) = iter.next() else {
        return Ok(HelpCommand::All);
    };

    let cmd = match first.to_ascii_lowercase().as_str() {
        "todo" => HelpCommand::Todo,
        "note" => HelpCommand::Note,
        "remind" => HelpCommand::Remind,
        v => return Err(format!("`{v}` is unsupported")),
    };

    if iter.next().is_some() {
        return Err("`help` takes only one argument".into());
    }
    Ok(cmd)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_todo() {
        let args = [];
        let cmd = parse_todo_command(args).unwrap();
        assert!(matches!(cmd, TodoCommand::List));

        let args = ["new_todo"].map(String::from);
        let cmd = parse_todo_command(args).unwrap();
        assert!(matches!(
            cmd,
            TodoCommand::New{ txt }
                if txt == "new_todo"
        ));

        let args = ["ls"].map(String::from);
        let cmd = parse_todo_command(args).unwrap();
        assert!(matches!(cmd, TodoCommand::List));

        let args = ["clear"].map(String::from);
        let cmd = parse_todo_command(args).unwrap();
        assert!(matches!(cmd, TodoCommand::Clear));

        let args = ["rm", "query"].map(String::from);
        let cmd = parse_todo_command(args).unwrap();
        assert!(matches!(
            cmd,
            TodoCommand::Remove{ query }
                if query == "query"
        ));

        let args = ["rm", "one", "two"].map(String::from);
        let cmd = parse_todo_command(args);
        assert!(cmd.is_err());

        let args = ["rm"].map(String::from);
        let cmd = parse_todo_command(args);
        assert!(cmd.is_err());
    }

    #[test]
    fn tet_parse_note() {
        let args = ["songs/music.txt", "new_note"].map(String::from);
        let cmd = parse_note_command(args).unwrap();
        assert!(matches!(
            cmd,
            NoteCommand::New{ note, path }
                if note == "new_note" && *path == *"songs/music.txt"
        ));

        let args = ["rm", "songs/music.txt", "query"].map(String::from);
        let cmd = parse_note_command(args).unwrap();
        assert!(matches!(
            cmd,
            NoteCommand::Remove{ query, path }
                if query == "query" && *path == *"songs/music.txt"
        ));

        let args = ["read", "songs/music.txt"].map(String::from);
        let cmd = parse_note_command(args).unwrap();
        assert!(matches!(
            cmd,
            NoteCommand::Read{ path }
                if *path == *"songs/music.txt"
        ));

        let args = ["clear", "songs/music.txt"].map(String::from);
        let cmd = parse_note_command(args).unwrap();
        assert!(matches!(
            cmd,
            NoteCommand::Clear{ path }
                if *path == *"songs/music.txt"
        ));

        let args = ["rm", "songs/music.txt"].map(String::from);
        let cmd = parse_note_command(args);
        assert!(cmd.is_err());

        let args = ["rm"].map(String::from);
        let cmd = parse_note_command(args);
        assert!(cmd.is_err());

        let args = ["clear", "one/two.txt", "query"].map(String::from);
        let cmd = parse_note_command(args);
        assert!(cmd.is_err());

        let args = ["clear"].map(String::from);
        let cmd = parse_note_command(args);
        assert!(cmd.is_err());

        let args = ["one/ music.txt", "hi"].map(String::from);
        let cmd = parse_note_command(args);
        assert!(cmd.is_err());

        let args = ["songs/music.ass", "hi"].map(String::from);
        let cmd = parse_note_command(args);
        assert!(cmd.is_err());

        let args = ["songs/music..ass", "hi"].map(String::from);
        let cmd = parse_note_command(args);
        assert!(cmd.is_err());

        let args = ["songs/music txt", "hi"].map(String::from);
        let cmd = parse_note_command(args);
        assert!(cmd.is_err());

        let args = ["songs/music..txt", "hi"].map(String::from);
        let cmd = parse_note_command(args);
        assert!(cmd.is_err());

        let args = ["songs/music", "hi"].map(String::from);
        let cmd = parse_note_command(args);
        assert!(cmd.is_err());

        let args = ["so/ngs/music.txt", "hi"].map(String::from);
        let cmd = parse_note_command(args);
        assert!(cmd.is_err());

        let args = ["one/two/music.txt", "hi"].map(String::from);
        let cmd = parse_note_command(args);
        assert!(cmd.is_err());

        let args = ["one-music.txt", "hi"].map(String::from);
        let cmd = parse_note_command(args);
        assert!(cmd.is_err());

        let args = ["songs", "new_note"].map(String::from);
        let cmd = parse_note_command(args);
        assert!(cmd.is_err());

        let args = ["songs/", "new_note"].map(String::from);
        let cmd = parse_note_command(args);
        assert!(cmd.is_err());

        let args = ["/music.txt", "new_note"].map(String::from);
        let cmd = parse_note_command(args);
        assert!(cmd.is_err());

        let args = ["songs/music.txt", "new_note", "another_one"].map(String::from);
        let cmd = parse_note_command(args);
        assert!(cmd.is_err());

        let args = ["read", "/music.txt"].map(String::from);
        let cmd = parse_note_command(args);
        assert!(cmd.is_err());

        let args = ["read", "songs/"].map(String::from);
        let cmd = parse_note_command(args);
        assert!(cmd.is_err());

        let args = ["read", "/"].map(String::from);
        let cmd = parse_note_command(args);
        assert!(cmd.is_err());

        let args = ["read"].map(String::from);
        let cmd = parse_note_command(args);
        assert!(cmd.is_err());

        let args = ["read", "songs/music.txt", "one_more"].map(String::from);
        let cmd = parse_note_command(args);
        assert!(cmd.is_err());
    }

    #[test]
    fn test_parse_remind() {
        let args = ["dishes", "-m", "50"].map(String::from);
        let cmd = parse_remind_command(args).unwrap();
        assert!(matches!(
            cmd,
            RemindCommand{ title, delay_secs }
                if title == "dishes" && delay_secs == 50 * 60
        ));

        let args = ["read book", "-s", "5"].map(String::from);
        let cmd = parse_remind_command(args).unwrap();
        assert!(matches!(
            cmd,
            RemindCommand{ title, delay_secs }
                if title == "read book" && delay_secs == 5
        ));

        let args = ["incorrect", "read book", "-s", "5"].map(String::from);
        let cmd = parse_remind_command(args);
        assert!(cmd.is_err());

        let args = ["5"].map(String::from);
        let cmd = parse_remind_command(args);
        assert!(cmd.is_err());

        let args = ["read book", "5"].map(String::from);
        let cmd = parse_remind_command(args);
        assert!(cmd.is_err());

        let args = ["read book", "-f", "5"].map(String::from);
        let cmd = parse_remind_command(args);
        assert!(cmd.is_err());

        let args = ["read book", "-s"].map(String::from);
        let cmd = parse_remind_command(args);
        assert!(cmd.is_err());

        let args = ["read book", "-s", "nan"].map(String::from);
        let cmd = parse_remind_command(args);
        assert!(cmd.is_err());

        let args = [];
        let cmd = parse_remind_command(args);
        assert!(cmd.is_err());
    }
}
