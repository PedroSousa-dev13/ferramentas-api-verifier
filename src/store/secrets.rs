/// A API key é guardada no keyring do sistema operativo (Windows Credential Manager),
/// nunca em SQLite. A chave de entrada é o label do provider.
pub(crate) fn keyring_get(provider_label: &str) -> Option<String> {
    let entry = keyring::Entry::new("ApiVerifier", provider_label).ok()?;
    entry.get_password().ok()
}

pub(crate) fn keyring_set(provider_label: &str, key: &str) -> bool {
    if let Ok(entry) = keyring::Entry::new("ApiVerifier", provider_label) {
        entry.set_password(key).is_ok()
    } else {
        false
    }
}

pub(crate) fn keyring_delete(provider_label: &str) -> bool {
    if let Ok(entry) = keyring::Entry::new("ApiVerifier", provider_label) {
        entry.delete_credential().is_ok()
    } else {
        false
    }
}
