use std::{
    error::Error,
    fmt::{Display, Formatter},
    fs::{File, create_dir_all},
    io::{BufRead, BufReader, Write},
    path::PathBuf,
};

const DEFAULT_ROOT_DIRECTORY_NAME: &str = ".brain";
const DEFAULT_NOTE_DIRECTORY: &str = "note";
const DEFAULT_TODO_DIRECTORY: &str = "todo";
const DEFAULT_TODO_FILE: &str = "todo.txt";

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

/// Initializes the root directory with all necessary files.
///
/// # Errors
///
/// [`InitFilesError::PathError`] is returned if we can't parse the `root_path` to an str.
/// [`InitFilesError::IoError`] is returned if we can't create any of the necessary directories.
fn init(root_path: PathBuf) -> Result<(), InitFilesError> {
    let path_str = root_path
        .to_str()
        .ok_or(InitFilesError::PathError("parsing path to str".to_string()))?;

    println!("Creating {path_str}");
    let mut path = PathBuf::from(&root_path);

    println!("Creating {path_str}/{DEFAULT_NOTE_DIRECTORY}");
    path.push(DEFAULT_NOTE_DIRECTORY);
    create_dir_all(&path).map_err(|e| InitFilesError::IoError(e))?;

    println!("Creating {path:?}/{DEFAULT_TODO_DIRECTORY}/{DEFAULT_TODO_FILE}");
    path.pop();
    path.push(DEFAULT_TODO_DIRECTORY);
    create_dir_all(&path).map_err(|e| InitFilesError::IoError(e))?;
    path.push(DEFAULT_TODO_FILE);
    File::create_new(path).map_err(|e| InitFilesError::IoError(e))?;

    Ok(())
}

fn append_todo(root_path: PathBuf, todo: &str) -> Result<(), Box<dyn Error>> {
    let mut path = PathBuf::from(root_path);
    path.push(DEFAULT_TODO_DIRECTORY);
    path.push(DEFAULT_TODO_FILE);
    let mut file = std::fs::File::options().append(true).open(path)?;
    writeln!(&mut file, "{todo}")?;
    Ok(())
}

fn read_todos(root_path: PathBuf) -> Result<(), Box<dyn Error>> {
    let mut path = PathBuf::from(root_path);
    path.push(DEFAULT_TODO_DIRECTORY);
    path.push(DEFAULT_TODO_FILE);
    // TODO: io copy?
    let file = std::fs::File::open(path)?;
    let reader = BufReader::new(file);
    for line in reader.lines() {
        let _ = dbg!(line);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use rand::prelude::*;
    use std::os::unix::ffi::OsStringExt;
    use std::path::PathBuf;

    use crate::file::{InitFilesError, append_todo, init, read_todos};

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
        if let Err(e) = init(tmp_dir()) {
            dbg!(e);
        };
    }

    #[cfg(unix)]
    #[test]
    fn test_init_with_bad_path_name_returns_path_error() {
        let invalid = std::ffi::OsString::from_vec(vec![0xFF]);
        let result = init(PathBuf::from(invalid));
        assert!(matches!(result, Err(InitFilesError::PathError(..))))
    }

    #[test]
    fn test_read_todos() {
        let tmp = tmp_dir();
        if let Err(e) = init(tmp.clone()) {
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
