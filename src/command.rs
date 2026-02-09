use std::fmt::Display;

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

/// Defines a fully parsed CLI command for this program. Built with the [`Builder`].
pub struct Full {
    pub root: RootCommand,
    pub sub: SubCommand,
    pub arg: String,
}

/// Defines a [`RootCommand`] command, parsed from stdin. Only exposed for pattern matching.
#[derive(Debug)]
pub enum RootCommand {
    Todo,
    Note,
    Help,
}

impl Display for RootCommand {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RootCommand::Todo => write!(f, "todo"),
            RootCommand::Note => write!(f, "note"),
            RootCommand::Help => write!(f, "help"),
        }
    }
}

impl TryFrom<&str> for RootCommand {
    type Error = String;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value.as_ref() {
            "todo" => Ok(RootCommand::Todo),
            "note" => Ok(RootCommand::Note),
            "help" => Ok(RootCommand::Help),
            _ => Err(format!("command '{value}' is unsupported")),
        }
    }
}

/// Defines a valid sub-command, parsed from stdin. Only exposed for pattern matching.
#[derive(Debug, PartialEq)]
pub enum SubCommand {
    ValidTodoCommands(Todo),
    ValidHelpCommands(Help),
    ValidNoteCommands(Note),
}

impl SubCommand {
    fn from_root(root: &RootCommand, sub: &str) -> Self {
        match root {
            RootCommand::Todo => match sub {
                "" => return Self::ValidTodoCommands(Todo::List),
                "ls" => return Self::ValidTodoCommands(Todo::List),
                "rm" => return Self::ValidTodoCommands(Todo::Remove),
                "clear" => return Self::ValidTodoCommands(Todo::Clear),
                _ => return Self::ValidTodoCommands(Todo::New(sub.to_string())),
            },
            RootCommand::Note => match sub {
                _ => Self::ValidHelpCommands(Help::Note),
            },
            RootCommand::Help => match sub {
                "todo" => return Self::ValidHelpCommands(Help::Todo),
                "note" => return Self::ValidHelpCommands(Help::Note),
                "" => return Self::ValidHelpCommands(Help::Empty),
                _ => return Self::ValidHelpCommands(Help::Empty),
            },
        }
    }

    fn has_argument(&self) -> bool {
        match self {
            SubCommand::ValidTodoCommands(Todo::Remove) => true,
            _ => false,
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum Todo {
    New(String),
    List,
    Clear,
    Remove,
}

#[derive(Debug, PartialEq)]
pub enum Help {
    Empty,
    Todo,
    Note,
}

#[derive(Debug, PartialEq)]
pub enum Note {
    Empty,
}

impl Display for SubCommand {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SubCommand::ValidTodoCommands(Todo::New(_)) => write!(f, "new"),
            SubCommand::ValidTodoCommands(Todo::List) => write!(f, "ls"),
            SubCommand::ValidTodoCommands(Todo::Clear) => write!(f, "clear"),
            SubCommand::ValidTodoCommands(Todo::Remove) => write!(f, "rm"),

            SubCommand::ValidNoteCommands(Note::Empty) => write!(f, "<empty>"),

            SubCommand::ValidHelpCommands(Help::Empty) => write!(f, "<empty"),
            SubCommand::ValidHelpCommands(Help::Todo) => write!(f, "todo"),
            SubCommand::ValidHelpCommands(Help::Note) => write!(f, "note"),
        }
    }
}

/// Error that is returned if we fail to build a [`Full`] through [`Builder`].
#[derive(Debug)]
pub enum BuilderError {
    ParsingRootCommand(String),
    MissingArgument(String),
}

impl Display for BuilderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BuilderError::ParsingRootCommand(s) => write!(f, "parsing root command, {s}"),
            BuilderError::MissingArgument(s) => write!(f, "{s} expects and argument"),
        }
    }
}

impl std::error::Error for BuilderError {}

/// Builder used to build a [`Full`]lly parsed CLI command.
pub struct Builder<'a> {
    root: &'a str,
    sub: &'a str,
    arg: &'a str,
}

impl<'a> Builder<'a> {
    /// Returns a minimally viable [`Builder`] that will build into the [`RootCommand::Help`] command.
    pub fn new() -> Self {
        Self {
            root: "help",
            sub: "",
            arg: "",
        }
    }

    /// Sets the `root` str to be later parsed into a [`RootCommand`].
    pub fn root(mut self, root: &'a str) -> Builder<'a> {
        self.root = root;
        self
    }

    /// Sets the `sub` str to be later parsed into a [`SubCommand`].
    pub fn sub(mut self, sub: &'a str) -> Builder<'a> {
        self.sub = sub;
        self
    }

    /// Sets the `arg` str to be later parsed into a [`SubCommand`].
    pub fn arg(mut self, arg: &'a str) -> Builder<'a> {
        self.arg = arg;
        self
    }

    /// Attempts to consume self to build a [`Full`].
    ///
    /// # Errors
    ///
    /// Returns [`BuilderError::ParsingRootCommand`] if we can't parse the [`RootCommand`].
    pub fn build(self) -> Result<Full, BuilderError> {
        let root = RootCommand::try_from(self.root)
            .map_err(|e| BuilderError::ParsingRootCommand(e.to_string()))?;
        let sub = SubCommand::from_root(&root, self.sub);
        let arg = if sub.has_argument() {
            if self.arg.is_empty() {
                return Err(BuilderError::MissingArgument(sub.to_string()));
            }
            self.arg.to_string()
        } else {
            String::new()
        };

        Ok(Full { root, sub, arg })
    }
}
