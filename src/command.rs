#[derive(Debug)]
pub enum Kind {
    Todo,
    Note,
    Unknown,
}

impl<T: AsRef<str>> From<T> for Kind {
    fn from(value: T) -> Self {
        match value.as_ref() {
            "todo" => Kind::Todo,
            "note" => Kind::Note,
            _ => Kind::Unknown,
        }
    }
}
