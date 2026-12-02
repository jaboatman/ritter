use ritter_types::grammar;
use tree_sitter::Node;

use crate::{Extract, NodeParseResult, ParseResult, extract::ExtractContext};

pub trait Rule: Extract<Output = Self, LeafFn = ()> {
    const RULE_NAME: &'static str;
    fn produce_ast() -> grammar::RuleDef;
    fn populate_grammar(grammar: &mut grammar::Grammar);
    fn rule_name() -> &'static str {
        Self::RULE_NAME
    }

    /// Extracts directly from a node.
    fn extract_node<'a>(n: Node<'a>, source: &[u8]) -> NodeParseResult<'a, Self>
    where
        Self: Sized,
    {
        let mut ctx = ExtractContext {
            last_pt: n.start_position(),
            last_idx: n.start_byte(),
            field_name: "",
            struct_name: Self::rule_name(),
        };
        // Extract the errors, and try to parse anyway.
        let mut errors = vec![];
        if n.has_error() {
            crate::error::collect_node_errors(n, |e| errors.push(e));
        }
        let result = Self::extract(&mut ctx, Some(n), source, ());
        NodeParseResult { result, errors }
    }
}

/// `Language` is used to represent the root type in a language.
pub trait Language: Rule {
    fn produce_grammar() -> grammar::Grammar;

    fn language() -> tree_sitter::Language;
    fn parse(input: &str) -> ParseResult<Self>;
}
