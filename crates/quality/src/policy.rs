use crate::Profile;
use tree_sitter::Node;

fn ignored_parse(n: Node<'_>, bytes: &[u8]) -> Option<()> {
    if n.child_by_field_name("pattern")?.kind() != "_" {
        return None;
    }
    let value = n.child_by_field_name("value")?;
    if value.kind() != "call_expression" {
        return None;
    }
    let mut function = value.child_by_field_name("function")?;
    if function.kind() == "generic_function" {
        function = function.child_by_field_name("function")?;
    }
    let method = function.child_by_field_name("field")?;
    (&bytes[method.byte_range()] == b"parse").then_some(())
}

pub fn review(n: Node<'_>, bytes: &[u8], profile: Profile) -> Option<(&'static str, usize, usize)> {
    match n.kind() {
        "unsafe_block" if profile.security => Some(("RS-UNSAFE-REVIEW@1", 1, 0)),
        "macro_invocation" if profile.security => {
            let name = n.child_by_field_name("macro")?;
            matches!(
                &bytes[name.byte_range()],
                b"dbg" | b"std::dbg" | b"::std::dbg"
            )
            .then_some(("RS-DEBUG-OUTPUT@1", 1, 0))
        }
        "let_declaration" if profile.quality => {
            ignored_parse(n, bytes).map(|_| ("RS-PARSE-DISCARD@1", 1, 0))
        }
        "source_file" | "declaration_list" if profile.architecture && n.named_child_count() > 8 => {
            let mut cursor = n.walk();
            let count = n
                .named_children(&mut cursor)
                .filter(|child| child.kind() == "mod_item")
                .count();
            (count > 8).then_some(("RS-MODULE-WIDTH@1", count, 8))
        }
        _ => None,
    }
}

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Category {
    Quality,
    Security,
    Architecture,
}
#[derive(Serialize, Deserialize, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Info,
    Low,
}
#[derive(Serialize, Deserialize, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Basis {
    SyntaxCount,
    ManualReview,
    LocalFlow,
}
#[derive(Serialize, Deserialize, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Evidence {
    pub category: Category,
    pub severity: Severity,
    pub basis: Basis,
}
pub(crate) fn evidence(rule: &str) -> Evidence {
    use Basis::*;
    use Category::*;
    use Severity::*;
    let (category, severity, basis) = match rule {
        "RS-DEBUG-OUTPUT@1" | "RS-UNSAFE-REVIEW@1" => (Security, Info, ManualReview),
        "RS-PARSE-DISCARD@1" => (Quality, Info, ManualReview),
        "FLOW-AFTER-RETURN@1" | "RS-INITIAL-OVERWRITE@1" => (Quality, Low, LocalFlow),
        "RS-MODULE-WIDTH@1" => (Architecture, Low, SyntaxCount),
        _ => (Quality, Low, SyntaxCount),
    };
    Evidence {
        category,
        severity,
        basis,
    }
}
