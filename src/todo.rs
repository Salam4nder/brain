use std::fmt::write;

pub struct Todos(Vec<String>);

impl Todos {
    pub fn new() -> Self {
        Self(Vec::new())
    }
}

impl std::fmt::Display for Todos {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = self.join("\n");
        write!(f, "{s}")
    }
}

impl std::ops::Deref for Todos {
    type Target = Vec<String>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for Todos {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

#[cfg(test)]
mod tests {
    use crate::todo::Todos;

    #[test]
    fn new() {
        let t = Todos::new();
        assert!(t.is_empty())
    }

    #[test]
    fn extend() {
        let example = vec!["todo_one".to_string(), "todo_two".to_string()];
        let mut todos = Todos::new();
        todos.extend(example);
        assert!(!todos.is_empty());
        assert_eq!(todos.len(), 2);
    }
}
