use std::path::PathBuf;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(version, about)]
pub(crate) struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
pub(crate) enum Command {
    Generate {
        #[arg(long, default_value = ".")]
        destination: PathBuf,

        #[arg(long)]
        config: Option<PathBuf>,
    },
}

impl Cli {
    pub(crate) fn into_command(self) -> Option<Command> {
        self.command
    }
}
