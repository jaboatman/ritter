use crate::errors::IteratorExt;

use super::rule_def_to_grammar_extract;
use super::rule_def_to_rule_def_expr;
use proc_macro2::{Ident, Span};
use quote::quote;
use ritter_common::expansion::{ExpansionState, LanguageDerive};
use syn::{DeriveInput, Result};

pub fn expand_language(input: DeriveInput) -> Result<proc_macro2::TokenStream> {
    let d = LanguageDerive::from_derive_input_known(input.clone())?;
    let mut ctx = ExpansionState::new();
    ritter_common::expansion::process_language(d, &mut ctx)?;
    // If it is language, then we need to generate the corresponding functions.
    let (ident, lang) = ctx
        .language_rule
        .expect("Language rule not set; bug in ritter");
    let name = lang.name().unwrap_or_else(|| ident.to_string());
    let tree_sitter_ident = Ident::new(&format!("tree_sitter_{name}"), Span::call_site());

    let root_type_docstr = format!("[`{ident}`]");
    let word = match ctx.grammar.word {
        Some(w) => quote! { Some(#w.to_owned()) },
        None => quote! { None },
    };

    let extras: Vec<_> = ctx
        .grammar
        .extras
        .iter()
        .map(rule_def_to_rule_def_expr)
        .sift()?;

    let extras_g: Vec<_> = ctx
        .grammar
        .extras
        .iter()
        .map(rule_def_to_grammar_extract)
        .sift()?;

    Ok(quote! {
        impl ::ritter::rule::Language for #ident {
            fn produce_grammar() -> ::ritter::grammar::Grammar {
                let root = <Self as ::ritter::rule::Rule>::RULE_NAME;
                let mut grammar = ::ritter::grammar::Grammar {
                    name: #name.to_owned(),
                    word: #word,
                    rules: Default::default(),
                    extras: vec![#(#extras),*],
                };

                // `source_file` must be the first rule for tree-sitter, so reserve its slot
                // before anything else is inserted.
                grammar
                    .rules
                    .insert("source_file".to_string(), ::ritter::grammar::RuleDef::BLANK);

                let g = &mut grammar;

                <Self as ::ritter::rule::Rule>::populate_grammar(g);
                #(#extras_g)*

                let root_rule = grammar.rules.get(root).cloned();
                if let Some(root_rule) = root_rule {
                    grammar.rules.insert("source_file".to_string(), root_rule);
                }

                grammar
            }

            fn language() -> ::ritter::tree_sitter::Language {
                unsafe extern "C" {
                    fn #tree_sitter_ident() -> ::ritter::tree_sitter::Language;
                }
                unsafe { #tree_sitter_ident() }
            }
            /// Parse an input string according to the grammar. Returns either any parsing errors that happened, or a
            #[doc = #root_type_docstr]
            /// instance containing the parsed structured data.
            fn parse(input: &str) -> ::ritter::ParseResult<Self> {
                ::ritter::__private::parse(input, Self::language)
            }
        }
    })
}
