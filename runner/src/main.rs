//! A wasm cloud attached to an Iroh node.
mod auth;
mod cli;
mod config;
mod endpoint;
mod trace;

// TODO reattach wash host when Node is working.
// Wash host is unimported for now
// mod wash_host;

// Local imports
use cli::Args;
use endpoint::Node;

// The other imports.
use anyhow::Result;
use auth::AuthService;
use clap::Parser;
use iroh::PublicKey;
use std::path::PathBuf;
use tracing::{error, info, warn};

// Faster Compile times (remove wask host for now)
// use wash_host::WasmHost;

#[tokio::main]
async fn main() -> Result<()> {
    // Setup and start some logging.
    trace::start_logging();

    // Get the args and print them
    let args = Args::parse();
    info!("{:#?}", &args);

    // Load  the config file
    let config = config::Settings::load(args.config)?;
    info!("{:#?}", &config);
    info!("Endpoint ID => {:#}", config.public());

    // Create the auth service , this is a database backed auth server
    let auth = AuthService::new(Some(PathBuf::from("data/auth.db"))).await?;

    // Create the irpc client for the auth service
    let id_client = auth.client().await;
    info!("{:#?}", id_client);

    
    // TODO make docs,blobs and gossip  as they need to be shared with the wash host

    // Create the system node
    let node = Node::new(config.secret(),id_client).await?;

    // Build a target
    // Check the config and see if there is enough data to run
    let _ = match config.get_target() {
        Some(_) => {
            info!("connect to target ")
        },
        None => {
        error!("No target set, upstream with attach");
        // node.register(args.attach).await?;
        },
    };


    // The wash host needs to be able to build other nodes.

    // TODO once the enpoint is built add the wasm host
    // Activate more that one host....

    // Create the WASM engine ( needs config to go into it )

    // CHOP
    // let wh = WasmHost::new().await?;

    // if let Some(path) = args.input {
    //     let _ = wh.upload(path, args.service).await;
    // }

    // wh.startup().await?;
    // UNCHOP

    tokio::signal::ctrl_c().await?;
    node.close().await;

    warn!("Exit Program");
    Ok(())
}
