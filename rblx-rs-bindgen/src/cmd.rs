
use clap::{Parser, Subcommand};

pub mod fetch;
pub mod patch;
pub mod bind_gen;

#[derive(Parser)]
pub struct Cli {
    #[command(subcommand)]
    command: Command,
}

impl Cli {
    pub fn command(&self) -> &Command {
        &self.command
    }
}

#[derive(Subcommand)]
pub enum Command {
    Fetch,
    Patch,
    BindGen,
    All, // Fetch + Patch + BindGen
}

impl Command {
    #[tokio::main]
    pub async fn run(&self) -> anyhow::Result<()> {
        match self {
            Self::Fetch => fetch::run().await,
            Self::Patch => patch::run().await,
            Self::BindGen => bind_gen::run().await,
            Self::All => {
                fetch::run().await?;
                patch::run().await?;
                bind_gen::run().await?;
                
                Ok(())
            },
        }
    }
}
