use std::{fmt::write, ops::Deref};

pub struct Full {
    root: Root,
    sub: Sub,
}

pub struct Builder<'a> {
    root: &'a str,
    sub: &'a str,
}

impl<'a> Builder<'a> {
    pub fn new() -> Self {
        Self {
            root: "help",
            sub: "none",
        }
    }

    pub fn root(mut self, root: &'a str) -> Builder<'a> {
        self.root = root;
        self
    }

    pub fn sub(mut self, sub: &'a str) -> Builder<'a> {
        self.sub = sub;
        self
    }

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

impl std::fmt::Display for BuilderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BuilderError::ParsingRootCommand(s) => write!(f, "parsing root command, {s}"),
            BuilderError::ParsingSubCommand(s) => write!(f, "parsing sub command, {s}"),
            BuilderError::InvalidSubCommand { root, sub, valid } => {
                write!(
                    f,
                    "{sub} is not a valid sub-command for {root}. Try any of these: {valid}"
                )
            }
        }
    }
}

impl std::error::Error for BuilderError {}

#[derive(Debug)]
pub enum Root {
    Todo,
    Note,
    Help,
}

impl std::fmt::Display for Root {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Root::Todo => write!(f, "todo"),
            Root::Note => write!(f, "note"),
            Root::Help => write!(f, "help"),
        }
    }
}

#[derive(Debug)]
struct ValidSubcommands {
    sub_commands: Vec<Sub>,
}

impl ValidSubcommands {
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

impl std::fmt::Display for ValidSubcommands {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let cmds = self
            .sub_commands
            .iter()
            .map(|s| s.to_string())
            .collect::<Vec<String>>()
            .join(" ");
        write!(f, "valid sub-commands are {cmds}")
    }
}

impl Root {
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
            Root::Help => out,
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum Sub {
    None,
    List,
    New,
}

impl std::fmt::Display for Sub {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Sub::None => write!(f, "none"),
            Sub::List => write!(f, "list"),
            Sub::New => write!(f, "new"),
        }
    }
}

impl TryFrom<&str> for Root {
    type Error = String;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value.as_ref() {
            "todo" => Ok(Root::Todo),
            "note" => Ok(Root::Note),
            _ => Err(format!("command '{value}' is unsupported")),
        }
    }
}

impl TryFrom<&str> for Sub {
    type Error = String;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value.as_ref() {
            "ls" => Ok(Sub::List),
            "new" => Ok(Sub::New),
            _ => Err(format!("sub-command '{value}' is insupported")),
        }
    }
}
