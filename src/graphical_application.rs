use std::path::PathBuf;

use eframe::egui;

use crate::{
    configuration::Configuration,
    detection,
    generator::Generator,
    language::Language,
    localization::Localization,
    runner::Runner,
};

pub(crate) struct GraphicalApplication {
    directory: Option<PathBuf>,
    configuration: Option<Configuration>,
    localization: Localization,
    status: Option<&'static str>,
    error: Option<String>,
    generated: bool,
}

impl GraphicalApplication {
    pub(crate) fn new(localization: Localization) -> Self {
        let mut application = Self {
            directory: None,
            configuration: None,
            localization,
            status: None,
            error: None,
            generated: false,
        };

        if let Ok(directory) = std::env::current_dir() {
            application.select_directory(directory);
        }

        application
    }

    fn select_directory(&mut self, directory: PathBuf) {
        self.configuration = None;
        self.generated = false;
        self.status = None;
        self.error = None;

        match detection::detect(&directory) {
            Ok(configuration) => {
                self.configuration = Some(configuration);
            }
            Err(error) => {
                self.status = Some("detection_error");
                self.error = Some(error.to_string());
            }
        }

        self.directory = Some(directory);
    }

    fn generate(&mut self) {
        let Some(directory) = &self.directory else {
            return;
        };

        let Some(configuration) = &self.configuration else {
            return;
        };

        self.error = None;

        match Generator::new(configuration).generate(directory, true) {
            Ok(()) => {
                self.generated = true;
                self.status = Some("generation_success");
            }
            Err(error) => {
                self.status = Some("generation_error");
                self.error = Some(error.to_string());
            }
        }
    }

    fn language_selector(&mut self, ui: &mut egui::Ui) {
        let available = self.localization.available();
        let mut selected = self.localization.selected().to_owned();

        let selected_name = available
            .iter()
            .find(|(code, _)| code == &selected)
            .map(|(_, name)| name.clone())
            .unwrap_or_else(|| selected.clone());

        egui::ComboBox::from_id_salt("interface_language")
            .selected_text(selected_name)
            .show_ui(ui, |ui| {
                for (code, name) in available {
                    ui.selectable_value(&mut selected, code, name);
                }
            });

        if selected != self.localization.selected() {
            self.localization.select(&selected);

            ui.ctx().send_viewport_cmd(
                egui::ViewportCommand::Title(
                    self.localization
                        .text("application_title")
                        .to_owned(),
                ),
            );
        }
    }
}

impl eframe::App for GraphicalApplication {
    fn ui(
        &mut self,
        ui: &mut egui::Ui,
        _frame: &mut eframe::Frame,
    ) {
        egui::CentralPanel::default().show_inside(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(self.localization.text("language_selector"));
                self.language_selector(ui);
            });

            ui.heading(self.localization.text("application_title"));
            ui.add_space(12.0);

            ui.label(self.localization.text("project_directory"));

            if let Some(directory) = &self.directory {
                ui.label(directory.display().to_string());
            }

            if ui.button(
                self.localization.text("select_directory"),
            ).clicked() {
                if let Some(directory) = rfd::FileDialog::new().pick_folder() {
                    self.select_directory(directory);
                }
            }

            ui.separator();

            let localization = &self.localization;

            if let Some(configuration) = &mut self.configuration {
                ui.heading(localization.text("detected_configuration"));

                egui::Grid::new("detected_configuration")
                    .striped(true)
                    .show(ui, |ui| {
                        ui.label(localization.text("language"));
                        ui.label(match configuration.language() {
                            Language::Rust => "Rust",
                            Language::Node => "Node.js",
                        });
                        ui.end_row();

                        ui.label(localization.text("package_manager"));
                        ui.label(format!("{:?}", configuration.package_manager()));
                        ui.end_row();

                        if configuration.language() == Language::Rust {
                            ui.label(localization.text("product_type"));

                            ui.label(localization.text(
                                if configuration.executable() {
                                    "executable"
                                } else {
                                    "library"
                                },
                            ));

                            ui.end_row();
                        }
                    });

                ui.add_space(12.0);
                ui.heading(localization.text("runners"));

                for runner in [
                    Runner::Linux,
                    Runner::Windows,
                    Runner::MacOs,
                ] {
                    let mut enabled =
                        configuration.runners().contains(&runner);

                    if ui.checkbox(
                        &mut enabled,
                        runner.display_name(),
                    ).changed() {
                        configuration.set_runner(runner, enabled);
                    }
                }

                ui.add_space(12.0);
                ui.heading(localization.text("automatic_checks"));
                ui.label("Standardizer");

                for (enabled, key) in [
                    (configuration.format(), "formatting"),
                    (configuration.lint(), "lint"),
                    (configuration.test(), "tests"),
                    (configuration.build(), "build"),
                ] {
                    if enabled {
                        ui.label(localization.text(key));
                    }
                }

                ui.collapsing(
                    localization.text("advanced_configuration"),
                    |ui| {
                        if configuration.language() == Language::Rust {
                            let mut enabled = configuration.publish_check();

                            if ui.checkbox(
                                &mut enabled,
                                localization.text("publish_check"),
                            ).changed() {
                                configuration.set_publish_check(enabled);
                            }
                        }
                    },
                );

                ui.separator();

                let can_generate =
                    !self.generated && configuration.validate().is_ok();

                if ui.add_enabled(
                    can_generate,
                    egui::Button::new(localization.text("generate")),
                ).clicked() {
                    self.generate();
                }
            }

            if let Some(status) = self.status {
                ui.separator();
                ui.label(self.localization.text(status));
            }

            if let Some(error) = &self.error {
                ui.label(error);
            }
        });
    }
}
