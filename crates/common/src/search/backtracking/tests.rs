use super::*;

#[test]
fn should_return_solved_state() {
    let result = backtrack(42, &mut |_| SearchStep::Solved);

    assert_eq!(result, Some(42));
}

#[test]
fn should_reject_invalid_state() {
    let result = backtrack(42, &mut |_| SearchStep::Reject);

    assert_eq!(result, None);
}

#[test]
fn should_backtrack_after_rejected_branch() {
    let result = backtrack(0, &mut |state| match *state {
        0 => SearchStep::Branch(vec![1, 2]),
        1 => SearchStep::Reject,
        2 => SearchStep::Solved,
        _ => unreachable!(),
    });

    assert_eq!(result, Some(2));
}

#[test]
fn should_return_none_when_all_branches_fail() {
    let result = backtrack(0, &mut |state| match *state {
        0 => SearchStep::Branch(vec![1, 2]),
        _ => SearchStep::Reject,
    });

    assert_eq!(result, None);
}

#[test]
fn should_preserve_state_mutations() {
    let result = backtrack(1, &mut |state| {
        *state += 1;
        SearchStep::Solved
    });

    assert_eq!(result, Some(2));
}

#[test]
fn should_stop_after_first_solution() {
    let result = backtrack(0, &mut |state| match *state {
        0 => SearchStep::Branch(vec![1, 2]),
        1 => SearchStep::Solved,
        _ => panic!("Unnecessary branch"),
    });

    assert_eq!(result, Some(1));
}

#[test]
fn should_collect_search_stats() {
    let (result, stats) = backtrack_with_stats(0, &mut |state| match *state {
        0 => SearchStep::Branch(vec![1, 2]),
        1 => SearchStep::Reject,
        2 => SearchStep::Solved,
        _ => unreachable!(),
    });

    assert_eq!(result, Some(2));

    assert_eq!(
        stats,
        SearchStats {
            visited: 3,
            rejected: 1,
            branches: 1,
            solutions: 1,
            max_depth: 1,
        }
    );
}

#[test]
fn should_find_all_solutions() {
    let solutions = backtrack_all(0, |state| match *state {
        0 => SearchStep::Branch(vec![1, 2, 3]),
        2 => SearchStep::Reject,
        _ => SearchStep::Solved,
    });

    assert_eq!(solutions, vec![1, 3]);
}

#[test]
fn should_handle_deep_search_without_recursion() {
    let result = backtrack(0usize, &mut |state| {
        if *state == 100_000 {
            SearchStep::Solved
        } else {
            SearchStep::Branch(vec![*state + 1])
        }
    });

    assert_eq!(result, Some(100_000));
}

#[test]
fn should_apply_only_necessary_decisions() {
    let mut applied = Vec::new();

    let (result, stats) = backtrack_decisions(
        0,
        |state| {
            if *state == 0 {
                SearchStep::Branch(vec![1, 2, 3])
            } else {
                SearchStep::Solved
            }
        },
        |state, decision| {
            applied.push(decision);
            *state = decision;
        },
    );

    assert_eq!(result, Some(1));
    assert_eq!(applied, vec![1]);
    assert_eq!(stats.visited, 2);
}

#[test]
fn should_stop_when_visit_limit_is_reached() {
    use std::ops::ControlFlow;

    let (stats, stop) = visit_decisions(
        0usize,
        |_| SearchStep::Branch(vec![1]),
        |state, decision| *state += decision,
        SearchLimits {
            max_visited: Some(5),
            max_depth: None,
        },
        |_| ControlFlow::Continue(()),
    );

    assert_eq!(stats.visited, 5);
    assert_eq!(stop, SearchStop::VisitLimit);
}

#[test]
fn should_stop_when_depth_limit_is_reached() {
    use std::ops::ControlFlow;

    let (stats, stop) = visit_decisions(
        0usize,
        |_| SearchStep::Branch(vec![1]),
        |state, decision| *state += decision,
        SearchLimits {
            max_visited: None,
            max_depth: Some(3),
        },
        |_| ControlFlow::Continue(()),
    );

    assert_eq!(stats.max_depth, 3);
    assert_eq!(stop, SearchStop::DepthLimit);
}
