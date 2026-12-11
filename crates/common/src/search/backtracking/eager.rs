use super::{SearchStats, SearchStep};

pub fn backtrack<S>(state: S, step: &mut impl FnMut(&mut S) -> SearchStep<S>) -> Option<S> {
    backtrack_with_stats(state, step).0
}
pub fn backtrack_all<S>(initial: S, mut step: impl FnMut(&mut S) -> SearchStep<S>) -> Vec<S> {
    let mut solutions = Vec::new();
    let mut stack = vec![initial];

    while let Some(mut state) = stack.pop() {
        match step(&mut state) {
            SearchStep::Reject => {}
            SearchStep::Solved => solutions.push(state),
            SearchStep::Branch(states) => {
                stack.extend(states.into_iter().rev());
            }
        }
    }

    solutions
}

pub fn backtrack_with_stats<S>(
    state: S,
    step: &mut impl FnMut(&mut S) -> SearchStep<S>,
) -> (Option<S>, SearchStats) {
    let mut stats = SearchStats::default();
    let mut stack = vec![(state, 0usize)];

    while let Some((mut state, depth)) = stack.pop() {
        stats.visit(depth);

        match step(&mut state) {
            SearchStep::Reject => {
                stats.rejected += 1;
            }
            SearchStep::Solved => {
                stats.solutions += 1;
                return (Some(state), stats);
            }
            SearchStep::Branch(states) => {
                stats.branches += 1;

                stack.extend(states.into_iter().rev().map(|state| (state, depth + 1)));
            }
        }
    }

    (None, stats)
}
