use super::{SearchLimits, SearchStep, SearchStop};
use crate::search::backtracking::stats::SearchStats;
use std::ops::ControlFlow;

struct Frame<S, D> {
    state: S,
    decisions: std::vec::IntoIter<D>,
    depth: usize,
}

pub fn visit_decisions<S, D>(
    initial: S,
    mut step: impl FnMut(&mut S) -> SearchStep<D>,
    mut apply: impl FnMut(&mut S, D),
    limits: SearchLimits,
    mut on_solution: impl FnMut(S) -> ControlFlow<()>,
) -> (SearchStats, SearchStop)
where
    S: Clone,
{
    let mut stats = SearchStats::default();
    let mut stack: Vec<Frame<S, D>> = Vec::new();
    let mut initial = Some((initial, 0usize));

    loop {
        if limits.max_visited.is_some_and(|max| stats.visited >= max) {
            let has_pending_work =
                initial.is_some() || stack.iter().any(|frame| frame.decisions.len() != 0);

            return (
                stats,
                if has_pending_work {
                    SearchStop::VisitLimit
                } else {
                    SearchStop::Exhausted
                },
            );
        }

        let (mut state, depth) = match initial.take() {
            Some(state) => state,
            None => loop {
                let Some(frame) = stack.last_mut() else {
                    return (stats, SearchStop::Exhausted);
                };

                if let Some(decision) = frame.decisions.next() {
                    let mut child = frame.state.clone();

                    apply(&mut child, decision);

                    break (child, frame.depth + 1);
                }

                stack.pop();
            },
        };

        stats.visit(depth);

        match step(&mut state) {
            SearchStep::Reject => {
                stats.rejected += 1;
            }

            SearchStep::Solved => {
                stats.solutions += 1;

                if on_solution(state).is_break() {
                    return (stats, SearchStop::StoppedByVisitor);
                }
            }

            SearchStep::Branch(decisions) => {
                stats.branches += 1;

                if decisions.is_empty() {
                    continue;
                }

                if limits.max_depth.is_some_and(|max| depth >= max) {
                    return (stats, SearchStop::DepthLimit);
                }

                stack.push(Frame {
                    state,
                    decisions: decisions.into_iter(),
                    depth,
                });
            }
        }
    }
}

pub fn backtrack_decisions<S, D>(
    initial: S,
    step: impl FnMut(&mut S) -> SearchStep<D>,
    apply: impl FnMut(&mut S, D),
) -> (Option<S>, SearchStats)
where
    S: Clone,
{
    let mut solution = None;

    let (stats, _) = visit_decisions(initial, step, apply, SearchLimits::default(), |state| {
        solution = Some(state);
        ControlFlow::Break(())
    });

    (solution, stats)
}
