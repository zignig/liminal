// Endpoint construct and friends.

// Local imports
use crate::auth::AuthProtocol;
use crate::auth::IdClient;
use crate::auth::IncomingAuth;

// External
use anyhow::Result;
use iroh::PublicKey;
use iroh::{Endpoint, SecretKey, endpoint::presets, protocol::Router};
use tracing::info;

pub struct Node {
    endpoint: Endpoint,
    // route: Router,
    // blobs: BLobs
    // gossip: Gossip,
}

// TODO this nees to be expanded.
impl Node {
    // TODO add custom relay config for full application
    // need to feed the auth endpoint , blobs , gossip and a state thing.
    pub async fn new(secret_key: SecretKey, id_client: IdClient) -> Result<Self> {
        // Get the auth serviecs
        let public_key = secret_key.public();
        let (hook, _auth_proto) = IncomingAuth::make(id_client, public_key);

        // Build the endpoint
        let endpoint = Endpoint::builder(presets::N0)
            .secret_key(secret_key.clone())
            .hooks(hook)
            .bind()
            .await?;

        // TODO make router
        // let router = Router::builder(endpoint);

        info!("Create endpoint {}", secret_key.public());
        Ok(Self { endpoint })
    }

    pub async fn close(&self) {
        self.endpoint.close().await;
    }

    pub async fn register(&self,endpoint: PublicKey) -> Result<()> { 
        Ok(())
    }

}
