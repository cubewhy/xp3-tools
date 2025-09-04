mod cli;
mod unpack;

use clap::{CommandFactory, Parser};
pub use cli::{Cli, Commands};
pub use unpack::unpack_one;

pub fn run() -> anyhow::Result<()> {
    let args = Cli::parse();

    match args.command {
        Some(Commands::Unpack { input, output_dir }) => {
            unpack_one(&input, &output_dir, |progress, name| {
                println!("{}% Unpacking {name}", progress * 100.0);
            })?;
        }
        None => {
            // we just print help
            Cli::command().print_help()?;
        }
    }

    Ok(())
}
