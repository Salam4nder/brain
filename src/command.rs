use std::ffi::{OsStr, OsString};

pub const MSG_HELP_ALL: &str = "USAGE: <COMMAND> [SUB COMMAND] [OPTIONS]

COMMANDS:
  todo <your-new-todo> OR [SUB COMMAND] - Control your TODOs. Running just `todo` defaults to 'todo ls'.
  SUB COMMANDS:
    ls        - List TODOs
    rm  [ARG] - Remove one or more TODOs that match ARG.
    clear     - Clear all TODOs.

  note <SUB COMMAND> - Control your notes.
  SUB COMMANDS:

  help               - Print help about a specific command. Defaults to 'help', which prints this.
  SUB COMMANDS:
    todo - Print usage help for the todo command.
    note - Print usage help for the note command.
";

pub const MSG_HELP_TODO: &str = "USAGE: todo [SUB COMMAND] [OPTIONS]
SUB COMMANDS:
    ls        - List TODOs.
    rm  [ARG] - Remove one or more TODOs that match ARG.
    clear     - Clear all TODOs.
";

pub const MSG_HELP_NOTE: &str = "USAGE: note [SUB COMMAND] [OPTIONS]
SUB COMMANDS:
";

pub fn try_it() {
    let mut args = std::env::args();
    let cmd = parse_command_from_args(&mut args).unwrap();
    dbg!(cmd);
}

pub fn parse_command_from_args(args: &mut std::env::Args) -> Result<Command, String> {
    if args.next().is_none() {
        return Err("HELP".into());
    }
    match args.next().as_deref() {
        Some("todo") => parse_todo_command(args).map(Command::Todo),
        Some("remind") => parse_remind_command(args).map(Command::Remind),
        _ => return Err("HELP".into()),
    }
}

#[derive(Debug)]
pub enum Command {
    Todo(TodoCommand),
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
pub enum RemindCommand {
    Timed { title: String, delay_secs: u64 },
    Static { title: String, delay_secs: u64 },
}

fn parse_todo_command<I>(args: I) -> Result<TodoCommand, String>
where
    I: IntoIterator<Item = String>,
{
    let mut iter = args.into_iter();
    let first = match iter.next() {
        None => return Ok(TodoCommand::List),
        Some(v) => v,
    };

    match first.to_ascii_lowercase().as_str() {
        "ls" => return Ok(TodoCommand::List),
        "rm" => {
            let query = iter.next().ok_or("`rm` needs an argument")?;
            if iter.next().is_some() {
                return Err("`rm` takes only one argument".into());
            }
            return Ok(TodoCommand::Remove { query });
        }
        "clear" => {
            if iter.next().is_some() {
                return Err("`clear` takes no arguments".into());
            }
            return Ok(TodoCommand::Clear);
        }
        txt => {
            if iter.next().is_some() {
                return Err("`todo <new_todo>` takes only one argument".into());
            }
            let txt = txt.into();
            return Ok(TodoCommand::New { txt });
        }
    }
}

fn parse_remind_command(args: impl IntoIterator<Item = String>) -> Result<RemindCommand, String> {
    let mut iter = args.into_iter().map(|s| s.to_ascii_lowercase());

    let cmd = iter.next().ok_or("arguments cannot be empty")?;
    if cmd != "static" && cmd != "timed" {
        return Err(format!("{cmd} is not a valid command"));
    }

    let title = iter.next().ok_or("missing reminder title")?;

    let unit = iter
        .next()
        .ok_or("missing -m(inutes) or -s(econds) argument")?;
    let multiplier = match unit.as_str() {
        "-m" => 60,
        "-s" => 1,
        _ => return Err("invalid unit, expected -m or -s".into()),
    };

    let value = iter
        .next()
        .ok_or("missing duration argument")?
        .parse::<u64>()
        .map_err(|_| "duration must be a number")?;

    let delay_secs = value * multiplier;

    match cmd.as_str() {
        "static" => Ok(RemindCommand::Static { title, delay_secs }),
        "timed" => Ok(RemindCommand::Timed { title, delay_secs }),
        _ => unreachable!(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_todo_correctly() {
        let args = [];
        let cmd = parse_todo_command(args).unwrap();

        let args = ["new_todo"].map(String::from);
        let cmd = parse_todo_command(args).unwrap();

        let args = ["ls"].map(String::from);
        let cmd = parse_todo_command(args).unwrap();

        let args = ["clear"].map(String::from);
        let cmd = parse_todo_command(args).unwrap();

        let args = ["rm", "query"].map(String::from);
        let cmd = parse_todo_command(args).unwrap();

        let args = ["rm", "one", "two"].map(String::from);
        let cmd = parse_todo_command(args);
        assert!(matches!(cmd, Err(_)));

        let args = ["rm"].map(String::from);
        let cmd = parse_todo_command(args);
        assert!(matches!(cmd, Err(_)));
    }

    #[test]
    fn parses_remind_correctly() {
        let args = ["static", "dishes", "-m", "50"].map(String::from);
        let cmd = parse_remind_command(args).unwrap();
        assert!(matches!(
            cmd,
            RemindCommand::Static { title, delay_secs }
                if title == "dishes" && delay_secs == 50 * 60
        ));

        let args = ["timed", "read book", "-s", "5"].map(String::from);
        let cmd = parse_remind_command(args).unwrap();
        assert!(matches!(
            cmd,
            RemindCommand::Timed { title, delay_secs }
                if title == "read book" && delay_secs == 5
        ));

        let args = ["incorrect", "read book", "-s", "5"].map(String::from);
        let cmd = parse_remind_command(args);
        assert!(matches!(cmd, Err(_)));

        let args = ["timed", "-s", "5"].map(String::from);
        let cmd = parse_remind_command(args);
        assert!(matches!(cmd, Err(_)));

        let args = ["timed", "5"].map(String::from);
        let cmd = parse_remind_command(args);
        assert!(matches!(cmd, Err(_)));

        let args = ["timed"].map(String::from);
        let cmd = parse_remind_command(args);
        assert!(matches!(cmd, Err(_)));

        let args = ["timed", "read book", "5"].map(String::from);
        let cmd = parse_remind_command(args);
        assert!(matches!(cmd, Err(_)));

        let args = ["timed", "read book", "-f", "5"].map(String::from);
        let cmd = parse_remind_command(args);
        assert!(matches!(cmd, Err(_)));

        let args = ["timed", "read book", "-s"].map(String::from);
        let cmd = parse_remind_command(args);
        assert!(matches!(cmd, Err(_)));

        let args = ["timed", "read book", "-s", "nan"].map(String::from);
        let cmd = parse_remind_command(args);
        assert!(matches!(cmd, Err(_)));
    }
}
