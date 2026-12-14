//! Identidade pública da aplicação.
//!
//! Os identificadores técnicos (`ApiVerifier.exe`, `%APPDATA%\ApiVerifier`,
//! serviço do keyring e nomes dos tipos Rust) mantêm-se inalterados para não
//! quebrar dados nem atualizações. Aqui vive apenas o nome apresentado ao
//! utilizador e usado nos artefactos de deploy.

pub(crate) const APP_NAME: &str = "Farol";
