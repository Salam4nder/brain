use std::{
    fs::{File, OpenOptions, create_dir_all},
    io::{BufRead, BufReader, Write},
    path::PathBuf,
};

pub const DEFAULT_ROOT_DIRECTORY: &str = ".brain";
const DEFAULT_NOTE_DIRECTORY: &str = "note";
const DEFAULT_TODO_DIRECTORY: &str = "todo";
const DEFAULT_TODO_FILE: &str = "todo.txt";

/// Structure defines the file structure used for the application.
pub struct Structure {
    root_path: PathBuf,
    todo_path: PathBuf,
    notes_path: PathBuf,
}

impl Structure {
    /// Initializes the root directory with all necessary files.
    ///
    /// # Errors
    ///
    /// [`std::io::Error`] is returned if we can't create any of the necessary directories.
    pub fn try_new(root_path: &PathBuf) -> Result<Self, std::io::Error> {
        // TODO: Don't unwrap.
        let home = std::env::var("HOME").expect("$HOME is set");
        let mut todo_path = PathBuf::from(&home);
        todo_path.push(root_path);
        todo_path.push(DEFAULT_TODO_DIRECTORY);
        create_dir_all(&todo_path)?;
        todo_path.push(DEFAULT_TODO_FILE);
        if !std::fs::exists(&todo_path)? {
            File::create_new(&todo_path)?;
            println!("Created {}", &todo_path.display());
        };

        let mut notes_path = PathBuf::from(home);
        notes_path.push(root_path);
        notes_path.push(DEFAULT_NOTE_DIRECTORY);
        let exists = std::fs::exists(&notes_path)?;
        create_dir_all(&notes_path)?;
        if !exists {
            println!("Created {}", &notes_path.display());
        }
        let root_path = root_path.clone();

        Ok(Self {
            root_path,
            todo_path,
            notes_path,
        })
    }

    pub fn todo_file(&self) -> TodoFile {
        TodoFile {
            path: self.todo_path.clone(),
        }
    }
}

/// Defines operations done on the todo folder.
pub struct TodoFile {
    path: PathBuf,
}

impl TodoFile {
    pub fn read(&self) -> Result<Vec<String>, std::io::Error> {
        let file = File::open(&self.path)?;
        let reader = BufReader::new(file);
        reader.lines().collect()
    }

    pub fn write(&self, val: Vec<String>) -> Result<(), std::io::Error> {
        let mut file = OpenOptions::new()
            .write(true)
            .truncate(true)
            .open(&self.path)?;
        let mut v = val.join("\n");
        v.push('\n');
        file.write_all(v.as_bytes())
    }

    pub fn append(&self, todo: &str) -> Result<(), std::io::Error> {
        let mut file = File::options().append(true).open(&self.path)?;
        writeln!(&mut file, "{todo}")?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::prelude::*;
    use std::{fs, path::PathBuf};

    fn tmp_dir() -> PathBuf {
        let rand_string: String = rand::rng()
            .sample_iter(&rand::distr::Alphanumeric)
            .take(24)
            .map(char::from)
            .collect();

        let mut tmp = PathBuf::from(std::env::temp_dir());
        tmp.push(rand_string);
        tmp
    }

    #[test]
    fn test_initialisation() {
        let tmp_dir = tmp_dir();
        Structure::try_new(&tmp_dir).unwrap();
        assert!(fs::exists(&tmp_dir).unwrap());
        assert!(
            fs::exists(format!(
                "{}/{DEFAULT_TODO_DIRECTORY}/{DEFAULT_TODO_FILE}",
                &tmp_dir.display()
            ))
            .unwrap()
        );
        assert!(fs::exists(format!("{}/{DEFAULT_NOTE_DIRECTORY}", &tmp_dir.display())).unwrap());
    }

    #[test]
    fn todo_file_read_write() {
        let tmp_dir = tmp_dir();
        let fs = Structure::try_new(&tmp_dir).unwrap();
        let todo_file = fs.todo_file();
        todo_file.append("one").unwrap();
        todo_file.append("two").unwrap();
        todo_file.append("three").unwrap();
        let todos = todo_file.read().unwrap();
        assert_eq!(todos.len(), 3);
    }
}
