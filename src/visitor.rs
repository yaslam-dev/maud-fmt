use crate::formatter::{format_markups, parse_maud_macro};
use syn::visit_mut::{self, VisitMut};

pub struct MaudFormatter;

impl VisitMut for MaudFormatter {
    fn visit_macro_mut(&mut self, node: &mut syn::Macro) {
        if let Some(ident) = node.path.get_ident() {
            if ident == "maud" || ident == "html" {
                if let Ok(markups) = parse_maud_macro(node.tokens.clone()) {
                    node.tokens = format_markups(&markups);
                }
            }
        }
        visit_mut::visit_macro_mut(self, node);
    }
}

// formatter.rs

#[cfg(test)]
mod tests {
    use super::*;
    use quote::quote;

    #[test]
    fn parse_and_format_maud_body() {
        let macro_body = quote! {
            div { p
                { "hello world" } }
        };

        println!("before: {}", macro_body);

        let parsed = parse_maud_macro(macro_body.clone()).expect("parse failed");
        let formatted = format_markups(&parsed);
        let formatted_str = formatted.to_string();

        println!("after:  {}", formatted_str);

        assert!(formatted_str.contains("div"));
        assert!(formatted_str.contains("p"));
        assert!(formatted_str.contains("hello world"));
    }
}
