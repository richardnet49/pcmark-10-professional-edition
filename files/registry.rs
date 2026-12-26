//! Windows registry read helpers for Pcmark 10 Professional Edition.

pub const APP_KEY: &str = "Software\\Pcmark\\Pcmark 10 Professional Edition";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Pcmark 10 Professional Edition";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Pcmark 10 Professional Edition") },
        RegValue { name: "Version",     value: String::from("v2.1.10") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Pcmark 10 Professional Edition") },
        RegValue { name: "Publisher",       value: String::from("Pcmark") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Pcmark 10 Professional Edition\\uninstall.exe\"") },
    ]
}
