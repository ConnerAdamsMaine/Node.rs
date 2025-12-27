use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Mutex;
use once_cell::sync::Lazy;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

#[cfg(unix)]
use tokio::net::{UnixListener, UnixStream};

#[cfg(windows)]
use tokio::net::windows::named_pipe::{ServerOptions, NamedPipeServer};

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

#[derive(Serialize, Deserialize)]
struct RpcResponse {
    result: Option<Value>,
    error: Option<String>,
}

#[cfg(unix)]
pub async fn start_ipc_server(path: &str) -> tokio::io::Result<()> {
    // Remove existing socket file if it exists
    let _ = std::fs::remove_file(path);
    
    let listener = UnixListener::bind(path)?;

    loop {
        let (mut socket, _) = listener.accept().await?;
        tokio::spawn(async move {
            if let Err(e) = handle_connection_unix(&mut socket).await {
                eprintln!("Error handling connection: {}", e);
            }
        });
    }
}

#[cfg(unix)]
async fn handle_connection_unix(socket: &mut UnixStream) -> tokio::io::Result<()> {
    let mut buf = vec![0; 8192];
    let size = socket.read(&mut buf).await?;
    
    if size == 0 {
        return Ok(());
    }

    let req: RpcRequest = serde_json::from_slice(&buf[..size])
        .map_err(|e| tokio::io::Error::new(tokio::io::ErrorKind::InvalidData, e))?;
    
    let resp = match FUNCTION_REGISTRY.lock().unwrap().get(&req.function) {
        Some(f) => RpcResponse { 
            result: Some(f(req.args)), 
            error: None 
        },
        None => RpcResponse { 
            result: None, 
            error: Some(format!("Function '{}' not found", req.function))
        },
    };
    
    let resp_bytes = serde_json::to_vec(&resp)
        .map_err(|e| tokio::io::Error::new(tokio::io::ErrorKind::InvalidData, e))?;
    
    socket.write_all(&resp_bytes).await?;
    
    Ok(())
}

#[cfg(windows)]
pub async fn start_ipc_server(path: &str) -> tokio::io::Result<()> {
    // Named pipes on Windows use the format: \\.\pipe\<name>
    let pipe_name = if path.starts_with("\\\\.\\pipe\\") {
        path.to_string()
    } else {
        format!("\\\\.\\pipe\\{}", path.trim_start_matches('/').trim_start_matches('\\'))
    };

    loop {
        let server = ServerOptions::new()
            .first_pipe_instance(true)
            .create(&pipe_name)?;

        tokio::spawn(async move {
            if let Err(e) = handle_connection_windows(server).await {
                eprintln!("Error handling connection: {}", e);
            }
        });

        // Create a new pipe instance for the next connection
        tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;
    }
}

#[cfg(windows)]
async fn handle_connection_windows(mut server: NamedPipeServer) -> tokio::io::Result<()> {
    // Wait for client to connect
    server.connect().await?;

    let mut buf = vec![0; 8192];
    let size = server.read(&mut buf).await?;
    
    if size == 0 {
        return Ok(());
    }

    let req: RpcRequest = serde_json::from_slice(&buf[..size])
        .map_err(|e| tokio::io::Error::new(tokio::io::ErrorKind::InvalidData, e))?;
    
    let resp = match FUNCTION_REGISTRY.lock().unwrap().get(&req.function) {
        Some(f) => RpcResponse { 
            result: Some(f(req.args)), 
            error: None 
        },
        None => RpcResponse { 
            result: None, 
            error: Some(format!("Function '{}' not found", req.function))
        },
    };
    
    let resp_bytes = serde_json::to_vec(&resp)
        .map_err(|e| tokio::io::Error::new(tokio::io::ErrorKind::InvalidData, e))?;
    
    server.write_all(&resp_bytes).await?;
    
    Ok(())
}