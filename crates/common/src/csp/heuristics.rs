pub fn minimum_remaining_values<V>(variables: impl IntoIterator<Item = (V, usize)>) -> Option<V> {
    variables
        .into_iter()
        .filter(|(_, count)| *count > 1)
        .min_by_key(|(_, count)| *count)
        .map(|(variable, _)| variable)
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
}
