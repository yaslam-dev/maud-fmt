mod ast;
mod formatter;
mod visitor;

use proc_macro2::TokenStream;
use quote::ToTokens;
use std::io::{self, Read, Write};
use syn::visit_mut::VisitMut;
use visitor::MaudFormatter;

fn format_rust_file(tokens: TokenStream) -> Result<TokenStream, syn::Error> {
    let mut file: syn::File = syn::parse2(tokens)?;
    MaudFormatter.visit_file_mut(&mut file);
    Ok(file.to_token_stream())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input)?;

    let tokens = syn::parse_str(&input)?;
    let formatted_tokens = format_rust_file(tokens)?;
    let output = formatted_tokens.to_string();

    io::stdout().write_all(output.as_bytes())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use quote::quote;

    #[test]
    fn formats_maud_macro_in_file() {
        let input = quote! {
            fn main() {
                let _ = maud! { div { p { "hello world" } } };
            }
        };

        let expected_output = quote! {
            fn main() {
                let _ = maud! { div { p { "hello world" } } };
            }
        };

        let result = format_rust_file(input).unwrap();
        // Compare the normalized string representations
        assert_eq!(
            result.to_string().replace(" ", ""),
            expected_output.to_string().replace(" ", "")
        );
    }
}
