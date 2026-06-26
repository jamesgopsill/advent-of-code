use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, ItemFn, LitStr};

#[proc_macro_attribute]
pub fn solve_puzzle(attr: TokenStream, item: TokenStream) -> TokenStream {
    let path_lit = parse_macro_input!(attr as LitStr);
    let path_value = path_lit.value(); // This is the actual String

    // Parse the function itself
    let input_fn = parse_macro_input!(item as ItemFn);
    let input_name = &input_fn.sig.ident;

    let expanded = quote! {
        // Add the main function
        fn main() {
            let input = std::fs::read_to_string(#path_value).unwrap();
            let result = #input_name(&input);
            println!("Result: {result}");
        }

        // Keep the original function
        #input_fn
    };

    TokenStream::from(expanded)
}
