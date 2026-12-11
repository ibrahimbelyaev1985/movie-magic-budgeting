//! Windows registry read helpers for Movie Magic Budgeting.

pub const APP_KEY: &str = "Software\\Movie\\Movie Magic Budgeting";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Movie Magic Budgeting";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Movie Magic Budgeting") },
        RegValue { name: "Version",     value: String::from("v1.6.3") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Movie Magic Budgeting") },
        RegValue { name: "Publisher",       value: String::from("Movie") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Movie Magic Budgeting\\uninstall.exe\"") },
    ]
}
