use std::{
    fs::{File, OpenOptions, create_dir, create_dir_all},
    io::{BufRead, BufReader, Write},
    panic::Location,
    path::PathBuf,
};

const DEFAULT_ROOT_DIRECTORY: &str = ".brain";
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
        let mut todo_path = PathBuf::from(&root_path);
        todo_path.push(DEFAULT_ROOT_DIRECTORY);
        todo_path.push(DEFAULT_TODO_DIRECTORY);
        create_dir_all(&todo_path)?;
        todo_path.push(DEFAULT_TODO_FILE);
        if !std::fs::exists(&todo_path)? {
            File::create_new(&todo_path)?;
            println!("Created {}", &todo_path.display());
        };

        let mut notes_path = PathBuf::from(&root_path);
        notes_path.push(DEFAULT_ROOT_DIRECTORY);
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

    /// Return path to the [`TodoFile`].
    pub fn todo_file(&self) -> TodoFile {
        TodoFile {
            path: self.todo_path.clone(),
        }
    }

    /// Return path to the [`NoteDir`].
    pub fn note_dir(&self) -> NoteDir {
        NoteDir {
            path: self.notes_path.clone(),
        }
    }
}

/// Path to the [`TodoFile`].
pub struct TodoFile {
    path: PathBuf,
}

impl TodoFile {
    /// Read the TODOs.
    ///
    /// # Errors
    ///
    /// [`std::io::Error`] if we can't open the file.
    pub fn read(&self) -> Result<Vec<String>, std::io::Error> {
        let file = File::open(&self.path)?;
        let reader = BufReader::new(file);
        reader.lines().collect()
    }

    /// Write `todos` to the [`TodoFile`].
    ///
    /// # Errors
    ///
    /// [`std::io::Error`] if we can't write to the file.
    pub fn write(&self, todos: Vec<String>) -> Result<(), std::io::Error> {
        let mut file = OpenOptions::new()
            .write(true)
            .truncate(true)
            .open(&self.path)?;
        let mut v = todos.join("\n");
        v.push('\n');
        file.write_all(v.as_bytes())
    }

    /// Append a `todo` to the [`TodoFile`].
    ///
    /// # Errors
    ///
    /// [`std::io::Error`] if we can't open the file.
    pub fn append(&self, todo: &str) -> Result<(), std::io::Error> {
        let mut file = File::options().append(true).open(&self.path)?;
        writeln!(&mut file, "{todo}")?;
        Ok(())
    }
}

/// Defines a note in a specified [`NoteLocation`].
pub struct NoteLocation {
    pub file_name: String,
    pub directory_name: String,
}

impl NoteLocation {
    /// Makes sure the given [`NoteLocation`] is valid.
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// * `self.file_name` is empty.
    /// * `self.directory_name` is empty.
    fn valid(&self) -> Result<(), &'static str> {
        if self.file_name.is_empty() {
            return Err("file name is empty");
        }
        if self.directory_name.is_empty() {
            return Err("directory name is empty");
        }
        Ok(())
    }
}

// TODO this should take NoteLocation as well.
/// Defines a [`NoteEntry`] in a specified location.
pub struct NoteEntry {
    pub note: String,
    pub file_name: String,
    pub directory_name: String,
}

impl NoteEntry {
    /// Makes sure the given [`NoteEntry`] is valid.
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// * `self.note` is empty.
    /// * `self.file_name` is empty.
    /// * `self.directory_name` is empty.
    fn valid(&self) -> Result<(), &'static str> {
        if self.note.is_empty() {
            return Err("note line is empty");
        }
        if self.directory_name.is_empty() {
            return Err("note location directory name is empty");
        }
        if self.file_name.is_empty() {
            return Err("note location file name is empty");
        }
        Ok(())
    }
}

/// Path to the note directory.
pub struct NoteDir {
    path: PathBuf,
}

impl NoteDir {
    /// Append a [`NoteEntry`].
    ///
    /// # Errors
    ///
    /// Returns an error if the given [`NoteEntry`] is not valid.
    /// Also returns [`std::io::Error`] if we can't perform the underlying file operations.
    pub fn append(&self, entry: NoteEntry) -> Result<(), Box<dyn std::error::Error>> {
        entry.valid()?;

        let directory_path = PathBuf::from(&self.path).join(&entry.directory_name);
        if !std::fs::exists(&directory_path)? {
            create_dir(&directory_path)?;
            println!("Created {}", &directory_path.display());
        }
        let file_path = directory_path.join(&entry.file_name);
        let file_exists = std::fs::exists(&file_path)?;

        let mut file = File::options().append(true).create(true).open(&file_path)?;

        if !file_exists {
            println!("Created {}", &file_path.display());
        }

        writeln!(&mut file, "{}", entry.note)?;
        Ok(())
    }

    /// Append a [`NoteEntry`].
    ///
    /// # Errors
    ///
    /// Returns an error if the given [`NoteEntry`] is not valid.
    /// Returns [`std::io::ErrorKind::NotFound`] if we can't find the given file.
    pub fn read(&self, location: NoteLocation) -> Result<(), Box<dyn std::error::Error>> {
        location.valid()?;

        let path = PathBuf::from(&self.path)
            .join(location.directory_name)
            .join(location.file_name);

        let mut f = File::open(path)?;
        std::io::copy(&mut f, &mut std::io::stdout())?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::prelude::*;
    use std::{fs, path::PathBuf};

    struct TmpDir {
        path: PathBuf,
    }

    impl Drop for TmpDir {
        fn drop(&mut self) {
            std::fs::remove_dir_all(&self.path).expect("cleaning up tmp dir in file tests")
        }
    }

    fn tmp_dir() -> TmpDir {
        let rand_string: String = rand::rng()
            .sample_iter(&rand::distr::Alphanumeric)
            .take(24)
            .map(char::from)
            .collect();

        let mut path = PathBuf::from(std::env::temp_dir());
        path.push(rand_string);
        TmpDir { path }
    }

    #[test]
    fn initialisation() {
        let tmp_dir = tmp_dir();
        Structure::try_new(&tmp_dir.path).unwrap();
        assert!(fs::exists(&tmp_dir.path).unwrap());
        assert!(
            fs::exists(format!(
                "{}/{DEFAULT_ROOT_DIRECTORY}/{DEFAULT_TODO_DIRECTORY}/{DEFAULT_TODO_FILE}",
                &tmp_dir.path.display()
            ))
            .unwrap()
        );
        assert!(
            fs::exists(format!(
                "{}/{DEFAULT_ROOT_DIRECTORY}/{DEFAULT_NOTE_DIRECTORY}",
                &tmp_dir.path.display()
            ))
            .unwrap()
        );
    }

    #[test]
    fn todo_file_read_write() {
        let tmp_dir = tmp_dir();
        let fs = Structure::try_new(&tmp_dir.path).unwrap();
        let todo_file = fs.todo_file();
        todo_file.append("one").unwrap();
        todo_file.append("two").unwrap();
        todo_file.append("three").unwrap();
        let todos = todo_file.read().unwrap();
        assert_eq!(todos.len(), 3);
    }

    #[test]
    fn note_append() {
        let tmp_dir = tmp_dir();
        let fs = Structure::try_new(&tmp_dir.path).unwrap();
        let note_dir = fs.note_dir();

        note_dir
            .append(NoteEntry {
                note: "burial - comafields".to_string(),
                directory_name: "music".to_string(),
                file_name: "songs.txt".to_string(),
            })
            .unwrap();

        let res = note_dir.append(NoteEntry {
            note: "burial - comafields".to_string(),
            directory_name: "".to_string(),
            file_name: "songs.txt".to_string(),
        });
        assert!(matches!(res, Err(_)));

        let res = note_dir.append(NoteEntry {
            note: "burial - comafields".to_string(),
            directory_name: "research".to_string(),
            file_name: "".to_string(),
        });
        assert!(matches!(res, Err(_)));

        let res = note_dir.append(NoteEntry {
            note: "".to_string(),
            directory_name: "research".to_string(),
            file_name: "file.md".to_string(),
        });
        assert!(matches!(res, Err(_)));
    }
}
