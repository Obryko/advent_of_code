#[cfg(test)]
mod tests;

pub enum SearchStep<S> {
    Reject,
    Solved,
    Branch(Vec<S>),
}

pub fn backtrack<S>(mut state: S, step: &mut impl FnMut(&mut S) -> SearchStep<S>) -> Option<S> {
    match step(&mut state) {
        SearchStep::Reject => None,
        SearchStep::Solved => Some(state),
        SearchStep::Branch(states) => states.into_iter().find_map(|next| backtrack(next, step)),
    }
}
