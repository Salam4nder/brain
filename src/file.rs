/// Module file handles all underlying file I/O.
/// This module expects that all input arguments are valid, since we validate them in the parsing
/// layer (see command.rs).
use std::{
    fs::{File, OpenOptions, create_dir, create_dir_all, remove_dir, remove_file},
    io::{Error, Read, Write},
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
    pub fn try_new(root_path: impl AsRef<Path>) -> Result<Self, Error> {
        let mut todo_file_path = PathBuf::from(root_path.as_ref())
            .join(DEFAULT_ROOT_DIRECTORY)
            .join(DEFAULT_TODO_DIRECTORY);
        create_dir_all(&todo_file_path)?;
        todo_file_path.push(DEFAULT_TODO_FILE);
        if !std::fs::exists(&todo_file_path)? {
            File::create_new(&todo_file_path)?;
            println!("Created {}", &todo_file_path.display());
        }

        let notes_dir_path = PathBuf::from(root_path.as_ref())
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

/// Common parameters used in find functions.
pub struct FindParams<'a> {
    pub needle: &'a str,
    pub case_sensitive: bool,
    pub path: &'a Path,
}

impl TodoFile {
    /// Read the TODOs and write them to `buf`.
    ///
    /// # Errors
    ///
    /// [`std::io::Error`] if we can't open the file.
    pub fn read_all(&self, buf: &mut dyn std::io::Write) -> Result<(), Error> {
        let mut file = File::open(&self.path)?;
        std::io::copy(&mut file, buf)?;
        Ok(())
    }

    /// Write `todos` to the [`TodoFile`]. They are separated with newlines, i.e '\n', internally.
    ///
    /// # Errors
    ///
    /// [`std::io::Error`] if we can't write to the file.
    pub fn write_all_truncate(&self, todos: &[String]) -> Result<(), Error> {
        write_lines_truncated(todos, &self.path)
    }

    /// Append a `todo` to the [`TodoFile`].
    ///
    /// # Errors
    ///
    /// [`std::io::Error`] if we can't open the file.
    pub fn append(&self, todo: &str) -> Result<(), Error> {
        let mut file = File::options().append(true).open(&self.path)?;
        writeln!(&mut file, "{todo}")?;
        Ok(())
    }

    /// Returns a tuple of `(todos_without_needle, removed_needles)`.
    ///
    /// # Errors
    ///
    /// [`std::io::Error`] if we can't open the file.
    pub fn strip_needle_from_todos(
        &self,
        needle: &str,
    ) -> Result<(Vec<String>, Vec<String>), Error> {
        strip_needle_from_file(&FindParams {
            needle,
            case_sensitive: false,
            path: &self.path,
        })
    }
}

/// Path to the note directory.
pub struct NoteDir {
    path: PathBuf,
}

impl NoteDir {
    /// Append a note to the specified path inside of the note directory.
    ///
    /// # Errors
    ///
    /// Returns [`std::io::Error`] if we can't perform the underlying file operations.
    pub fn append(&self, note: &str, path: impl AsRef<Path>) -> Result<(), Error> {
        let (directory_path, _) = path
            .as_ref()
            .to_str()
            .ok_or(Error::other("path can't be empty"))?
            .split_once('/')
            .ok_or(Error::other("path must be in the form of `directory/file`"))?;
        let directory_path = PathBuf::from(&self.path).join(directory_path);
        if !std::fs::exists(&directory_path)? {
            create_dir(&directory_path)?;
        }

        let file_exists = std::fs::exists(path.as_ref())?;
        let mut file = File::options()
            .append(true)
            .create(true)
            .open(self.path.join(path.as_ref()))?;
        if !file_exists {
            println!("Created {}", path.as_ref().display());
        }

        writeln!(&mut file, "{note}")?;
        Ok(())
    }

    /// Reads a note file and writes it to `buf`.
    ///
    /// # Errors
    ///
    /// Returns [`std::io::ErrorKind::NotFound`] if we can't find the given file or
    /// [`std::io::Error`] on failed writes or reads.
    pub fn read_all(&self, buf: &mut dyn Write, path: impl AsRef<Path>) -> Result<(), Error> {
        let path = PathBuf::from(&self.path).join(path);

        let mut f = File::open(path)?;
        std::io::copy(&mut f, buf)?;
        Ok(())
    }

    /// Finds lines in the note directory that matches `query` and writes them to `buf`.
    ///
    /// # Errors
    ///
    /// Returns [`std::io::Error`] if we fail to visit the directories or files or
    /// if we fail to [`std::io::copy()`].
    pub fn find_lines_recursive(
        &self,
        needle: &str,
        case_sensitive: bool,
        buf: &mut dyn Write,
    ) -> Result<(), Error> {
        let out = find_lines_recursive(&FindParams {
            needle,
            case_sensitive,
            path: &self.path,
        })?;
        let mut reader = std::io::Cursor::new(out.join("\n"));
        std::io::copy(&mut reader, buf)?;
        Ok(())
    }

    /// Returns a tuple of `(note_without_needle, removed_needles)`.
    ///
    /// # Errors
    ///
    /// [`std::io::Error`] if we can't open the file.
    pub fn strip_needle_from_note(
        &self,
        params: &FindParams,
    ) -> Result<(Vec<String>, Vec<String>), Error> {
        strip_needle_from_file(&FindParams {
            needle: params.needle,
            case_sensitive: params.case_sensitive,
            path: &self.path.join(params.path),
        })
    }

    /// Truncate a note by writing `lines` to `path`.
    ///
    /// # Errors
    ///
    /// [`std::io::Error`] if we can't write to the file.
    pub fn write_lines_truncated(
        &self,
        path: impl AsRef<Path>,
        lines: &[String],
    ) -> Result<(), Error> {
        write_lines_truncated(lines, &self.path.join(path))
    }

    /// Remove a file from the notes directory.
    /// If it was the only file in that directory, also remove the directory.
    ///
    /// # Errors
    ///
    /// [`std::io::Error`] if:
    /// * File does not exist.
    /// * User has no permission to remove the file.
    /// * Path leads to a directory.
    pub fn remove_file(&self, path: impl AsRef<Path>) -> Result<(), Error> {
        let mut path = self.path.join(path);
        remove_file(&path)?;
        path.pop();
        if std::fs::read_dir(&path)?.next().is_none() {
            return remove_dir(path);
        }
        Ok(())
    }

    ///  Recursively walk the note directories and print them to stdout.
    ///
    ///  # Errors
    ///
    /// [`std::io::Error`] if we can't read any of the directories.
    pub fn print(&self) -> Result<(), Error> {
        walk(&mut PrintOp {}, &self.path)
    }
}

/// Truncate the file by writing `lines` to `path`.
///
/// # Errors
///
/// [`std::io::Error`] if we can't write to the file.
fn write_lines_truncated(lines: &[String], path: impl AsRef<Path>) -> Result<(), Error> {
    let mut file = OpenOptions::new().write(true).truncate(true).open(path)?;
    let mut v = lines.join("\n");
    v.push('\n');
    file.write_all(v.as_bytes())
}

/// Returns the contents of `path`.
///
/// # Errors
///
/// Returns [`std::io::Error`] if we fail to read the file to string.
fn read_all(path: impl AsRef<Path>) -> Result<String, Error> {
    let mut file = File::open(path)?;
    let mut out = String::new();
    file.read_to_string(&mut out)?;
    Ok(out)
}

/// Returns a tuple of `(lines_without_needle, and lines_matching_needle)`.
///
/// # Errors
///
/// [`std::io::Error`] if we can't open the file.
fn strip_needle_from_file(params: &FindParams) -> Result<(Vec<String>, Vec<String>), Error> {
    let predicate = |s: &str| -> bool {
        if params.case_sensitive {
            s.to_ascii_lowercase()
                .contains(&params.needle.to_ascii_lowercase())
        } else {
            s.contains(params.needle)
        }
    };

    let mut candidates: Vec<String> = vec![];
    let list = read_all(params.path)?
        .lines()
        .filter(|v| {
            if predicate(v) {
                candidates.push(v.to_string());
            }
            !predicate(v)
        })
        .map(ToString::to_string)
        .collect();

    Ok((list, candidates))
}

/// Visits all files in `path` to find notes matching `query`.
///
/// # Errors
///
/// Returns [`std::io::Error`] if we fail to visit the directories or files.
fn find_lines_recursive(params: &FindParams) -> Result<Vec<String>, Error> {
    let mut out = vec![];
    walk(
        &mut FindOp {
            query: params.needle,
            case_sensitive: params.case_sensitive,
            out: &mut out,
        },
        params.path,
    )?;
    Ok(out)
}

/// Recursively walks all directories and their files in notes
/// and performs [`WalkOp`].
///
/// # Errors
///
/// [`std::io::Error`] if we can't read any of the directories in `path`.
fn walk(walk_op: &mut dyn WalkOp, path: impl AsRef<Path>) -> Result<(), Error> {
    if path.as_ref().is_dir() {
        for dir in std::fs::read_dir(path)? {
            let dir = dir?;
            let path = dir.path();
            if path.is_dir() {
                walk_op.dir_op(&path)?;
                walk(walk_op, path)?;
            } else {
                walk_op.file_op(&path)?;
            }
        }
    }
    Ok(())
}

/// Used in recursive file traversing.
/// Defines what operations to perform on files and directories respectively.
trait WalkOp {
    fn dir_op(&mut self, path: &Path) -> Result<(), Error>;
    fn file_op(&mut self, path: &Path) -> Result<(), Error>;
}

/// Implements [`WalkOp`].
/// Simply prints visited directories and files.
struct PrintOp {}

impl WalkOp for PrintOp {
    fn dir_op(&mut self, path: &Path) -> Result<(), Error> {
        let path: PathBuf = PathBuf::from(path).iter().rev().take(1).collect();
        println!("{}", path.display());
        Ok(())
    }

    fn file_op(&mut self, path: &Path) -> Result<(), Error> {
        let path: PathBuf = PathBuf::from(path).iter().rev().take(1).collect();
        println!("\t{}", path.display());
        Ok(())
    }
}

/// Implements [`WalkOp`].
/// Finds note files matching `query` and pushes them to `out`.
/// No-op on directories.
struct FindOp<'a> {
    query: &'a str,
    case_sensitive: bool,
    out: &'a mut Vec<String>,
}

impl WalkOp for FindOp<'_> {
    fn dir_op(&mut self, _: &Path) -> Result<(), Error> {
        Ok(())
    }

    fn file_op(&mut self, path: &Path) -> Result<(), Error> {
        let buf = std::fs::read_to_string(path)?;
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
    fn test_initialisation() {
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
    fn test_todo_read_all() {
        let tmp_dir = tmp_dir();
        let todo_file = RootDirectory::try_new(&tmp_dir.path).unwrap().todo_file();
        let mut f = std::fs::File::options()
            .write(true)
            .open(&todo_file.path)
            .unwrap();
        f.write_all(b"one\n").unwrap();
        f.write_all(b"two\n").unwrap();
        f.write_all(b"three\n").unwrap();

        let mut buf = vec![];
        todo_file.read_all(&mut buf).unwrap();
        let todos: Vec<String> = String::from_utf8(buf)
            .unwrap()
            .lines()
            .map(ToString::to_string)
            .collect();
        assert_eq!(todos.len(), 3);
    }

    #[test]
    fn test_todo_append() {
        let tmp_dir = tmp_dir();
        let todo_file = RootDirectory::try_new(&tmp_dir.path).unwrap().todo_file();
        todo_file.append("one").unwrap();
        todo_file.append("two").unwrap();
        todo_file.append("three").unwrap();

        let mut buf = String::new();
        File::open(&todo_file.path)
            .unwrap()
            .read_to_string(&mut buf)
            .unwrap();

        let todos: Vec<String> = buf.lines().map(ToString::to_string).collect();
        assert_eq!(todos.len(), 3);
    }

    #[test]
    fn test_todo_write_all_truncate() {
        let tmp_dir = tmp_dir();
        let todo_file = RootDirectory::try_new(&tmp_dir.path).unwrap().todo_file();
        todo_file
            .write_all_truncate(&["one".into(), "two".into(), "three".into()])
            .unwrap();
        let mut buf = String::new();
        File::open(&todo_file.path)
            .unwrap()
            .read_to_string(&mut buf)
            .unwrap();

        let todos: Vec<String> = buf.lines().map(ToString::to_string).collect();
        assert_eq!(todos.len(), 3);
    }

    #[test]
    fn test_todo_strip_needle_from_file() {
        let tmp_dir = tmp_dir();
        let todo_file = RootDirectory::try_new(&tmp_dir.path).unwrap().todo_file();
        todo_file
            .write_all_truncate(&["one".into(), "one_two".into(), "two".into(), "three".into()])
            .unwrap();

        let (new_list, candidates) = todo_file.strip_needle_from_todos("one").unwrap();
        assert!(!new_list.is_empty());
        assert!(!candidates.is_empty());
        assert_eq!(new_list.len(), 2);
        assert_eq!(candidates.len(), 2);
    }

    #[test]
    fn test_note_append() {
        let tmp_dir = tmp_dir();
        let fs = RootDirectory::try_new(&tmp_dir.path).unwrap();
        let note_dir = fs.note_dir();

        note_dir
            .append("burial - comafields", Path::new("music/songs.txt"))
            .unwrap();

        let res = note_dir.append("burial - comafields", Path::new("songs.txt"));
        assert!(res.is_err());

        let res = note_dir.append("burial - comafields", Path::new("research"));
        assert!(res.is_err());
    }

    #[test]
    fn test_note_read_all() {
        let tmp_dir = tmp_dir();
        let note_dir = RootDirectory::try_new(&tmp_dir.path).unwrap().note_dir();
        let path = note_dir.path.join("music");
        create_dir(&path).unwrap();
        let path = path.join("songs.txt");
        std::fs::File::create_new(&path).unwrap();

        let mut f = File::options().write(true).open(&path).unwrap();
        f.write_all(b"one\n").unwrap();
        f.write_all(b"two\n").unwrap();
        let mut buf = [0u8; 1024];
        note_dir.read_all(&mut buf.as_mut_slice(), &path).unwrap();
        assert!(!buf.is_empty());

        let bad_path = Path::new("music/ass.txt");
        let mut buf = [0u8; 1024];
        let res = note_dir.read_all(&mut buf.as_mut_slice(), bad_path);
        assert!(matches!(
            res.err().unwrap().kind(),
            std::io::ErrorKind::NotFound
        ));
    }

    #[test]
    fn test_note_find_lines_recursive() {
        let tmp_dir = tmp_dir();
        let note_dir = RootDirectory::try_new(&tmp_dir.path).unwrap().note_dir();
        let mut path = note_dir.path.join("music");
        create_dir(&path).unwrap();
        path.push("songs.txt");
        File::create_new(&path).unwrap();
        let mut f = File::options().write(true).open(&path).unwrap();
        f.write_all(b"burial - comafields").unwrap();

        path.pop();
        path.pop();
        path.push("health");
        create_dir(&path).unwrap();
        path.push("dying.txt");
        std::fs::File::create_new(&path).unwrap();
        let mut f = File::options().write(true).open(&path).unwrap();
        f.write_all(b"how coma affects relatives").unwrap();

        let mut buf = [0u8; 1024];
        note_dir
            .find_lines_recursive("coma", false, &mut buf.as_mut_slice())
            .unwrap();
        let buf = std::str::from_utf8(&buf).unwrap();
        assert!(buf.contains("coma"));
    }

    #[test]
    fn test_note_strip_needle_from_file() {
        let tmp_dir = tmp_dir();
        let note_dir = RootDirectory::try_new(&tmp_dir.path).unwrap().note_dir();
        let mut path = note_dir.path.join("music");
        create_dir(&path).unwrap();
        path.push("songs.txt");
        File::create_new(&path).unwrap();
        let mut f = File::options().read(true).write(true).open(&path).unwrap();
        f.write_all(b"burial - comafields\n").unwrap();
        f.write_all(b"affects\n").unwrap();
        f.write_all(b"relatives\n").unwrap();
        f.write_all(b"how coma affects relatives\n").unwrap();
        let (new_list, candidates) = note_dir
            .strip_needle_from_note(&FindParams {
                needle: "coma",
                case_sensitive: false,
                path: Path::new("music/songs.txt"),
            })
            .unwrap();
        assert!(!new_list.is_empty());
        assert!(!candidates.is_empty());
        assert_eq!(new_list.len(), 2);
        assert_eq!(candidates.len(), 2);
        assert!(new_list.contains(&"affects".to_string()));
        assert!(new_list.contains(&"relatives".to_string()));
        assert!(candidates.contains(&"how coma affects relatives".to_string()));
        assert!(candidates.contains(&"burial - comafields".to_string()));
    }

    #[test]
    fn test_note_remove_file() {
        let tmp_dir = tmp_dir();
        let note_dir = RootDirectory::try_new(&tmp_dir.path).unwrap().note_dir();
        let mut path = note_dir.path.join("music");
        create_dir(&path).unwrap();
        path.push("songs.txt");
        File::create_new(&path).unwrap();
        let mut f = File::options().read(true).write(true).open(&path).unwrap();
        f.write_all(b"burial - comafields\n").unwrap();
        f.write_all(b"affects\n").unwrap();

        note_dir.remove_file(&path).unwrap();
        assert!(!std::fs::exists(path).unwrap())
    }
}
