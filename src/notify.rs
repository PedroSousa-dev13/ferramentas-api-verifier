/// Notificação desktop de mudanças de status.
pub(crate) fn notify_changes(summary: &str, body: &str) {
    let mut notification = notify_rust::Notification::new();
    notification.summary(summary).body(body);
    #[cfg(windows)]
    notification.app_id(crate::core::brand::AUMID);
    let _ = notification.show();
}

/// Regista o AUMID da app em HKCU (nome + ícone) para o Windows atribuir os
/// toasts a Farol em vez de "Windows PowerShell". Idempotente; corre uma vez
/// no arranque. No-op fora do Windows.
pub(crate) fn register_aumid() {
    #[cfg(windows)]
    {
        use crate::core::brand::{APP_NAME, AUMID};

        // O IconUri precisa de um ficheiro estável: o ícone embutido é copiado
        // para o appdata em cada arranque (barato e auto-corretivo após updates).
        let icon_path = crate::store::db::appdata_dir().join("farol-icon.png");
        if std::fs::write(&icon_path, include_bytes!("../image.png")).is_err() {
            return;
        }
        let Some(icon_uri) = icon_path.to_str() else {
            return;
        };

        let subkey = format!(r"Software\Classes\AppUserModelId\{AUMID}");
        let _ = reg_set_hkcu_string(&subkey, "DisplayName", APP_NAME);
        let _ = reg_set_hkcu_string(&subkey, "IconUri", icon_uri);
    }
}

/// Grava um valor REG_SZ em HKCU, criando o caminho da chave se faltar.
#[cfg(windows)]
fn reg_set_hkcu_string(subkey: &str, name: &str, value: &str) -> Result<(), ()> {
    use std::ffi::{c_void, OsStr};
    use std::os::windows::ffi::OsStrExt;

    // HKEY_CURRENT_USER (0x8000_0001 estendido para 64 bits) e REG_SZ.
    const HKEY_CURRENT_USER: *mut c_void = (-2147483647i64) as *mut c_void;
    const REG_SZ: u32 = 1;

    #[link(name = "Advapi32")]
    extern "system" {
        fn RegSetKeyValueW(
            hKey: *mut c_void,
            lpSubKey: *const u16,
            lpValueName: *const u16,
            dwType: u32,
            lpData: *const u8,
            cbData: u32,
        ) -> u32;
    }

    fn wide(s: &str) -> Vec<u16> {
        OsStr::new(s)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    }

    let sub = wide(subkey);
    let value_name = wide(name);
    let data: Vec<u16> = value.encode_utf16().chain(std::iter::once(0)).collect();

    unsafe {
        let rc = RegSetKeyValueW(
            HKEY_CURRENT_USER,
            sub.as_ptr(),
            value_name.as_ptr(),
            REG_SZ,
            data.as_ptr() as *const u8,
            (data.len() * std::mem::size_of::<u16>()) as u32,
        );
        if rc == 0 {
            Ok(())
        } else {
            Err(())
        }
    }
}

/// Decide se o som deve tocar: só quando ativado e há pelo menos uma mudança.
pub(crate) fn should_play(enabled: bool, changes_count: usize) -> bool {
    enabled && changes_count > 0
}

/// Bipe do sistema (não bloqueante, sem ficheiros de som). No-op fora do Windows.
pub(crate) fn play_alert_sound() {
    #[cfg(windows)]
    {
        // MB_ICONASTERISK = 0x0000_0040
        const MB_ICONASTERISK: u32 = 0x0000_0040;
        extern "system" {
            fn MessageBeep(u_type: u32) -> i32;
        }
        unsafe {
            MessageBeep(MB_ICONASTERISK);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sound_only_when_enabled_and_changed() {
        assert!(should_play(true, 1));
        assert!(!should_play(true, 0));
        assert!(!should_play(false, 3));
    }
}
