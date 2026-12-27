//! The launcher's identity mode defaults to a local profile, not Microsoft ownership.
use horizon_launcher::backend::{AuthMode, Settings};

#[test]
fn offline_is_the_default_and_ely_is_a_separate_mode() {
    assert_eq!(AuthMode::default(), AuthMode::Offline);
    let offline: Settings = serde_json::from_str(r#"{"offline_name":"Builder_1"}"#).unwrap();
    assert_eq!(offline.auth_mode, AuthMode::Offline);
    assert_eq!(offline.offline_name, "Builder_1");
    let ely: Settings = serde_json::from_str(r#"{"auth_mode":"ely","ely_name":"Builder_1"}"#).unwrap();
    assert_eq!(ely.auth_mode, AuthMode::Ely);
    assert_eq!(ely.ely_name.as_deref(), Some("Builder_1"));
}
