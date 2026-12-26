//! Windows registry read helpers for Nordvpn Desktop Mac.

pub const APP_KEY: &str = "Software\\Nordvpn\\Nordvpn Desktop Mac";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Nordvpn Desktop Mac";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Nordvpn Desktop Mac") },
        RegValue { name: "Version",     value: String::from("v3.7.5") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Nordvpn Desktop Mac") },
        RegValue { name: "Publisher",       value: String::from("Nordvpn") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Nordvpn Desktop Mac\\uninstall.exe\"") },
    ]
}
