use reqwest::{Client, Error, Response};
use serde_json::Value;
use tokio_tungstenite::{
    MaybeTlsStream, WebSocketStream, connect_async,
    tungstenite::{
        Error as WsError, client::IntoClientRequest, handshake::client::Response as WsResponse,
    },
};

use crate::{
    AppState, auth_header, base_url,
    databasespec::LocalNode,
    types::{ChangeNodeRequest, IncomingMessageWithValue},
};

pub async fn set_settings(
    client: &Client,
    state: &AppState,
    updated: Value,
) -> Result<Response, Error> {
    client
        .post(format!("{}/api/setsettings", base_url(&state)))
        .header("Authorization", auth_header(&state))
        .json(&IncomingMessageWithValue {
            message: updated,
            message_type: String::new(),
            authcode: String::new(),
        })
        .send()
        .await
}

pub async fn get_settings(client: &Client, state: &AppState) -> Result<Response, Error> {
    client
        .get(format!("{}/api/getsettings", base_url(&state)))
        .header("Authorization", auth_header(&state))
        .send()
        .await
}

pub async fn change_node(
    client: &Client,
    state: &AppState,
    node: &LocalNode,
) -> Result<Response, Error> {
    client
        .put(format!("{}/api/changenode", base_url(&state)))
        .header("Authorization", auth_header(&state))
        .json(&ChangeNodeRequest {
            node_id: node.name.clone(),
            server_id: "none".to_string(),
        })
        .send()
        .await
}

pub async fn change_node_request(
    client: &Client,
    state: &AppState,
    request: &ChangeNodeRequest,
) -> Result<Response, Error> {
    client
        .put(format!("{}/api/changenode", base_url(state)))
        .header("Authorization", auth_header(state))
        .json(request)
        .send()
        .await
}

pub async fn sse(client: &Client, state: &AppState) -> Result<Response, Error> {
    client
        .get(format!("{}/api/awaitserverstatus", base_url(state)))
        .header("Authorization", auth_header(&state))
        .send()
        .await
}

pub async fn await_server_status(client: &Client, state: &AppState) -> Result<Response, Error> {
    sse(client, state).await
}

pub async fn delete_server(
    client: &Client,
    state: &AppState,
    servername: String,
    delete_files: bool,
) -> Result<Response, Error> {
    client
        .post(format!("{}/api/deleteserver", base_url(state)))
        .header("Authorization", auth_header(state))
        .json(&serde_json::json!({
            "message": "",
            "type": "command",
            "authcode": "",
            "metadata": {
                "kind": "DeleteServer",
                "data": {
                    "delete_server_name": servername,
                    "delete_server_files": delete_files
                }
            }
        }))
        .send()
        .await
}

pub async fn add_server(
    client: &Client,
    state: &AppState,
    server: Value,
) -> Result<Response, Error> {
    client
        .post(format!("{}/api/addserver", base_url(state)))
        .header("Authorization", auth_header(state))
        .json(&serde_json::json!({
            "element": {
                "kind": "Server",
                "data": server
            },
            "jwt": "",
            "require_auth": false
        }))
        .send()
        .await
}

pub async fn get_servers(client: &Client, state: &AppState) -> Result<Response, Error> {
    client
        .get(format!("{}/api/servers", base_url(state)))
        .header("Authorization", auth_header(state))
        .send()
        .await
}

pub async fn set_server(
    client: &Client,
    state: &AppState,
    servername: String,
) -> Result<Response, Error> {
    client
        .post(format!("{}/api/setserver", base_url(state)))
        .header("Authorization", auth_header(state))
        .json(&serde_json::json!({
            "element": {
                "kind": "String",
                "data": servername
            },
            "jwt": "",
            "require_auth": false
        }))
        .send()
        .await
}

pub async fn start_server(client: &Client, state: &AppState) -> Result<Response, Error> {
    client
        .post(format!("{}/api/startserver", base_url(state)))
        .header("Authorization", auth_header(state))
        .send()
        .await
}

pub async fn stop_server(client: &Client, state: &AppState) -> Result<Response, Error> {
    client
        .post(format!("{}/api/stopserver", base_url(state)))
        .header("Authorization", auth_header(state))
        .send()
        .await
}

pub async fn get_users(client: &Client, state: &AppState) -> Result<Response, Error> {
    client
        .get(format!("{}/api/users", base_url(state)))
        .header("Authorization", auth_header(state))
        .send()
        .await
}

pub async fn delete_user(
    client: &Client,
    state: &AppState,
    user: Value,
) -> Result<Response, Error> {
    client
        .post(format!("{}/api/deleteuser", base_url(state)))
        .header("Authorization", auth_header(state))
        .json(&serde_json::json!({
            "element": {
                "kind": "User",
                "data": user
            },
            "jwt": "",
            "require_auth": false
        }))
        .send()
        .await
}

pub async fn create_user(
    client: &Client,
    state: &AppState,
    user: Value,
) -> Result<Response, Error> {
    client
        .post(format!("{}/api/createuser", base_url(state)))
        .header("Authorization", auth_header(state))
        .json(&user)
        .send()
        .await
}

pub async fn add_node(client: &Client, state: &AppState, node: Value) -> Result<Response, Error> {
    client
        .post(format!("{}/api/addnode", base_url(state)))
        .header("Authorization", auth_header(state))
        .json(&serde_json::json!({
            "element": {
                "kind": "Node",
                "data": node
            },
            "jwt": "",
            "require_auth": false
        }))
        .send()
        .await
}

pub async fn get_nodes(client: &Client, state: &AppState) -> Result<Response, Error> {
    client
        .get(format!("{}/api/nodes", base_url(state)))
        .header("Authorization", auth_header(state))
        .send()
        .await
}

pub async fn get_current_node(client: &Client, state: &AppState) -> Result<Response, Error> {
    client
        .get(format!("{}/api/getcurrentnode", base_url(state)))
        .header("Authorization", auth_header(state))
        .send()
        .await
}

pub async fn get_server(
    client: &Client,
    state: &AppState,
    element: Value,
) -> Result<Response, Error> {
    client
        .post(format!("{}/api/getserver", base_url(state)))
        .header("Authorization", auth_header(state))
        .json(&element)
        .send()
        .await
}

pub async fn websocket(
    state: &AppState,
) -> Result<
    (
        WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>,
        WsResponse,
    ),
    WsError,
> {
    let url = state.db.command_settings.url.clone().unwrap_or_default();
    let ws_url = format!(
        "{}/api/ws",
        url.replace("http://", "ws://")
            .replace("https://", "wss://")
    );
    let mut request = ws_url.into_client_request().unwrap();
    request
        .headers_mut()
        .insert("Authorization", auth_header(state).parse().unwrap());
    connect_async(request).await
}
