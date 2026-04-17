use crate::ast::{DiagnosticParse, Element, Markups};
use proc_macro2::TokenStream;
use quote::ToTokens;

pub fn parse_maud_macro(tokens: TokenStream) -> Result<Markups<Element>, syn::Error> {
    let parser = |input: syn::parse::ParseStream| {
        let mut diagnostics = Vec::new();
        let markups = Markups::<Element>::diagnostic_parse(input, &mut diagnostics)?;
        for diag in &diagnostics {
            dbg!(&diag);
        }
        Ok(markups)
    };
    syn::parse::Parser::parse2(parser, tokens)
}

pub fn format_markups(markups: &Markups<Element>) -> TokenStream {
    let mut out = TokenStream::new();
    markups.to_tokens(&mut out);
    out
}
