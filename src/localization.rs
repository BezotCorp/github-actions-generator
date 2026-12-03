use std::{collections::BTreeMap, error::Error};

use include_dir::{Dir, include_dir};

use crate::translation::Translation;

static LOCALES: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/locales");

pub(crate) struct Localization {
    translations: BTreeMap<String, Translation>,
    selected: String,
}

impl Localization {
    pub(crate) fn new() -> Result<Self, Box<dyn Error>> {
        let mut translations = BTreeMap::new();

        for file in LOCALES.files() {
            if file.path().extension().and_then(|value| value.to_str())
                != Some("ron")
            {
                continue;
            }

            let code = file
                .path()
                .file_stem()
                .and_then(|value| value.to_str())
                .ok_or("Invalid locale filename")?;

            let content = file
                .contents_utf8()
                .ok_or("Invalid locale encoding")?;

            let translation: Translation = ron::from_str(content)?;

            translations.insert(code.to_owned(), translation);
        }

        if !translations.contains_key("en") {
            return Err("Missing English fallback locale".into());
        }

        let system_locale = sys_locale::get_locale()
            .unwrap_or_else(|| "en".into())
            .replace('_', "-")
            .to_ascii_lowercase();

        let base_locale = system_locale
            .split('-')
            .next()
            .unwrap_or("en");

        let selected = if translations.contains_key(&system_locale) {
            system_locale
        } else if translations.contains_key(base_locale) {
            base_locale.to_owned()
        } else {
            "en".into()
        };

        Ok(Self {
            translations,
            selected,
        })
    }

    pub(crate) fn selected(&self) -> &str {
        &self.selected
    }

    pub(crate) fn select(&mut self, code: &str) {
        if self.translations.contains_key(code) {
            self.selected = code.to_owned();
        }
    }

    pub(crate) fn available(&self) -> Vec<(String, String)> {
        self.translations
            .iter()
            .map(|(code, translation)| {
                (code.clone(), translation.name().to_owned())
            })
            .collect()
    }

    pub(crate) fn text<'a>(&'a self, key: &'a str) -> &'a str {
        self.translations
            .get(&self.selected)
            .and_then(|translation| translation.get(key))
            .or_else(|| {
                self.translations
                    .get("en")
                    .and_then(|translation| translation.get(key))
            })
            .unwrap_or(key)
    }
}
