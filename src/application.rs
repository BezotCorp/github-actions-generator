use std::{error::Error, process::ExitCode};

use clap::Parser;

use crate::{
    cli::{Cli, Command},
    configuration::Configuration,
    detection,
    localization::Localization,
    generator::Generator,
    graphical_application::GraphicalApplication,
};

pub(crate) fn run() -> ExitCode {
    match execute() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn execute() -> Result<(), Box<dyn Error>> {
    match Cli::parse().into_command() {
        None => {
            let localization = Localization::new()?;
            let title = localization.text("application_title").to_owned();

            eframe::run_native(
                &title,
                eframe::NativeOptions::default(),
                Box::new(move |_| {
                    Ok(Box::new(GraphicalApplication::new(localization)))
                }),
            )?;
        }
        Some(Command::Generate {
            destination,
            config,
        }) => {
            let configuration = match config.as_deref() {
                Some(path) => Configuration::load(path)?,
                None => detection::detect(&destination)?,
            };

            Generator::new(&configuration).generate(
                &destination,
                config.is_none(),
            )?;
        }
    }

    Ok(())
}
