use serde_json::Value;
use std::{env, fs, path::PathBuf};

fn firebase() {
    println!("cargo:rerun-if-changed=firebase.local.json");
    println!("cargo:rerun-if-changed=google-ui/bundle.js");
    let source = fs::read("firebase.local.json")
        .expect("Configure your own Firebase web app first. See docs/google.md");
    let config: Value = serde_json::from_slice(&source).expect("Invalid Firebase web app JSON");
    let fields = ["projectId", "authDomain", "appId", "apiKey"];
    let valid = config.as_object().is_some_and(|o| o.len() == fields.len())
        && fields
            .iter()
            .all(|k| config[k].as_str().is_some_and(|s| !s.trim().is_empty()));
    assert!(
        valid,
        "Use only the four public web app fields in firebase.example.json"
    );
    let project = config["projectId"].as_str().unwrap();
    // Only a project ID may be interpolated into the loopback server's CSP.
    assert!(
        (6..=30).contains(&project.len())
            && project.as_bytes()[0].is_ascii_lowercase()
            && !project.ends_with('-')
            && project
                .bytes()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
            && config["authDomain"] == format!("{project}.firebaseapp.com"),
        "Expected a Firebase project ID and its default auth domain"
    );
    assert!(
        std::path::Path::new("google-ui/bundle.js").is_file(),
        "Build the Firebase SDK bundle as described in docs/google.md"
    );
    println!("cargo:rustc-env=NACAR_FIREBASE_PROJECT={project}");
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("firebase.json"),
        serde_json::to_vec(&config).unwrap(),
    )
    .unwrap();
}

fn main() {
    println!("cargo:rerun-if-changed=ui/icon.ico");
    if env::var_os("CARGO_FEATURE_GOOGLE").is_some() {
        firebase();
    }
    tauri_winres::WindowsResource::new()
        .set_icon("ui/icon.ico")
        .set("ProductName", "Nácar")
        .set("FileDescription", "Nácar · Gestor de contraseñas")
        .set("LegalCopyright", "Nácar contributors · GPL-3.0-only")
        .compile()
        .unwrap();
}
