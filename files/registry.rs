//! Windows registry read helpers for Teamviewer Remote 16.

pub const APP_KEY: &str = "Software\\Teamviewer\\Teamviewer Remote 16";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Teamviewer Remote 16";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Teamviewer Remote 16") },
        RegValue { name: "Version",     value: String::from("v3.4.4") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Teamviewer Remote 16") },
        RegValue { name: "Publisher",       value: String::from("Teamviewer") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Teamviewer Remote 16\\uninstall.exe\"") },
    ]
}
