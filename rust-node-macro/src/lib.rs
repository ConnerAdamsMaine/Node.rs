use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, ItemFn};

#[proc_macro_attribute]
pub fn rust_node_fn(_attr: TokenStream, item: TokenStream) -> TokenStream {
    // Parse the input function
    let input_fn = parse_macro_input!(item as ItemFn);
    
    // For now, just return the function as-is (passthrough)
    // Later, you can add registration logic, validation, or code generation here
    
    let expanded = quote! {
        #input_fn
    };
    
    TokenStream::from(expanded)
}