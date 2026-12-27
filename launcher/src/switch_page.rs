//! The identity displayed in the top bar. Account selection lives in Settings → Account.
use super::*;

impl Launcher {
    pub(super) fn who_plays(&self) -> (String, &'static str) {
        match self.settings.auth_mode {
            backend::AuthMode::Offline => (self.settings.offline_name.clone(), tr("Offline Mode")),
            backend::AuthMode::Ely => (
                self.settings.ely_name.clone().unwrap_or_else(|| "Ely.by".into()),
                tr("Ely.by"),
            ),
        }
    }
}
