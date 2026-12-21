use tree_sitter::Node;

#[derive(Clone, Copy, PartialEq)]
enum Definition {
    Initial,
    Replaced,
    Unknown,
}

impl Definition {
    fn join(self, other: Self) -> Self {
        if self == other {
            self
        } else {
            Self::Unknown
        }
    }
}

struct Binding<'a> {
    name: &'a [u8],
    source: &'a [u8],
}

impl Binding<'_> {
    fn same(&self, node: Node<'_>) -> bool {
        node.kind() == "identifier" && &self.source[node.byte_range()] == self.name
    }

    // Inspect a single successor subtree. Any unmodeled operation may use the value.
    fn transfer(&self, node: Node<'_>, depth: u8) -> Option<Definition> {
        if depth == 0 {
            return None;
        }
        match node.kind() {
            "expression_statement" | "block" | "else_clause" if node.named_child_count() == 1 => {
                self.transfer(node.named_child(0)?, depth - 1)
            }
            "assignment_expression" => {
                let left = node.child_by_field_name("left")?;
                let right = node.child_by_field_name("right")?;
                (self.same(left) && scalar(right)).then_some(Definition::Replaced)
            }
            "if_expression" => {
                let condition = node.child_by_field_name("condition")?;
                if condition.kind() != "identifier" || self.same(condition) {
                    return None;
                }
                let yes = self.transfer(node.child_by_field_name("consequence")?, depth - 1)?;
                let no = match node.child_by_field_name("alternative") {
                    Some(other) => self.transfer(other, depth - 1)?,
                    None => Definition::Initial,
                };
                Some(yes.join(no))
            }
            _ => None,
        }
    }
}

fn scalar(n: Node<'_>) -> bool {
    matches!(
        n.kind(),
        "integer_literal" | "boolean_literal" | "char_literal"
    )
}

pub(crate) fn overwritten<'a>(decl: Node<'a>, source: &[u8]) -> Option<Node<'a>> {
    if decl.parent()?.kind() != "block" || !scalar(decl.child_by_field_name("value")?) {
        return None;
    }
    let pattern = decl.child_by_field_name("pattern")?;
    if pattern.kind() != "identifier" || decl.named_child(0)?.kind() != "mutable_specifier" {
        return None;
    }
    if decl
        .child_by_field_name("type")
        .is_some_and(|t| t.kind() != "primitive_type")
    {
        return None;
    }
    let var = Binding {
        name: &source[pattern.byte_range()],
        source,
    };
    let successor = decl.next_named_sibling()?;
    (var.transfer(successor, 16)? == Definition::Replaced).then_some(successor)
}
