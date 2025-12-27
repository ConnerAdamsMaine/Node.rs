pub mod server;

// Re-export the macro from the proc-macro crate
pub use noders_macros::rust_node_fn;
pub use server::register_fn;

pub fn bind_mode(socket_path: &str) {
    // Example to run the IPC server in a background thread
    // Expand functionality and IPC gateway later

    let path = socket_path.to_string();
    std::thread::spawn(move || {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(server::start_ipc_server(&path)).unwrap();
    });
}