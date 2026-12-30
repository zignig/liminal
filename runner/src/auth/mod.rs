//! All the auth things
//! 

mod caps;
mod database;
mod id_comms;
mod capset;
mod auth;

use std::path::PathBuf;

use anyhow::Result;
use iroh::EndpointId;
use tracing::info;

// Share this with the thing.
pub use id_comms::IdentityApi;
pub use id_comms::IdClient;
pub use auth::AuthProtocol;
pub use auth::IncomingAuth;


// use irpc;
// use rcan;

// The auth object
pub struct AuthService {
    indentity: IdentityApi,
}

impl AuthService {
    // Crete a new auth service
    // This is a databased backed service.
    // It provides client , hash and general authentication services
    pub async fn new(db_path: Option<PathBuf>) -> Result<Self> {
        info!("Create new auth service");
        Ok(Self {
            indentity: IdentityApi::new(db_path).await?,
        })
    }

    // Create an IRPC client (all requests are processed linerarly)
    pub async fn client(&self) -> id_comms::IdClient {
        self.indentity.client()
    }
}
