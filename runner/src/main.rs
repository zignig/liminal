//! A wasm cloud attached to an Iroh node.
mod auth;
mod config;
mod endpoint;
mod trace;
// Wash host is unimported for now
// mod wash_host;

// The other imports.
use anyhow::Result;
use auth::AuthService;
use clap::Parser;
use iroh::PublicKey;
use std::path::{Path, PathBuf};
use tracing::warn;

// Faster Compile times (remove wask host for now)
// use wash_host::WasmHost;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[arg(short, long, default_value = "data/config.toml")]
    pub config: PathBuf,
    #[clap(subcommand)]
    pub command: Option<Command>,
}

#[derive(Parser, Clone, Debug)]
pub enum Command {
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

#[tokio::main]
async fn main() -> Result<()> {
    // Setup and start some logging.
    trace::start_logging();

    // Get the args and print them
    let args = Args::parse();
    println!("{:#?}", &args);

    // Load  the config file
    let config = config::Settings::load(args.config)?;
    println!("{:#?}", &config);
    println!("Endpoint ID => {:#}",config.public());

    // Create the auth service , this is a database backed auth server
    let auth = AuthService::new(Some(PathBuf::from("data/auth.db"))).await?;

    // Create the irpc client for the auth service
    let id_client = auth.client().await;
    println!("{:#?}",id_client);

    // TODO make docs,blobs and gossip  as they need to be shared with the wash host

    // Create the system node
    

    // Create the WASM engine ( needs config to go into it )

    // CHOP
    // let wh = WasmHost::new().await?;

    // if let Some(path) = args.input {
    //     let _ = wh.upload(path, args.service).await;
    // }

    // wh.startup().await?;
    // UNCHOP

    tokio::signal::ctrl_c().await?;

    warn!("Exit Program");
    Ok(())
}
