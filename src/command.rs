use std::fmt::Display;

pub const MSG_HELP_ALL: &str = "USAGE: <COMMAND> [SUB COMMAND] [OPTIONS]

COMMANDS:
  todo <SUB COMMAND> - Control your TODOs. Defaults to 'todo ls'.
  SUB COMMANDS:
    new - create a new todo
    ls  - list current todos

  note <SUB COMMAND> - Control your notes.
  SUB COMMANDS:

  help               - Print help about a specific command. Defaults to 'help all'.
  SUB COMMANDS:
    all  - Print this message.
    todo - Print usage help for the todo command.
    note - Print usage help for the note command.
";

pub const MSG_HELP_TODO: &str = "USAGE: todo [SUB COMMAND] [OPTIONS]
SUB COMMANDS:
    new - create a new todo
    ls  - list current todos
";

/// Defines a fully parsed CLI command for this program. Built with the [`Builder`].
///
pub struct Full {
    root: Root,
    sub: Sub,
}

impl Full {
    pub fn handle(&self) {
        let (root, sub) = (&self.root, &self.sub);
        dbg!(&root);
        dbg!(&sub);
        match (root, sub) {
            (Root::Help, Sub::None) => {
                println!("{MSG_HELP_ALL}")
            }
            (Root::Help, Sub::Todo) => {
                println!("{MSG_HELP_TODO}")
            }
            _ => unimplemented!(),
        }
    }
}

/// Defines a root command, parsed from stdin.
#[derive(Debug)]
enum Root {
    Todo,
    Note,
    Help,
}

impl Display for Root {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Root::Todo => write!(f, "todo"),
            Root::Note => write!(f, "note"),
            Root::Help => write!(f, "help"),
        }
    }
}

impl TryFrom<&str> for Root {
    type Error = String;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value.as_ref() {
            "todo" => Ok(Root::Todo),
            "note" => Ok(Root::Note),
            "help" => Ok(Root::Help),
            _ => Err(format!("command '{value}' is unsupported")),
        }
    }
}

impl Root {
    /// Returns a [`ValidSubcommands`] which contains a vec of valid [`Sub`]s for the given
    /// [`Root`].
    fn valid_subcommands(&self) -> ValidSubcommands {
        let mut out = ValidSubcommands::new();
        match self {
            Root::Todo => {
                out.sub_commands.push(Sub::None);
                out.sub_commands.push(Sub::New);
                out.sub_commands.push(Sub::List);
                out
            }
            Root::Note => out,
            Root::Help => {
                out.sub_commands.push(Sub::None);
                out.sub_commands.push(Sub::Todo);
                out.sub_commands.push(Sub::Note);
                out
            }
        }
    }
}

/// Defines a valid sub-command, parsed from stdin.
#[derive(Debug, PartialEq)]
enum Sub {
    None,
    List,
    New,
    Todo,
    Note,
}

impl Display for Sub {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Sub::None => write!(f, "<empty>"),
            Sub::List => write!(f, "list"),
            Sub::New => write!(f, "new"),
            Sub::Todo => write!(f, "todo"),
            Sub::Note => write!(f, "note"),
        }
    }
}

impl TryFrom<&str> for Sub {
    type Error = String;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value.as_ref() {
            "" => Ok(Sub::None),
            " " => Ok(Sub::None),
            "all" => Ok(Sub::None),
            "ls" => Ok(Sub::List),
            "new" => Ok(Sub::New),
            "todo" => Ok(Sub::Todo),
            _ => Err(format!("sub-command '{value}' is unsupported")),
        }
    }
}

/// Defines valid sub commands for a root command.
#[derive(Debug)]
struct ValidSubcommands {
    sub_commands: Vec<Sub>,
}

impl ValidSubcommands {
    /// Returns an empty [`ValidSubcommands`].
    fn new() -> Self {
        Self {
            sub_commands: vec![],
        }
    }
}

impl std::ops::Deref for ValidSubcommands {
    type Target = Vec<Sub>;
    fn deref(&self) -> &Self::Target {
        &self.sub_commands
    }
}

impl Display for ValidSubcommands {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let cmds = self
            .sub_commands
            .iter()
            .map(|s| s.to_string())
            .collect::<Vec<String>>()
            .join(" ");
        write!(f, "{cmds}")
    }
}

/// Error that is returned if we fail to build a [`Full`] through [`Builder`].
#[derive(Debug)]
pub enum BuilderError {
    ParsingRootCommand(String),
    ParsingSubCommand(String),
    InvalidSubCommand {
        root: Root,
        sub: Sub,
        valid: ValidSubcommands,
    },
}

impl Display for BuilderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BuilderError::ParsingRootCommand(s) => write!(f, "parsing root command, {s}"),
            BuilderError::ParsingSubCommand(s) => write!(f, "parsing sub command, {s}"),
            BuilderError::InvalidSubCommand { root, sub, valid } => {
                write!(
                    f,
                    "{sub} is not a valid sub-command for {root}, valid sub-commands are: {valid}"
                )
            }
        }
    }
}

impl std::error::Error for BuilderError {}

/// Builder used to build a [`Full`]lly parsed CLI command.
pub struct Builder<'a> {
    root: &'a str,
    sub: &'a str,
}

impl<'a> Builder<'a> {
    /// Returns a minimally viable [`Builder`] that will build into the [`Root::Help`] command.
    pub fn new() -> Self {
        Self {
            root: "help",
            sub: "all",
        }
    }

    /// Sets the root str to be later parsed into a [`Root`].
    pub fn root(mut self, root: &'a str) -> Builder<'a> {
        self.root = root;
        self
    }

    /// Sets the sub str to be later parsed into a [`Sub`].
    pub fn sub(mut self, sub: &'a str) -> Builder<'a> {
        self.sub = sub;
        self
    }

    /// Attempts to consume self to build a [`Full`].
    ///
    /// # Errors
    ///
    /// Returns [`BuilderError::ParsingRootCommand`] if we can't parse the root command.
    /// Returns [`BuilderError::ParsingSubCommand`] if we can't parse the sub command.
    /// Returns [`BuilderError::InvalidSubCommand`] if the provided sub-command is not valid for
    /// the provided root command.
    pub fn build(self) -> Result<Full, BuilderError> {
        let root = Root::try_from(self.root)
            .map_err(|e| BuilderError::ParsingRootCommand(e.to_string()))?;
        let sub =
            Sub::try_from(self.sub).map_err(|e| BuilderError::ParsingSubCommand(e.to_string()))?;

        let valid = root.valid_subcommands();
        if !valid.contains(&sub) {
            return Err(BuilderError::InvalidSubCommand { root, sub, valid });
        }

        Ok(Full { root, sub })
    }
}
