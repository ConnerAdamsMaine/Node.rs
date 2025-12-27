use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Mutex;
use once_cell::sync::Lazy;
use tokio::net::{UnixListener, UnixStream};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

type FnRegistry = HashMap<String, Box<dyn Fn(Vec<Value>) -> Value + Send + Sync>>;

pub static FUNCTION_REGISTRY: Lazy<Mutex<FnRegistry>> = Lazy::new(|| Mutex::new(HashMap::new()));

pub fn register_fn(name: &str, func: impl Fn(Vec<Value>) -> Value + Send + Sync + 'static) {
    FUNCTION_REGISTRY.lock().unwrap().insert(name.to_string(), Box::new(func));
}

#[derive(Serialize, Deserialize)]
struct RpcRequest {
    function: String,
    args: Vec<Value>,
}

#[derivce(Serialize, Deserialize)]
struct RpcResponse {
    result: Option<Value>,
    error: Option<String>,
}

pub async fn start_ipc_server(path: &str) -> tokio:;io::Result<()> {
    let listener = UnixListener::bind(path)?;

    loop {
        let (mut socket, _) = listener.accept().await?;
        tokio::spawn(async move {
            let mut buf = vec![0; 1024];
            match socket.read(&mut buf).await {
                Ok(size) => {
                    let req: RpcRequest = serde_json::from_slice(&buf[..size]).unwrap();
                    let resp = match FUNCTION_REGISTRY.lock().unwrap().get(&req.function) {
                        Some(f) => RpcResponse { result: Some(f(req.args)), error: None },
                        None => RpcResponse { result: None, error: Some("Function not found".to_string()) },
                    };
                    let resp_bytes = serde_json::to_vec(&resp).unwrap();
                    let _ = socket.write_all(&resp_bytes).await;
                }
                Err(_) => {}
            }
        })
    }
}