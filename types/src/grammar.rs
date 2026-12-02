//! Grammar related functions.
use std::collections::HashSet;

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

/// Type for the JSON representation of a grammar, mostly copied from `tree_sitter_generate`.
#[derive(Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Grammar {
    pub name: String,
    pub word: Option<String>,
    pub rules: IndexMap<String, RuleDef>,
    pub extras: Vec<RuleDef>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(tag = "type")]
#[allow(non_camel_case_types)]
#[allow(clippy::upper_case_acronyms)]
pub enum RuleDef {
    ALIAS {
        content: Box<RuleDef>,
        named: bool,
        value: String,
    },
    BLANK,
    STRING {
        value: String,
    },
    PATTERN {
        value: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        flags: Option<String>,
    },
    SYMBOL {
        name: String,
    },
    CHOICE {
        members: Vec<RuleDef>,
    },
    FIELD {
        name: String,
        content: Box<RuleDef>,
    },
    SEQ {
        members: Vec<RuleDef>,
    },
    REPEAT {
        content: Box<RuleDef>,
    },
    REPEAT1 {
        content: Box<RuleDef>,
    },
    PREC_DYNAMIC {
        value: i32,
        content: Box<RuleDef>,
    },
    PREC_LEFT {
        value: PrecedenceValue,
        content: Box<RuleDef>,
    },
    PREC_RIGHT {
        value: PrecedenceValue,
        content: Box<RuleDef>,
    },
    PREC {
        value: PrecedenceValue,
        content: Box<RuleDef>,
    },
    TOKEN {
        content: Box<RuleDef>,
    },
    IMMEDIATE_TOKEN {
        content: Box<RuleDef>,
    },
    RESERVED {
        context_name: String,
        content: Box<RuleDef>,
    },
}

impl RuleDef {
    pub fn is_symbol(&self) -> bool {
        matches!(self, RuleDef::SYMBOL { .. })
    }

    pub fn is_blank(&self) -> bool {
        matches!(self, RuleDef::BLANK)
    }

    pub fn optional(rule: RuleDef) -> RuleDef {
        RuleDef::CHOICE {
            members: vec![RuleDef::BLANK, rule],
        }
    }

    pub fn as_optional(&self) -> Option<&RuleDef> {
        match self {
            Self::CHOICE { members } => match members.as_slice() {
                &[ref rule, RuleDef::BLANK] | &[RuleDef::BLANK, ref rule] => Some(rule),
                _ => None,
            },
            Self::PREC { value: _, content }
            | Self::PREC_LEFT { value: _, content }
            | Self::PREC_RIGHT { value: _, content }
            | Self::PREC_DYNAMIC { value: _, content } => content.as_optional(),
            _ => None,
        }
    }

    /// Pull out a sequence, including through precedence unwrapping.
    pub fn as_seq(&self) -> Option<&[RuleDef]> {
        match self {
            Self::SEQ { members } => Some(members),
            Self::PREC { value: _, content }
            | Self::PREC_LEFT { value: _, content }
            | Self::PREC_RIGHT { value: _, content }
            | Self::PREC_DYNAMIC { value: _, content } => content.as_seq(),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(untagged)]
pub enum PrecedenceValue {
    Integer(i32),
    Name(String),
}

impl From<i32> for PrecedenceValue {
    fn from(value: i32) -> Self {
        Self::Integer(value)
    }
}

impl Grammar {
    /// Starting from `rule_name`, find all symbols (named or anonymous) which can be reached.
    pub fn reachable_set<'a>(&'a self, rule_name: &str) -> Option<HashSet<&'a str>> {
        let mut set = HashSet::new();
        let (name, rule) = self.rules.get_key_value(rule_name)?;
        set.insert(name.as_str());
        self.compute_reachable(rule, &mut set)?;
        Some(set)
    }

    fn compute_reachable<'a>(
        &'a self,
        rule: &'a RuleDef,
        set: &mut HashSet<&'a str>,
    ) -> Option<()> {
        match rule {
            RuleDef::ALIAS {
                content,
                named: _,
                value,
            } => {
                if set.insert(value) {
                    self.compute_reachable(content, set)?;
                }
            }
            RuleDef::BLANK => {}
            RuleDef::STRING { value } => {
                set.insert(value.as_str());
            }
            RuleDef::PATTERN { value: _, flags: _ } => {}
            RuleDef::SYMBOL { name } => {
                // Don't repeat if we have already seen it before.
                if set.insert(name.as_str()) {
                    let rule = self.rules.get(name)?;
                    self.compute_reachable(rule, set)?;
                }
            }
            RuleDef::CHOICE { members } => {
                for member in members {
                    self.compute_reachable(member, set)?;
                }
            }
            RuleDef::FIELD { name: _, content } => self.compute_reachable(content, set)?,
            RuleDef::SEQ { members } => {
                for member in members {
                    self.compute_reachable(member, set)?;
                }
            }
            RuleDef::REPEAT { content } => self.compute_reachable(content, set)?,
            RuleDef::REPEAT1 { content } => self.compute_reachable(content, set)?,
            RuleDef::PREC_DYNAMIC { value: _, content } => self.compute_reachable(content, set)?,
            RuleDef::PREC_LEFT { value: _, content } => self.compute_reachable(content, set)?,
            RuleDef::PREC_RIGHT { value: _, content } => self.compute_reachable(content, set)?,
            RuleDef::PREC { value: _, content } => self.compute_reachable(content, set)?,
            RuleDef::TOKEN { content } => self.compute_reachable(content, set)?,
            RuleDef::IMMEDIATE_TOKEN { content } => self.compute_reachable(content, set)?,
            RuleDef::RESERVED {
                context_name: _,
                content,
            } => self.compute_reachable(content, set)?,
        }

        Some(())
    }

    /// Converts this grammar into an EBNF formatted string representation.
    ///
    /// Precedence, field, alias, and token wrappers are transparent. Patterns are rendered as
    /// `/regex/flags`.
    pub fn to_ebnf(&self) -> String {
        let mut out = String::new();
        for (name, rule) in &self.rules {
            out.push_str(name);
            out.push_str(" = ");
            out.push_str(&Self::rule_to_ebnf(rule, EbnfCtx::Top));
            out.push_str(" ;\n");
        }
        out
    }

    fn rule_to_ebnf(rule: &RuleDef, ctx: EbnfCtx) -> String {
        match rule {
            RuleDef::BLANK => "\"\"".to_string(),
            RuleDef::STRING { value } => format!("\"{}\"", escape_ebnf(value)),
            RuleDef::PATTERN { value, flags } => {
                format!(
                    "/{}/{}",
                    value.replace('/', "\\/"),
                    flags.as_deref().unwrap_or("")
                )
            }
            RuleDef::SYMBOL { name } => name.clone(),
            RuleDef::ALIAS { content, .. }
            | RuleDef::FIELD { content, .. }
            | RuleDef::PREC_DYNAMIC { content, .. }
            | RuleDef::PREC_LEFT { content, .. }
            | RuleDef::PREC_RIGHT { content, .. }
            | RuleDef::PREC { content, .. }
            | RuleDef::TOKEN { content }
            | RuleDef::IMMEDIATE_TOKEN { content }
            | RuleDef::RESERVED { content, .. } => Self::rule_to_ebnf(content, ctx),
            RuleDef::REPEAT { content } => {
                format!("{{ {} }}", Self::rule_to_ebnf(content, EbnfCtx::Top))
            }
            RuleDef::REPEAT1 { content } => {
                let inner = Self::rule_to_ebnf(content, EbnfCtx::Seq);
                format!("{inner}, {{ {inner} }}")
            }
            RuleDef::CHOICE { members } => {
                if let Some(inner) = rule.as_optional() {
                    return format!("[ {} ]", Self::rule_to_ebnf(inner, EbnfCtx::Top));
                }
                let s = members
                    .iter()
                    .map(|m| Self::rule_to_ebnf(m, EbnfCtx::Choice))
                    .collect::<Vec<_>>()
                    .join(" | ");
                s.paren_if(ctx != EbnfCtx::Top)
            }
            RuleDef::SEQ { members } => {
                let s = members
                    .iter()
                    .map(|m| Self::rule_to_ebnf(m, EbnfCtx::Seq))
                    .collect::<Vec<_>>()
                    .join(", ");
                if members.is_empty() {
                    "\"\"".to_string()
                } else {
                    s
                }
            }
        }
    }
}

/// Context in which a sub-expression is rendered, used to decide on parenthesization.
#[derive(Clone, Copy, PartialEq, Eq)]
enum EbnfCtx {
    Top,
    Choice,
    Seq,
}

trait ParenIf {
    fn paren_if(self, wrap: bool) -> String;
}

impl ParenIf for String {
    fn paren_if(self, wrap: bool) -> String {
        if wrap { format!("( {self} )") } else { self }
    }
}

fn escape_ebnf(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}
