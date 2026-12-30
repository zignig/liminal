//! All the auth things
//!

mod caps;
mod database;
mod id_comms;
// mod auth;


use std::path::PathBuf;

use anyhow::Result;
use id_comms::IdentityApi;
use tracing::info;

// use irpc;
// use rcan;

// The auth object
pub struct AuthService {
    indentity: IdentityApi,
}

impl AuthService {
    pub async fn new(db_path: Option<PathBuf>) -> Result<Self> {
        info!("Create new auth service");
        Ok(Self {
            indentity: IdentityApi::new(db_path).await?,
        })
    }
}
