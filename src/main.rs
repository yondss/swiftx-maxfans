#![windows_subsystem = "windows"]

use std::env;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;
use std::thread;
use std::time::Duration;
use winreg::enums::*;
use winreg::RegKey;

const CREATE_NO_WINDOW: u32 = 0x08000000;

fn get_ec_probe_path() -> Option<PathBuf> {
    let exe_path = env::current_exe().ok()?;
    let exe_dir = exe_path.parent()?;
    Some(exe_dir.join("ecprobe").join("ec-probe.exe"))
}

fn run_ec_probe(register: &str, value: &str) {
    if let Some(ec_probe) = get_ec_probe_path() {
        let _ = Command::new(ec_probe)
            .args(["write", register, value])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
    }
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
                // Saat game mulai berjalan
                run_ec_probe("034", "008");
            } else if current_id == 0 && last_id != 0 {
                // Saat sesi game berakhir
                run_ec_probe("034", "000");
            }

            last_id = current_id;
        }

        thread::sleep(Duration::from_secs(2));
    }
}
