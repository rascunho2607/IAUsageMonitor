//! Windows-specific integrations: startup registry key (`HKCU\...\Run`) and OS dark/light theme detection.

#[cfg(windows)]
const RUN_REG_PATH: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
#[cfg(windows)]
const APP_REG_NAME: &str = "AIUsageMonitor";

#[cfg(windows)]
pub fn set_start_with_windows(enabled: bool) -> Result<(), String> {
    use winreg::enums::{HKEY_CURRENT_USER, KEY_WRITE};
    use winreg::RegKey;

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (key, _) = hkcu
        .create_subkey_with_flags(RUN_REG_PATH, KEY_WRITE)
        .map_err(|e| format!("Não foi possível abrir registro de inicialização: {e}"))?;

    if enabled {
        let exe_path = std::env::current_exe()
            .map_err(|e| format!("Não foi possível localizar o executável atual: {e}"))?;
        let cmd = format!("\"{}\" --autostart", exe_path.display());
        key.set_value(APP_REG_NAME, &cmd)
            .map_err(|e| format!("Não foi possível gravar chave de inicialização: {e}"))?;
    } else {
        match key.delete_value(APP_REG_NAME) {
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => {
                return Err(format!(
                    "Não foi possível remover chave de inicialização: {e}"
                ))
            }
        }
    }

    Ok(())
}

#[cfg(windows)]
pub fn is_start_with_windows_enabled() -> bool {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    if let Ok(key) = hkcu.open_subkey(RUN_REG_PATH) {
        let val: Result<String, _> = key.get_value(APP_REG_NAME);
        return val.is_ok();
    }
    false
}

#[cfg(windows)]
pub fn get_windows_system_theme() -> &'static str {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    if let Ok(key) =
        hkcu.open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize")
    {
        if let Ok(apps_use_light) = key.get_value::<u32, _>("AppsUseLightTheme") {
            return if apps_use_light == 0 { "dark" } else { "light" };
        }
    }
    "dark"
}

#[cfg(not(windows))]
pub fn set_start_with_windows(_enabled: bool) -> Result<(), String> {
    Ok(())
}

#[cfg(not(windows))]
pub fn is_start_with_windows_enabled() -> bool {
    false
}

#[cfg(not(windows))]
pub fn get_windows_system_theme() -> &'static str {
    "dark"
}
