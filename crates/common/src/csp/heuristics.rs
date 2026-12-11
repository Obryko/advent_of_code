pub fn minimum_remaining_values<V>(variables: impl IntoIterator<Item = (V, usize)>) -> Option<V> {
    let mut best = None;

    for (variable, count) in variables {
        match count {
            0 | 1 => continue,
            2 => return Some(variable),
            _ => {
                if best.as_ref().is_none_or(|(_, previous)| count < *previous) {
                    best = Some((variable, count));
                }
            }
        }
    }

    best.map(|(variable, _)| variable)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_select_smallest_unresolved_domain() {
        let variables = [('A', 6), ('B', 1), ('C', 2), ('D', 3)];

        assert_eq!(minimum_remaining_values(variables), Some('C'));
    }

    #[test]
    fn should_return_none_when_all_resolved() {
        assert_eq!(minimum_remaining_values([('A', 1), ('B', 1)]), None);
    }

    #[test]
    fn should_stop_after_finding_two_candidates() {
        let variables = [('A', 5), ('B', 2)]
            .into_iter()
            .chain(std::iter::once_with(|| panic!("MRV should have stopped")));

        assert_eq!(minimum_remaining_values(variables), Some('B'));
    }

    #[test]
    fn should_ignore_empty_and_resolved_domains() {
        assert_eq!(
            minimum_remaining_values([('A', 0), ('B', 1), ('C', 4),]),
            Some('C')
        );
    }

    #[test]
    fn should_preserve_first_variable_on_tie() {
        assert_eq!(minimum_remaining_values([('A', 3), ('B', 3),]), Some('A'));
    }
}
