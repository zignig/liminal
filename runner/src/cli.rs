// The command line interface.
// Need to expand 
// TODO add attach

use clap::Parser;
use iroh::PublicKey;
use std::path::PathBuf;

// TODO move to a cli module
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
pub struct Args {
    #[arg(short, long, default_value = "data/config.toml")]
    pub config: PathBuf,
    #[clap(subcommand)]
    pub command: Option<Command>,
}

#[derive(Parser, Clone, Debug)]
pub enum Command {
    Attach { 
        key: PublicKey
    },
    Insert {
        path: PathBuf,
        #[arg(short, long, action = clap::ArgAction::SetTrue, default_value_t = false)]
        service: bool,
    },
    Issue {
        key: PublicKey,
        #[arg(long, short, default_value_t = false)]
        status: bool,
        #[arg(long, short, default_value_t = false)]
        all: bool,
        #[arg(long, short, default_value = "2d")]
        duration: Option<String>,
    },
}
