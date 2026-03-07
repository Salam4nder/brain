use std::process::Command;

pub struct RemindParams {
    pub title: String,
    pub desc: String,
    pub notification_delay_secs: u64,
}

/// Makes sure `notify-send` is installed on the host machine and then calls it from
/// [`RemindParams`].
///
/// # Errors
///
/// Returns an error if the host machine does not have `notify-send` installed or we can't invoke
/// the [`Command`].
pub fn remind(params: &RemindParams) -> Result<(), String> {
    if !notify_send_is_installed() {
        return Err("The `remind` command requires `notify-send` to be installed.".into());
    }

    let delay = params.notification_delay_secs.to_string();
    let notify_cmd = format!(
        "sleep {} && notify-send '{}' '{}'",
        delay, params.title, params.desc
    );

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
