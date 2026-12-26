//! Windows registry read helpers for Pcsx Redux Launcher.

pub const APP_KEY: &str = "Software\\Pcsx\\Pcsx Redux Launcher";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Pcsx Redux Launcher";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Pcsx Redux Launcher") },
        RegValue { name: "Version",     value: String::from("v3.0.17") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Pcsx Redux Launcher") },
        RegValue { name: "Publisher",       value: String::from("Pcsx") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Pcsx Redux Launcher\\uninstall.exe\"") },
    ]
}
