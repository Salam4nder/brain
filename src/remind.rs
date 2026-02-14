use std::process::Command;

pub struct RemindParams {
    pub title: String,
    pub desc: String,
    pub notification_delay_secs: u64,
    pub is_static: bool,
}

pub fn remind(params: RemindParams) -> Result<(), String> {
    if !notify_send_is_installed() {
        return Err("The `remind` command requires `notify-send` to be installed.".into());
    }
    dbg!("hello");

    let delay = params.notification_delay_secs.to_string();
    let notify_cmd = if params.is_static {
        format!(
            "sleep {} && notify-send '{}' '{}'",
            delay, params.title, params.desc
        )
    } else {
        format!(
            "sleep {} && notify-send -t 10000 '{}' '{}'",
            delay, params.title, params.desc
        )
    };

    Command::new("sh")
        .arg("-c")
        .arg(notify_cmd + " &")
        .spawn()
        .map_err(|e| e.to_string())?;

    Ok(())
}

fn notify_send_is_installed() -> bool {
    Command::new("notify-send").arg("--help").output().is_ok()
}
