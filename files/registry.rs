//! Windows registry read helpers for Brainworx Bx Refinement.

pub const APP_KEY: &str = "Software\\Brainworx\\Brainworx Bx Refinement";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Brainworx Bx Refinement";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Brainworx Bx Refinement") },
        RegValue { name: "Version",     value: String::from("v1.7.12") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Brainworx Bx Refinement") },
        RegValue { name: "Publisher",       value: String::from("Brainworx") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Brainworx Bx Refinement\\uninstall.exe\"") },
    ]
}
