#![windows_subsystem = "windows"]

use std::os::windows::process::CommandExt;
use std::process::Command;
use std::thread;
use std::time::Duration;
use winreg::enums::*;
use winreg::RegKey;

const CMD_BEFORE: &str = r"C:\Scripts\sebelum_game.cmd";
const CMD_AFTER: &str = r"C:\Scripts\sesudah_game.cmd";
const CREATE_NO_WINDOW: u32 = 0x08000000;

fn run_cmd(path: &str) {
    let _ = Command::new("cmd")
        .args(["/c", path])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn();
}

fn get_running_app_id(steam_key: &RegKey) -> u32 {
    steam_key.get_value("RunningAppID").unwrap_or(0)
}

fn main() {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let mut last_id: u32 = 0;

    loop {
        if let Ok(steam_key) = hkcu.open_subkey("Software\\Valve\\Steam") {
            let current_id = get_running_app_id(&steam_key);

            if current_id != 0 && last_id == 0 {
                run_cmd(CMD_BEFORE);
            } else if current_id == 0 && last_id != 0 {
                run_cmd(CMD_AFTER);
            }

            last_id = current_id;
        }

        thread::sleep(Duration::from_secs(2));
    }
}
