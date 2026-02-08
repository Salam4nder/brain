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

        if !root.has_subcommand(&sub) {}

        Ok(Full { root, sub })
    }
}

#[derive(Debug)]
pub enum BuilderError {
    ParsingRootCommand(String),
    ParsingSubCommand(String),
    InvalidSubCommand { root: String, sub: String },
}

impl std::fmt::Display for BuilderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BuilderError::ParsingRootCommand(s) => write!(f, "parsing root command, {s}"),
            BuilderError::ParsingSubCommand(s) => write!(f, "parsing sub command, {s}"),
            BuilderError::InvalidSubCommand { root, sub } => {
                write!(f, "{sub} is not a valid sub-command for {root}")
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

impl Root {
    fn has_subcommand(&self, sub: &Sub) -> bool {
        match self {
            Root::Todo => {
                (matches!(sub, Sub::New) | matches!(sub, Sub::List) | matches!(sub, Sub::None))
            }
            Root::Note => false,
            Root::Help => false,
        }
    }
}

#[derive(Debug)]
pub enum Sub {
    None,
    List,
    New,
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
