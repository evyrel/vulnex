use crate::language::Language;
use tree_sitter::Node;

#[derive(Clone, Copy, PartialEq)]
enum Exit {
    Returns,
    Unknown,
}

fn expression(node: Node<'_>) -> Node<'_> {
    if node.kind() == "expression_statement" {
        node.named_child(0).unwrap_or(node)
    } else {
        node
    }
}

// Only direct returns and exhaustive branches with returning tails are conclusive.
fn exit(node: Node<'_>, depth: u8) -> Exit {
    if depth == 0 {
        return Exit::Unknown;
    }
    let n = expression(node);
    match n.kind() {
        "return_expression" | "return_statement" => Exit::Returns,
        "block" | "compound_statement" | "statement_list" | "else_clause" => n
            .named_child_count()
            .checked_sub(1)
            .and_then(|i| n.named_child(i))
            .map_or(Exit::Unknown, |tail| exit(tail, depth - 1)),
        "if_expression" | "if_statement" => {
            if ["consequence", "alternative"].iter().all(|field| {
                n.child_by_field_name(field)
                    .is_some_and(|branch| exit(branch, depth - 1) == Exit::Returns)
            }) {
                Exit::Returns
            } else {
                Exit::Unknown
            }
        }
        _ => Exit::Unknown,
    }
}

pub(crate) fn after_exit(n: Node<'_>, language: Language) -> bool {
    let Some(block) = n.parent() else {
        return false;
    };
    let executable = match language {
        Language::Rust => {
            block.kind() == "block"
                && matches!(n.kind(), "expression_statement" | "let_declaration")
        }
        Language::Go => {
            block.kind() == "statement_list"
                && matches!(
                    n.kind(),
                    "expression_statement" | "assignment_statement" | "short_var_declaration"
                )
        }
        Language::C | Language::Cpp => {
            block.kind() == "compound_statement" && n.kind() == "expression_statement"
        }
    };
    executable
        && n.prev_named_sibling()
            .is_some_and(|prev| exit(prev, 16) == Exit::Returns)
}
