pub mod extract;
pub mod language;
pub mod rule;
pub use extract::*;
pub use language::*;
use proc_macro2::Ident;
use proc_macro2::Span;
pub use rule::*;

use quote::quote;
use ritter_types::grammar::RuleDef;
use syn::Result;

/// Convert a RuleDef type to a builder statement equivalent of it.
fn rule_def_to_rule_def_expr(rule: &RuleDef) -> Result<proc_macro2::TokenStream> {
    let r = match rule {
        RuleDef::STRING { value } => quote! {
            ::ritter::grammar::RuleDef::STRING { value: (#value).to_string() }
        },
        RuleDef::PATTERN { value, flags } => {
            let flags = match flags {
                Some(s) => quote! { Some((#s).to_string()) },
                None => quote! { None },
            };
            quote! {
                ::ritter::grammar::RuleDef::PATTERN { value: (#value).to_string(), flags: #flags }
            }
        }
        RuleDef::SYMBOL { name } => quote! {
            ::ritter::grammar::RuleDef::SYMBOL { name: (#name).to_string() }
        },
        RuleDef::CHOICE { members } => {
            let members: Vec<_> = members
                .iter()
                .map(rule_def_to_rule_def_expr)
                .collect::<Result<_>>()?;
            quote! {
                ::ritter::grammar::RuleDef::CHOICE { members: vec![ #(#members),* ] }
            }
        }

        RuleDef::ALIAS {
            content,
            named,
            value,
        } => {
            let content = rule_def_to_rule_def_expr(content)?;
            quote! {
                ::ritter::grammar::RuleDef::ALIAS {
                    content: Box::new(#content),
                    named: #named,
                    value: (#value).to_string(),
                }
            }
        }
        RuleDef::FIELD { name, content } => {
            let content = rule_def_to_rule_def_expr(content)?;
            quote! {
                ::ritter::grammar::RuleDef::FIELD { name: (#name).to_string(), content: Box::new(#content) }
            }
        }
        RuleDef::SEQ { members } => {
            let members: Vec<_> = members
                .iter()
                .map(rule_def_to_rule_def_expr)
                .collect::<Result<_>>()?;
            quote! {
                ::ritter::grammar::RuleDef::SEQ { members: vec![ #(#members),* ] }
            }
        }
        RuleDef::REPEAT { content } => {
            let content = rule_def_to_rule_def_expr(content)?;
            quote! {
                ::ritter::grammar::RuleDef::REPEAT { content: Box::new(#content) }
            }
        }
        RuleDef::REPEAT1 { content } => {
            let content = rule_def_to_rule_def_expr(content)?;
            quote! {
                ::ritter::grammar::RuleDef::REPEAT1 { content: Box::new(#content) }
            }
        }
        RuleDef::PREC_DYNAMIC { value, content } => {
            let content = rule_def_to_rule_def_expr(content)?;
            quote! {
                ::ritter::grammar::RuleDef::PREC_DYNAMIC { value: #value, content: Box::new(#content) }
            }
        }
        RuleDef::PREC_LEFT { value, content } => {
            let content = rule_def_to_rule_def_expr(content)?;
            let value = match value {
                ritter_types::grammar::PrecedenceValue::Integer(i) => {
                    quote! {
                        ::ritter::grammar::PrecedenceValue::Integer(#i)
                    }
                }
                ritter_types::grammar::PrecedenceValue::Name(n) => {
                    quote! {
                        ::ritter::grammar::PrecedenceValue::Name((#n).to_string())
                    }
                }
            };
            quote! {
                ::ritter::grammar::RuleDef::PREC_LEFT { value: #value, content: Box::new(#content) }
            }
        }
        RuleDef::PREC_RIGHT { value, content } => {
            let content = rule_def_to_rule_def_expr(content)?;
            let value = match value {
                ritter_types::grammar::PrecedenceValue::Integer(i) => {
                    quote! {
                        ::ritter::grammar::PrecedenceValue::Integer(#i)
                    }
                }
                ritter_types::grammar::PrecedenceValue::Name(n) => {
                    quote! {
                        ::ritter::grammar::PrecedenceValue::Name((#n).to_string())
                    }
                }
            };
            quote! {
                ::ritter::grammar::RuleDef::PREC_RIGHT { value: #value, content: Box::new(#content) }
            }
        }
        RuleDef::PREC { value, content } => {
            let content = rule_def_to_rule_def_expr(content)?;
            let value = match value {
                ritter_types::grammar::PrecedenceValue::Integer(i) => {
                    quote! {
                        ::ritter::grammar::PrecedenceValue::Integer(#i)
                    }
                }
                ritter_types::grammar::PrecedenceValue::Name(n) => {
                    quote! {
                        ::ritter::grammar::PrecedenceValue::Name((#n).to_string())
                    }
                }
            };
            quote! {
                ::ritter::grammar::RuleDef::PREC { value: #value, content: Box::new(#content) }
            }
        }
        RuleDef::TOKEN { content } => {
            let content = rule_def_to_rule_def_expr(content)?;
            quote! {
                ::ritter::grammar::RuleDef::TOKEN { content: Box::new(#content) }
            }
        }
        RuleDef::IMMEDIATE_TOKEN { content } => {
            let content = rule_def_to_rule_def_expr(content)?;
            quote! {
                ::ritter::grammar::RuleDef::IMMEDIATE_TOKEN { content: Box::new(#content) }
            }
        }
        RuleDef::BLANK => {
            // TODO: This seems wrong.
            quote! {
                ::ritter::grammar::RuleDef::BLANK
            }
        }
        RuleDef::RESERVED { .. } => unreachable!("RESERVED not supported in this context"),
    };
    Ok(r)
}

fn rule_def_to_grammar_extract(rule: &RuleDef) -> Result<proc_macro2::TokenStream> {
    let r = match rule {
        RuleDef::STRING { .. } => quote! {},
        RuleDef::PATTERN { .. } => quote! {},
        RuleDef::SYMBOL { name } => {
            let ty = Ident::new(name, Span::call_site());
            quote! {
                <#ty as ::ritter::rule::Rule>::populate_grammar(g);
            }
        }
        RuleDef::CHOICE { members } => {
            let members: Vec<_> = members
                .iter()
                .map(rule_def_to_grammar_extract)
                .collect::<Result<_>>()?;
            quote! {
                #(#members)*
            }
        }

        RuleDef::ALIAS { content, .. } => rule_def_to_grammar_extract(content)?,
        RuleDef::FIELD { name: _, content } => rule_def_to_grammar_extract(content)?,
        RuleDef::SEQ { members } => {
            let members: Vec<_> = members
                .iter()
                .map(rule_def_to_grammar_extract)
                .collect::<Result<_>>()?;
            quote! {
                #(#members)*
            }
        }
        RuleDef::REPEAT { content } => rule_def_to_grammar_extract(content)?,
        RuleDef::REPEAT1 { content } => rule_def_to_grammar_extract(content)?,
        RuleDef::PREC_DYNAMIC { value: _, content } => rule_def_to_grammar_extract(content)?,
        RuleDef::PREC_LEFT { value: _, content } => rule_def_to_grammar_extract(content)?,
        RuleDef::PREC_RIGHT { value: _, content } => rule_def_to_grammar_extract(content)?,
        RuleDef::PREC { value: _, content } => rule_def_to_grammar_extract(content)?,
        RuleDef::TOKEN { content } => rule_def_to_grammar_extract(content)?,
        RuleDef::IMMEDIATE_TOKEN { content } => rule_def_to_grammar_extract(content)?,
        RuleDef::BLANK => quote! {},
        RuleDef::RESERVED { .. } => unreachable!("RESERVED not supported in this context"),
    };
    Ok(r)
}
