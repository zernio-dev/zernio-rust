use super::operations_gen::OPERATIONS;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorLocation {
    None,
    Query,
    Body,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Operation {
    pub method: &'static str,
    pub path: &'static str,
    pub idempotency_required: bool,
    pub cursor: CursorLocation,
}

pub fn find_operation(method: &str, path: &str) -> Option<&'static Operation> {
    let requested: Vec<&str> = path.trim_matches('/').split('/').collect();
    OPERATIONS
        .iter()
        .filter(|operation| operation.method.eq_ignore_ascii_case(method))
        .filter_map(|operation| {
            literal_matches(operation.path, &requested).map(|literals| (literals, operation))
        })
        .max_by_key(|(literals, _)| *literals)
        .map(|(_, operation)| operation)
}

fn literal_matches(template: &str, requested: &[&str]) -> Option<usize> {
    let segments: Vec<&str> = template.trim_matches('/').split('/').collect();
    if segments.len() != requested.len() {
        return None;
    }
    let mut literals = 0;
    for (segment, value) in segments.iter().zip(requested) {
        if segment.starts_with('{') && segment.ends_with('}') {
            if value.is_empty() {
                return None;
            }
            continue;
        }
        if segment != value {
            return None;
        }
        literals += 1;
    }
    Some(literals)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn literal_segments_win_over_path_parameters() {
        let operation = find_operation("GET", "/accounts/groups").expect("operation");
        assert_eq!(operation.path, "/accounts/groups");
    }

    #[test]
    fn path_parameters_match_any_value() {
        let operation = find_operation("DELETE", "/accounts/groups/grp_123").expect("operation");
        assert_eq!(operation.path, "/accounts/groups/{groupId}");
    }

    #[test]
    fn idempotency_and_cursor_come_from_the_spec() {
        let create = find_operation("post", "/accounts/groups").expect("operation");
        assert!(create.idempotency_required);
        let list = find_operation("GET", "/accounts").expect("operation");
        assert!(!list.idempotency_required);
        assert_eq!(list.cursor, CursorLocation::Query);
    }

    #[test]
    fn unknown_paths_have_no_operation() {
        assert!(find_operation("GET", "/not-a-route/at/all/really").is_none());
    }
}
