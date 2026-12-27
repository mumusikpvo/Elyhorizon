//! The launcher's game session selection no longer depends on Microsoft ownership.
use std::path::Path;

#[test]
fn offline_and_ely_modes_replace_the_microsoft_owner_gate() {
    let root = std::env::temp_dir().join(format!("horizon-auth-modes-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let launcher = root.join("launcher");
    let game = root.join("game");
    std::fs::create_dir_all(&launcher).unwrap();
    std::env::set_var("HORIZON_LAUNCHER_HOME", &launcher);
    std::env::set_var("HORIZON_NO_KEYCHAIN", "1");

    std::fs::write(launcher.join("settings.json"),
        r#"{"auth_mode":"offline","offline_name":"Builder_1"}"#).unwrap();
    let session = horizon_launcher::account::session_for_game(Path::new(&game)).unwrap();
    let file = session.file.expect("Offline Mode creates a one-use game session");
    assert!(file.starts_with(game.join("sessions")));
    assert!(session.recheck.is_none());
    assert_eq!(session.offline.as_deref(), Some("Offline Mode"));

    std::fs::write(launcher.join("settings.json"),
        r#"{"auth_mode":"ely","offline_name":"Builder_1"}"#).unwrap();
    let error = horizon_launcher::account::session_for_game(Path::new(&game)).unwrap_err();
    assert!(error.contains("Sign in with Ely.by first"));
    assert!(!error.contains("Microsoft"));

    let _ = std::fs::remove_dir_all(root);
    std::env::remove_var("HORIZON_LAUNCHER_HOME");
    std::env::remove_var("HORIZON_NO_KEYCHAIN");
}
