/// Notificação desktop de mudanças de status.
pub(crate) fn notify_changes(summary: &str, body: &str) {
    let _ = notify_rust::Notification::new()
        .summary(summary)
        .body(body)
        .show();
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
