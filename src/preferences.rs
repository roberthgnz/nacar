use crate::vault::Res;
use serde::{Deserialize, Serialize};
use std::{
    io::{Read, Write},
    path::Path,
    sync::LazyLock,
};
use tao::window::Theme;
use tempfile::NamedTempFile;

pub const ENGLISH: &str = include_str!("../ui/en.json");
static TRANSLATIONS: LazyLock<std::collections::HashMap<String, String>> =
    LazyLock::new(|| serde_json::from_str(ENGLISH).expect("Invalid built-in translation catalog"));

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    Es,
    En,
}
impl Language {
    pub fn tr(self, text: &str) -> &str {
        match self {
            Self::Es => text,
            Self::En => TRANSLATIONS.get(text).map_or(text, String::as_str),
        }
    }
    pub fn code(self) -> &'static str {
        match self {
            Self::Es => "es",
            Self::En => "en",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    #[default]
    Dark,
    Light,
    System,
}
impl Mode {
    pub fn native(self) -> Option<Theme> {
        match self {
            Self::Dark => Some(Theme::Dark),
            Self::Light => Some(Theme::Light),
            Self::System => None,
        }
    }
    pub fn code(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
            Self::System => "system",
        }
    }
    pub fn effective(self) -> &'static str {
        if self == Self::System {
            use winreg::{RegKey, enums::HKEY_CURRENT_USER};
            let light = RegKey::predef(HKEY_CURRENT_USER)
                .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize")
                .and_then(|k| k.get_value::<u32, _>("AppsUseLightTheme"))
                .unwrap_or(1);
            if light == 0 { "dark" } else { "light" }
        } else {
            self.code()
        }
    }
}

// Only these two bounded choices may be written outside the encrypted vault.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Preferences {
    pub language: Language,
    pub theme: Mode,
}
const FILE: &str = "preferences.json";
const ERROR: &str = "No se pudieron guardar las preferencias.";
impl Preferences {
    pub fn load(root: &Path) -> Self {
        std::fs::File::open(root.join(FILE))
            .ok()
            .and_then(|f| {
                if f.metadata().ok()?.len() > 1024 {
                    return None;
                }
                serde_json::from_reader(f.take(1024)).ok()
            })
            .unwrap_or_default()
    }

    pub fn save(root: &Path, value: &serde_json::Value) -> Res<Self> {
        let next: Self = serde_json::from_value(value.clone()).map_err(|_| ERROR)?;
        let mut file = NamedTempFile::new_in(root).map_err(|_| ERROR)?;
        serde_json::to_writer(&mut file, &next).map_err(|_| ERROR)?;
        file.flush()
            .and_then(|_| file.as_file().sync_all())
            .map_err(|_| ERROR)?;
        file.persist(root.join(FILE)).map_err(|_| ERROR)?;
        Ok(next)
    }
    pub fn render(self, html: &str) -> String {
        html.replace("@LANG@", self.language.code())
            .replace("@MODE@", self.theme.code())
            .replace("@THEME@", self.theme.effective())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn settings_survive_restart_and_reject_non_preferences() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        assert_eq!(Preferences::load(root), Preferences::default());
        for mode in ["light", "dark", "system"] {
            let value = json!({"language":"en","theme":mode});
            let saved = Preferences::save(root, &value).unwrap();
            assert_eq!(saved, Preferences::load(root));
            assert_eq!(serde_json::to_value(saved).unwrap(), value);
            assert!(
                Preferences::save(root, &json!({"language":"en","theme":mode,"pass":"test"}))
                    .is_err()
            );
            assert!(Preferences::save(root, &json!({"language":"es","theme":"invalid"})).is_err());
            assert_eq!(Preferences::load(root), saved);
        }
        std::fs::write(root.join(FILE), "broken").unwrap();
        assert_eq!(Preferences::load(root), Preferences::default());
    }
    #[test]
    fn desktop_catalog_covers_static_labels() {
        let js = include_str!("../ui/app.js");
        let mut count = 0;
        for start in js.split("tr(").skip(1) {
            let start = start.trim_start();
            if !start.starts_with('"') {
                continue;
            }
            let label = serde_json::Deserializer::from_str(start)
                .into_iter::<String>()
                .next()
                .unwrap()
                .unwrap();
            assert!(
                TRANSLATIONS
                    .get(&label)
                    .is_some_and(|s| !s.trim().is_empty()),
                "Missing translation for {label}"
            );
            count += 1;
        }
        assert!(count > 200);
    }
    #[test]
    fn native_labels_and_fallback() {
        assert_eq!(Language::En.tr("Bloquear\tCtrl+L"), "Lock\tCtrl+L");
        assert_eq!(Language::Es.tr("Ajustes"), "Ajustes");
        assert_eq!(Language::En.tr("Nácar"), "Nácar");
    }
}
