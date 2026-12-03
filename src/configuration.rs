use std::{error::Error, fs, path::Path};

use serde::{Deserialize, Serialize};

use crate::{
    language::Language,
    package_manager::PackageManager,
    runner::Runner,
};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub(crate) struct Configuration {
    language: Language,
    package_manager: PackageManager,
    executable: bool,
    runners: Vec<Runner>,
    node_version: String,
    format: bool,
    lint: bool,
    test: bool,
    build: bool,
    publish_check: bool,
}

impl Configuration {
    pub(crate) fn rust(executable: bool) -> Self {
        Self {
            language: Language::Rust,
            package_manager: PackageManager::Cargo,
            executable,
            runners: vec![Runner::Linux, Runner::Windows],
            node_version: String::new(),
            format: true,
            lint: true,
            test: true,
            build: true,
            publish_check: false,
        }
    }

    pub(crate) fn node(
        package_manager: PackageManager,
        lint: bool,
        test: bool,
        build: bool,
    ) -> Self {
        Self {
            language: Language::Node,
            package_manager,
            executable: false,
            runners: vec![Runner::Linux],
            node_version: "lts/*".into(),
            format: false,
            lint,
            test,
            build,
            publish_check: false,
        }
    }

    pub(crate) fn load(path: &Path) -> Result<Self, Box<dyn Error>> {
        let configuration: Self = ron::from_str(&fs::read_to_string(path)?)?;
        configuration.validate()?;
        Ok(configuration)
    }

    pub(crate) fn serialize(&self) -> Result<String, Box<dyn Error>> {
        Ok(ron::ser::to_string_pretty(
            self,
            ron::ser::PrettyConfig::default(),
        )?)
    }

    pub(crate) fn language(&self) -> Language {
        self.language
    }

    pub(crate) fn package_manager(&self) -> PackageManager {
        self.package_manager
    }

    pub(crate) fn executable(&self) -> bool {
        self.executable
    }

    pub(crate) fn runners(&self) -> &[Runner] {
        &self.runners
    }

    pub(crate) fn set_runner(&mut self, runner: Runner, enabled: bool) {
        self.runners.retain(|current| *current != runner);

        if enabled {
            self.runners.push(runner);
        }
    }

    pub(crate) fn node_version(&self) -> &str {
        &self.node_version
    }

    pub(crate) fn format(&self) -> bool {
        self.format
    }

    pub(crate) fn lint(&self) -> bool {
        self.lint
    }

    pub(crate) fn test(&self) -> bool {
        self.test
    }

    pub(crate) fn build(&self) -> bool {
        self.build
    }

    pub(crate) fn publish_check(&self) -> bool {
        self.publish_check
    }

    pub(crate) fn set_publish_check(&mut self, enabled: bool) {
        self.publish_check = enabled;
    }

    pub(crate) fn validate(&self) -> Result<(), Box<dyn Error>> {
        if self.runners.is_empty() {
            return Err("Select at least one CI runner".into());
        }

        match self.language {
            Language::Rust => {
                if self.package_manager != PackageManager::Cargo {
                    return Err("Rust projects require Cargo".into());
                }
            }
            Language::Node => {
                if self.package_manager == PackageManager::Cargo {
                    return Err("Invalid Node.js package manager".into());
                }

                if self.format || self.publish_check {
                    return Err("Rust checks cannot be enabled for Node.js".into());
                }

                if self.node_version.is_empty()
                    || !self.node_version.chars().all(|character| {
                        character.is_ascii_alphanumeric()
                            || matches!(character, '.' | '-' | '/' | '*')
                    })
                {
                    return Err("Invalid Node.js version".into());
                }
            }
        }

        Ok(())
    }
}
