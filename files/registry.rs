//! Windows registry read helpers for Monday Desktop Enterprise.

pub const APP_KEY: &str = "Software\\Monday\\Monday Desktop Enterprise";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Monday Desktop Enterprise";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Monday Desktop Enterprise") },
        RegValue { name: "Version",     value: String::from("v1.7.22") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Monday Desktop Enterprise") },
        RegValue { name: "Publisher",       value: String::from("Monday") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Monday Desktop Enterprise\\uninstall.exe\"") },
    ]
}
