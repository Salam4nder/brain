#![allow(dead_code)]
#![allow(unused)]
use std::io::BufRead;

use crate::command::{
    Help, MSG_HELP_ALL, MSG_HELP_NOTE, MSG_HELP_TODO, RootCommand, SubCommand, Todo,
};

mod command;
mod file;
mod todo;

static mut DEBUG: bool = false;

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().collect();
    // if args.len() < 2 {
    //     return Err("len is not 3".into());
    // }
    for arg in &args {
        println!("got : {arg}");
    }

    if is_debug_mode() {
        unsafe { DEBUG = true };
        if let Some(v) = &args.get(1)
            && *v == "purge"
        {
            purge();
        }
    }
    let file_structure =
        file::Structure::try_new(&std::path::PathBuf::from(file::DEFAULT_ROOT_DIRECTORY))
            .map_err(|e| e.to_string())?;

    let mut cmd_bulider = command::Builder::new();
    if let Some(root_cmd) = &args.get(1) {
        cmd_bulider = cmd_bulider.root(root_cmd);
    };
    if let Some(sub_command) = &args.get(2) {
        cmd_bulider = cmd_bulider.sub(sub_command);
    };
    if let Some(argument) = &args.get(3) {
        cmd_bulider = cmd_bulider.arg(argument);
    };
    let cmd = cmd_bulider.build().map_err(|e| e.to_string())?;

    let (root, sub, arg) = (&cmd.root, &cmd.sub, &cmd.arg);
    dbg!(root);
    dbg!(sub);
    match (root, sub) {
        (RootCommand::Help, SubCommand::ValidHelpCommands(Help::Empty)) => {
            println!("{}", MSG_HELP_ALL)
        }
        (RootCommand::Help, SubCommand::ValidHelpCommands(Help::Note)) => {
            println!("{}", MSG_HELP_NOTE)
        }
        (RootCommand::Help, SubCommand::ValidHelpCommands(Help::Todo)) => {
            println!("{}", command::MSG_HELP_TODO)
        }
        (RootCommand::Todo, SubCommand::ValidTodoCommands(Todo::New(todo))) => {
            let todo_file = file_structure.todo_file();
            todo_file.append(todo).map_err(|e| e.to_string())?;
        }
        (RootCommand::Todo, SubCommand::ValidTodoCommands(Todo::List)) => {
            let todo_file = file_structure.todo_file();
            let raw_todos = todo_file.read().map_err(|e| e.to_string())?;
            let mut todos = todo::Todos::new();
            todos.extend(raw_todos);
            println!("{todos}");
        }
        (RootCommand::Todo, SubCommand::ValidTodoCommands(Todo::Remove)) => {
            let todo_file = file_structure.todo_file();
            let raw_todos = todo_file.read().map_err(|e| e.to_string())?;
            let mut todos = todo::Todos::new();
            todos.extend(raw_todos);
            let matches: Vec<String> = todos
                .clone()
                .iter()
                .filter(|v| v.contains(arg))
                .map(|v| v.clone())
                .collect();
            println!("Matched the following TODOs based on your argument, confirm? [y/n]");
            for v in matches {
                println!("{v}");
            }

            let mut stdin = std::io::stdin();
            let mut buf = String::new();
            stdin.read_line(&mut buf).map_err(|e| e.to_string())?;
            let buf = buf.trim();
            if buf == "yes" || buf == "y" {
                todos.retain(|v| !v.contains(arg));
                todo_file.write(todos.to_vec()).map_err(|e| e.to_string())?;
            }
        }
        (RootCommand::Todo, SubCommand::ValidTodoCommands(Todo::Clear)) => {
            let todo_file = file_structure.todo_file();
            todo_file.write(vec![]).map_err(|e| e.to_string())?;
        }
        _ => unimplemented!(),
    }

    Ok(())
}

// Helper function used for development.
fn purge() {
    std::fs::remove_dir_all(std::path::PathBuf::from(file::DEFAULT_ROOT_DIRECTORY)).unwrap()
}

fn is_debug_mode() -> bool {
    std::env::var("RUST_LOG")
        .unwrap_or_default()
        .to_string()
        .to_ascii_lowercase()
        == "debug"
}
