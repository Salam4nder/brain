use std::{
    fs::{File, OpenOptions, create_dir, create_dir_all},
    io::Write,
    path::{Path, PathBuf},
};

const DEFAULT_ROOT_DIRECTORY: &str = ".brain";
const DEFAULT_NOTE_DIRECTORY: &str = "note";
const DEFAULT_TODO_DIRECTORY: &str = "todo";
const DEFAULT_TODO_FILE: &str = "todo.txt";

/// Defines the root directory and the paths to all relevant sub-directories and files.
pub struct RootDirectory {
    todo_file_path: PathBuf,
    notes_dir_path: PathBuf,
}

impl RootDirectory {
    /// Initializes the root directory with all necessary files.
    ///
    /// # Errors
    ///
    /// [`std::io::Error`] is returned if we can't create any of the necessary directories.
    pub fn try_new(root_path: &PathBuf) -> Result<Self, std::io::Error> {
        let mut todo_file_path = PathBuf::from(&root_path)
            .join(DEFAULT_ROOT_DIRECTORY)
            .join(DEFAULT_TODO_DIRECTORY);
        create_dir_all(&todo_file_path)?;
        todo_file_path.push(DEFAULT_TODO_FILE);
        if !std::fs::exists(&todo_file_path)? {
            File::create_new(&todo_file_path)?;
            println!("Created {}", &todo_file_path.display());
        }

        let notes_dir_path = PathBuf::from(&root_path)
            .join(DEFAULT_ROOT_DIRECTORY)
            .join(DEFAULT_NOTE_DIRECTORY);
        let exists = std::fs::exists(&notes_dir_path)?;
        create_dir_all(&notes_dir_path)?;
        if !exists {
            println!("Created {}", &notes_dir_path.display());
        }

        Ok(Self {
            todo_file_path,
            notes_dir_path,
        })
    }

    /// Return path to the [`TodoFile`].
    pub fn todo_file(&self) -> TodoFile {
        TodoFile {
            path: self.todo_file_path.clone(),
        }
    }

    /// Return path to the [`NoteDir`].
    pub fn note_dir(&self) -> NoteDir {
        NoteDir {
            path: self.notes_dir_path.clone(),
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
    pub fn read(&self, buf: &mut dyn std::io::Write) -> Result<(), std::io::Error> {
        let mut file = File::open(&self.path)?;
        std::io::copy(&mut file, buf)?;
        Ok(())
    }

    /// Write `todos` to the [`TodoFile`].
    ///
    /// # Errors
    ///
    /// [`std::io::Error`] if we can't write to the file.
    pub fn write(&self, todos: &[String]) -> Result<(), std::io::Error> {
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

/// Path to the note directory.
pub struct NoteDir {
    path: PathBuf,
}

impl NoteDir {
    /// Append a note to the specified path.
    ///
    /// # Errors
    ///
    /// Returns [`std::io::Error`] if `entry.note` is empty or if we can't perform the underlying file operations.
    pub fn append(&self, note: &str, path: &Path) -> Result<(), std::io::Error> {
        if note.is_empty() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::Other,
                "note can not be empty",
            ));
        }

        let (directory_path, _) = path
            .to_str()
            .ok_or(std::io::Error::new(
                std::io::ErrorKind::Other,
                "path can't be empty",
            ))?
            .split_once('/')
            .ok_or(std::io::Error::new(
                std::io::ErrorKind::Other,
                "path must be in the form of `directory/file`",
            ))?;
        dbg!(&directory_path);
        let directory_path = PathBuf::from(&self.path).join(directory_path);
        if !std::fs::exists(&directory_path)? {
            create_dir(&directory_path)?;
        }

        let file_exists = std::fs::exists(path)?;
        dbg!(path);
        let mut file = File::options()
            .append(true)
            .create(true)
            .open(self.path.join(path))?;
        if !file_exists {
            println!("Created {}", path.display());
        }

        writeln!(&mut file, "{}", note)?;
        Ok(())
    }

    /// Reads a note file and writes it to `buf`.
    ///
    /// # Errors
    ///
    /// Returns [`std::io::ErrorKind::NotFound`] if we can't find the given file.
    pub fn read(&self, path: &Path, buf: &mut dyn Write) -> Result<(), Box<dyn std::error::Error>> {
        let path = PathBuf::from(&self.path).join(path);

        let mut f = File::open(path)?;
        std::io::copy(&mut f, buf)?;
        Ok(())
    }

    /// Finds lines in the note directory that matches `query` and writes them to `buf`.
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// * `query` is empty.
    /// * [`std::io::Error`] if we encounter an error recursively walking each directory in `note`.
    /// * [`std::io::Error`] if we fail to [`std::io::copy()`].
    pub fn find(
        &self,
        query: &str,
        case_sensitive: bool,
        buf: &mut dyn Write,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let out = self.query_match(query, case_sensitive)?;
        let mut reader = std::io::Cursor::new(out.join("\n"));
        std::io::copy(&mut reader, buf)?;
        Ok(())
    }

    pub fn print(&self) -> Result<(), std::io::Error> {
        walk(&self.path, &mut PrintOp {})
    }

    // TODO: Custom error.
    // TODO: Comment.
    fn query_match(
        &self,
        query: &str,
        case_sensitive: bool,
    ) -> Result<Vec<String>, std::io::Error> {
        // TODO: Uncomment when we have custom error.
        // if query.is_empty() {
        //     return Err("query is empty".into());
        // }

        let mut out = vec![];
        walk(
            &self.path,
            &mut FindOp {
                query,
                case_sensitive,
                out: &mut out,
            },
        )?;
        Ok(out)
    }
}

/// Recursively walks all directories and their files in notes
/// and performs [`WalkOp`].
///
/// # Errors
///
/// [`std::io::Error`] if we can't read any of the directories in `self.path`
fn walk<'a>(path: &Path, walk_op: &mut dyn WalkOp) -> Result<(), std::io::Error> {
    if path.is_dir() {
        for dir in std::fs::read_dir(path)? {
            let dir = dir?;
            let path = dir.path();
            if path.is_dir() {
                walk_op.dir_op(&path)?;
                walk(&path, walk_op)?;
            } else {
                walk_op.file_op(&path)?;
            }
        }
    }
    Ok(())
}

trait WalkOp {
    fn dir_op(&mut self, path: &Path) -> Result<(), std::io::Error>;
    fn file_op(&mut self, path: &Path) -> Result<(), std::io::Error>;
}

struct PrintOp {}

impl WalkOp for PrintOp {
    fn dir_op(&mut self, path: &Path) -> Result<(), std::io::Error> {
        let path: PathBuf = PathBuf::from(path).iter().rev().take(1).collect();
        println!("{path:?}");
        Ok(())
    }

    fn file_op(&mut self, path: &Path) -> Result<(), std::io::Error> {
        let path: PathBuf = PathBuf::from(path).iter().rev().take(1).collect();
        println!("\t{path:?}");
        Ok(())
    }
}

struct FindOp<'a> {
    query: &'a str,
    case_sensitive: bool,
    out: &'a mut Vec<String>,
}

// TODO: Bad design with errors.
impl<'a> WalkOp for FindOp<'a> {
    fn dir_op(&mut self, _: &Path) -> Result<(), std::io::Error> {
        Ok(())
    }

    fn file_op(&mut self, path: &Path) -> Result<(), std::io::Error> {
        let buf = std::fs::read_to_string(&path)?;
        let found: Vec<String> = buf
            .lines()
            .filter(|v| {
                if self.case_sensitive {
                    v.contains(self.query)
                } else {
                    v.to_ascii_lowercase()
                        .contains(self.query.to_ascii_lowercase().as_str())
                }
            })
            .map(ToString::to_string)
            .collect();
        self.out.extend(found);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        path::PathBuf,
        time::{SystemTime, UNIX_EPOCH},
    };

    // xorshift64* step
    fn next_u64(state: &mut u64) -> u64 {
        let mut x = *state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        *state = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    pub fn random_string(len: usize) -> String {
        const CHARSET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";

        // Seed from current time (nanoseconds since epoch)
        let mut state = {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("time went backwards")
                .as_nanos();

            u64::try_from(nanos).expect("timestamp overflowed u64")
        };

        let max = u64::try_from(CHARSET.len()).unwrap();
        let zone = u64::MAX - (u64::MAX % max);

        let mut out = String::with_capacity(len);

        for _ in 0..len {
            let value = loop {
                let x = next_u64(&mut state);
                if x < zone {
                    break x % max;
                }
            };

            let idx = usize::try_from(value).unwrap();
            out.push(char::from(CHARSET[idx]));
        }

        out
    }

    struct TmpDir {
        path: PathBuf,
    }

    impl Drop for TmpDir {
        fn drop(&mut self) {
            std::fs::remove_dir_all(&self.path).expect("cleaning up tmp dir in file tests");
        }
    }

    fn tmp_dir() -> TmpDir {
        let rand_string = random_string(24);

        let mut path = std::env::temp_dir();
        path.push(rand_string);
        TmpDir { path }
    }

    #[test]
    fn initialisation() {
        let tmp_dir = tmp_dir();
        RootDirectory::try_new(&tmp_dir.path).unwrap();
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
        let fs = RootDirectory::try_new(&tmp_dir.path).unwrap();
        let todo_file = fs.todo_file();
        todo_file.append("one").unwrap();
        todo_file.append("two").unwrap();
        todo_file.append("three").unwrap();
        let mut buf = vec![];
        todo_file.read(&mut buf).unwrap();
        let todos: Vec<String> = String::from_utf8(buf)
            .unwrap()
            .lines()
            .map(ToString::to_string)
            .collect();
        assert_eq!(todos.len(), 3);
    }

    #[test]
    fn note_append() {
        let tmp_dir = tmp_dir();
        let fs = RootDirectory::try_new(&tmp_dir.path).unwrap();
        let note_dir = fs.note_dir();

        note_dir
            .append("burial - comafields", &Path::new("music/songs.txt"))
            .unwrap();

        let res = note_dir.append("burial - comafields", &Path::new("songs.txt"));
        assert!(res.is_err());

        let res = note_dir.append("burial - comafields", &Path::new("research"));
        assert!(res.is_err());

        let res = note_dir.append("", &Path::new("research/file.md"));
        assert!(res.is_err());
    }

    #[test]
    fn note_read() {
        let tmp_dir = tmp_dir();
        let fs = RootDirectory::try_new(&tmp_dir.path).unwrap();
        let note_dir = fs.note_dir();

        let path = &Path::new("music/songs.txt");

        note_dir.append("burial - comafields", path).unwrap();

        let mut buf = [0u8; 1024];
        note_dir.read(path, &mut buf.as_mut_slice()).unwrap();
        assert!(!buf.is_empty());

        let bad_path = &Path::new("music/ass.txt");
        let mut buf = [0u8; 1024];
        let res = note_dir.read(bad_path, &mut buf.as_mut_slice());
        let err = res.err().unwrap().downcast::<std::io::Error>().unwrap();
        assert!(matches!(err.kind(), std::io::ErrorKind::NotFound));
    }

    #[test]
    fn note_find() {
        let tmp_dir = tmp_dir();
        let fs = RootDirectory::try_new(&tmp_dir.path).unwrap();
        let note_dir = fs.note_dir();

        note_dir
            .append("burial - comafields", &Path::new("music/songs.txt"))
            .unwrap();

        note_dir
            .append(
                "how coma affects the relatives",
                &Path::new("health/dying.txt"),
            )
            .unwrap();

        let mut buf = [0u8; 1024];
        note_dir
            .find("coma", false, &mut buf.as_mut_slice())
            .unwrap();
        let buf = std::str::from_utf8(&buf).unwrap();
        assert!(buf.contains("coma"));

        let mut buf = [0u8; 1024];
        let res = note_dir.find("", false, &mut buf.as_mut_slice());
        assert!(res.is_err());
    }
}
