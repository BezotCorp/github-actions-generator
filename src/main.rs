mod application;
mod cli;
mod configuration;
mod detection;
mod generator;
mod graphical_application;
mod language;
mod localization;
mod package_manager;
mod runner;
mod template;
mod translation;

fn main() -> std::process::ExitCode {
    application::run()
}
