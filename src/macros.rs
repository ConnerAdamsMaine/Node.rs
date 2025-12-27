use proc_macro::TokenStream;

#[proc_macro_attribute]
pub fn rust_node_fn(_attr: TokenStream, item: TokenStream) -> TokenStream {
    item

    // Lots to do
    // Simple macro: registers function in global registry at runtime
    // Could be extended further eventually
}