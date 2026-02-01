use std::{
    error::Error,
    fmt::{Display, Formatter},
    fs::{File, create_dir_all},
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

fn init(root_path: std::path::PathBuf) -> Result<(), InitFilesError> {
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

#[cfg(test)]
mod tests {
    use std::os::unix::ffi::OsStringExt;
    use std::path::PathBuf;

    use crate::file::{InitFilesError, init};

    #[test]
    fn test_init() {
        let tmp = std::env::temp_dir();
        if let Err(e) = init(tmp) {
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
}
