use std::{
    collections::BTreeMap,
    error::Error,
    fs::{self, OpenOptions},
    io::Write,
    path::Path,
};

use crate::{
    configuration::Configuration,
    language::Language,
    package_manager::PackageManager,
    template::Template,
};

pub(crate) struct Generator<'a> {
    configuration: &'a Configuration,
}

impl<'a> Generator<'a> {
    pub(crate) fn new(configuration: &'a Configuration) -> Self {
        Self { configuration }
    }

    pub(crate) fn generate(
        &self,
        destination: &Path,
        save_configuration: bool,
    ) -> Result<(), Box<dyn Error>> {
        self.configuration.validate()?;

        let mut variables = BTreeMap::new();

        variables.insert(
            "package_manager",
            match self.configuration.package_manager() {
                PackageManager::Cargo => "cargo",
                PackageManager::Npm => "npm",
                PackageManager::Pnpm => "pnpm",
                PackageManager::Yarn => "yarn",
            }.to_owned(),
        );

        variables.insert(
            "node_version",
            self.configuration.node_version().to_owned(),
        );

        let steps = self
            .steps()
            .into_iter()
            .map(|path| Template::load(path)?.render(&variables))
            .collect::<Result<Vec<_>, Box<dyn Error>>>()?
            .join("\n");

        let runners = self
            .configuration
            .runners()
            .iter()
            .map(|runner| format!("- {}", runner.label()))
            .collect::<Vec<_>>()
            .join("\n");

        variables.insert("steps", Self::indent(&steps, 6));
        variables.insert("runners", Self::indent(&runners, 10));

        let mut files = vec![
            (
                ".github/workflows/global-orchestrator.yml",
                Template::load("github/workflows/global-orchestrator.yml")?
                    .render(&variables)?,
            ),
            (
                ".github/workflows/worker-ci.yml",
                Template::load("github/workflows/worker-ci.yml")?
                    .render(&variables)?,
            ),
        ];

        if save_configuration {
            files.push((
                "github-actions-generator.ron",
                self.configuration.serialize()?,
            ));
        }

        for (relative, _) in &files {
            let path = destination.join(relative);

            match path.symlink_metadata() {
                Ok(_) => {
                    return Err(format!(
                        "Destination already exists: {}",
                        path.display(),
                    ).into());
                }
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => return Err(error.into()),
            }

            for parent in path.ancestors().skip(1) {
                if parent.as_os_str().is_empty() {
                    continue;
                }

                match parent.symlink_metadata() {
                    Ok(metadata) if !metadata.is_dir() => {
                        return Err(format!(
                            "Invalid destination directory: {}",
                            parent.display(),
                        ).into());
                    }
                    Ok(_) => {}
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                    Err(error) => return Err(error.into()),
                }
            }
        }

        for (relative, content) in files {
            let path = destination.join(relative);

            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }

            let mut file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)?;

            file.write_all(content.as_bytes())?;

            println!("Generated: {}", path.display());
        }

        Ok(())
    }

    fn steps(&self) -> Vec<&'static str> {
        let configuration = self.configuration;
        let mut steps = vec![
            "github/steps/checkout.yml",
            "languages/rust/steps/install.yml",
        ];

        if configuration.language() == Language::Node {
            if configuration.package_manager() == PackageManager::Pnpm {
                steps.push("languages/node/steps/install-pnpm.yml");
            }

            steps.push("languages/node/steps/install.yml");

            match configuration.package_manager() {
                PackageManager::Npm => {
                    steps.push(
                        "languages/node/steps/install-npm-dependencies.yml",
                    );
                }
                PackageManager::Pnpm => {
                    steps.push(
                        "languages/node/steps/install-dependencies.yml",
                    );
                }
                PackageManager::Yarn => {
                    steps.push("languages/node/steps/install-yarn.yml");
                    steps.push(
                        "languages/node/steps/install-yarn-dependencies.yml",
                    );
                }
                PackageManager::Cargo => {}
            }
        }

        steps.push("tools/standardizer/steps/install.yml");
        steps.push("tools/standardizer/steps/check.yml");

        match configuration.language() {
            Language::Rust => {
                if configuration.format() {
                    steps.push("languages/rust/steps/format.yml");
                }

                if configuration.lint() {
                    steps.push("languages/rust/steps/clippy.yml");
                }

                if configuration.test() {
                    steps.push("languages/rust/steps/test.yml");
                }

                if configuration.build() {
                    steps.push("languages/rust/steps/build.yml");
                }

                if configuration.publish_check() {
                    steps.push("languages/rust/steps/publish-check.yml");
                }
            }
            Language::Node => {
                if configuration.lint() {
                    steps.push("languages/node/steps/lint.yml");
                }

                if configuration.test() {
                    steps.push("languages/node/steps/test.yml");
                }

                if configuration.build() {
                    steps.push("languages/node/steps/build.yml");
                }
            }
        }

        steps
    }

    fn indent(content: &str, width: usize) -> String {
        let prefix = " ".repeat(width);

        content
            .lines()
            .map(|line| {
                if line.is_empty() {
                    String::new()
                } else {
                    format!("{prefix}{line}")
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}
