use std::{
    error::Error,
    fmt::{Display, Formatter},
    fs::{File, create_dir_all},
    io::{BufRead, BufReader, Write},
    path::PathBuf,
};

pub const DEFAULT_ROOT_DIRECTORY_NAME: &str = ".brain";
const DEFAULT_NOTE_DIRECTORY: &str = "note";
const DEFAULT_TODO_DIRECTORY: &str = "todo";
const DEFAULT_TODO_FILE: &str = "todo.txt";

struct Structure {
    root_path: PathBuf,
    todo_path: PathBuf,
    notes_path: PathBuf,
}

impl Structure {
    /// Initializes the root directory with all necessary files.
    ///
    /// # Errors
    ///
    /// [`InitFilesError::PathError`] is returned if we can't parse the `root_path` to an str.
    /// [`InitFilesError::IoError`] is returned if we can't create any of the necessary directories.
    pub fn try_new(root_path: PathBuf) -> Result<Self, InitFilesError> {
        let mut todo_path = PathBuf::from(&root_path);
        todo_path.push(DEFAULT_TODO_DIRECTORY);
        if !std::fs::exists(&todo_path).map_err(|e| InitFilesError::IoError(e))? {
            create_dir_all(&todo_path).map_err(|e| InitFilesError::IoError(e))?;
            todo_path.push(DEFAULT_TODO_FILE);
            File::create_new(&todo_path).map_err(|e| InitFilesError::IoError(e))?;
            println!("Created ~/{}", &todo_path.display());
        };

        let mut notes_path = PathBuf::from(&root_path);
        if !std::fs::exists(&notes_path).map_err(|e| InitFilesError::IoError(e))? {
            notes_path.push(DEFAULT_NOTE_DIRECTORY);
            println!("Created ~/{}", &notes_path.display());
        }

        Ok(Self {
            root_path,
            todo_path,
            notes_path,
        })
    }
}

#[derive(Debug)]
enum InitFilesError {
    IoError(std::io::Error),
    PathError(String),
}

impl Display for InitFilesError {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        match self {
            InitFilesError::IoError(e) => write!(f, "writing file, {e}"),
            InitFilesError::PathError(e) => write!(f, "path is invalid, {e}"),
        }
    }
}

impl Error for InitFilesError {}

fn append_todo(root_path: PathBuf, todo: &str) -> Result<(), std::io::Error> {
    let mut path = PathBuf::from(root_path);
    path.push(DEFAULT_TODO_DIRECTORY);
    path.push(DEFAULT_TODO_FILE);
    let mut file = std::fs::File::options().append(true).open(path)?;
    writeln!(&mut file, "{todo}")?;
    Ok(())
}

fn read_todos(root_path: PathBuf) -> Result<Vec<String>, std::io::Error> {
    let mut path = PathBuf::from(root_path);
    path.push(DEFAULT_TODO_DIRECTORY);
    path.push(DEFAULT_TODO_FILE);
    // TODO: io copy?
    let file = std::fs::File::open(path)?;
    let reader = BufReader::new(file);
    reader.lines().collect()
}

#[cfg(test)]
mod tests {
    use rand::prelude::*;
    use std::os::unix::ffi::OsStringExt;
    use std::path::PathBuf;

    use crate::file::{InitFilesError, Structure, append_todo, read_todos};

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
    fn test_init() {
        if let Err(e) = Structure::try_new(tmp_dir()) {
            dbg!(e);
        };
    }

    #[test]
    fn test_read_todos() {
        let tmp = tmp_dir();
        if let Err(e) = Structure::try_new(tmp.clone()) {
            dbg!(e);
        };
        if let Err(e) = append_todo(tmp.clone(), "one") {
            dbg!(e);
        };
        if let Err(e) = append_todo(tmp.clone(), "two") {
            dbg!(e);
        };
        if let Err(e) = read_todos(tmp) {
            dbg!(e);
        };
    }
}
