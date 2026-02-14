use std::process::Command;

pub struct RemindParams {
    pub title: String,
    pub desc: String,
    pub notification_delay_secs: u64,
    pub notification_duration_secs: u64,
}

pub fn remind(params: RemindParams) {
    if !notify_send_is_installed() {
        println!("The `remind` command requires `notify-send` to be installed.");
        return;
    }
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(
            params.notification_delay_secs,
        ));

        Command::new("notify-send")
            .arg(params.title)
            .arg(params.desc)
            .arg("-t")
            .arg((params.notification_duration_secs * 1000).to_string())
            .spawn()
            .expect("notify-send command ran");
    });
}

fn notify_send_is_installed() -> bool {
    Command::new("lmao").arg("--help").output().is_ok()
}
