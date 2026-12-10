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
