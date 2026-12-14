/// Notificação desktop de mudanças de status. (O som opcional entra aqui na Fase 14.)
pub(crate) fn notify_changes(summary: &str, body: &str) {
    let _ = notify_rust::Notification::new()
        .summary(summary)
        .body(body)
        .show();
}
