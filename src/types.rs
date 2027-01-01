use clap_derive::Args;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::gameserverspec::{self, UserPerm};

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct IncomingMessageWithValue {
    pub(crate) message: Value,
    #[serde(rename = "type")]
    pub(crate) message_type: String,
    pub(crate) authcode: String,
}


#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct IncomingMessage {
    pub(crate) message: String,
    #[serde(rename = "type")]
    pub(crate) message_type: String,
    pub(crate) authcode: String,
}

#[derive(Deserialize, Serialize, Debug, Clone, Args)]
pub struct ChangeNodeRequest {
    pub(crate) node_id: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ServerMetadata {
    pub(crate) start_keyword: Option<String>,
    pub(crate) stop_keyword: Option<String>
}

#[derive(Serialize, Deserialize, Clone)]
pub struct CreateServer {
    pub servername: String,
    pub provider: String,
    pub providertype: String,
    pub location: String,
    pub sandbox: bool,
    pub create: bool,
    pub node: String,
    pub server_metadata: ServerMetadata,
}

#[derive(Deserialize, Serialize)]
pub struct FrontendUserCreateRequest {
    pub password: String,
    pub user: String,
    pub user_perms: Vec<UserPerm>,
}

#[derive(Deserialize, Serialize)]
pub struct FrontendNodeCreateRequest {
    pub nodename: String,
    pub ip: String
}
