//! Identidade pública da aplicação.
//!
//! Os identificadores técnicos (`ApiVerifier.exe`, `%APPDATA%\ApiVerifier`,
//! serviço do keyring e nomes dos tipos Rust) mantêm-se inalterados para não
//! quebrar dados nem atualizações. Aqui vive apenas o nome apresentado ao
//! utilizador e usado nos artefactos de deploy.

pub(crate) const APP_NAME: &str = "Farol";

/// AUMID (App User Model ID) das notificações Windows. Sem registo próprio em
/// `HKCU\Software\Classes\AppUserModelId\<AUMID>`, o `notify-rust` usa o AUMID
/// do PowerShell e os toasts aparecem atribuídos a "Windows PowerShell".
/// Deve ser estável entre versões (é a identidade da chave de registo).
pub(crate) const AUMID: &str = "Farol";
