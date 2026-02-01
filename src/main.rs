mod command;
mod file;

static mut DEBUG: bool = false;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    if is_debug_mode() {
        unsafe { DEBUG = true };
    }

    let mut args = std::env::args();
    if args.len() < 3 {
        // TODO: Proper errors.
        return Err("len is not 3".into());
    }
    for arg in args {
        println!("{arg}");
    }
    Ok(())
}

fn is_debug_mode() -> bool {
    std::env::var("RUST_LOG")
        .unwrap_or_default()
        .to_string()
        .to_ascii_uppercase()
        == "debug"
}
