use clap::Parser;
use crate::cmd::Cli;

mod cmd;
mod symbol_map;
mod backtrace;

fn main() {
    backtrace::init();
    backtrace::handle(|| {
        let cli = Cli::try_parse()?;
        let cmd = cli.command();

        cmd.run()?;

        Ok(())
    });
}
