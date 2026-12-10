use super::worklist::Worklist;

pub fn propagate<S, V, E, I, W>(
    state: &mut S,
    mut worklist: W,
    mut revise: impl FnMut(&mut S, &V) -> Result<bool, E>,
    mut dependencies: impl FnMut(&S, &V) -> I,
) -> Result<(), E>
where
    W: Worklist<V>,
    I: IntoIterator<Item = V>,
{
    while let Some(variable) = worklist.pop_front() {
        if revise(state, &variable)? {
            for dependent in dependencies(state, &variable) {
                worklist.push_front(dependent);
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::csp::worklist::HashWorklist;

    #[test]
    fn should_propagate_until_fixed_point() {
        let mut state = [1, 0, 0];

        let result: Result<(), ()> = propagate(
            &mut state,
            [1usize, 2].into_iter().collect::<HashWorklist<_>>(),
            |state, &index| {
                let previous = state[index];
                state[index] = state[index - 1];

                Ok(previous != state[index])
            },
            |_, &index| (index + 1 < 3).then_some(index + 1),
        );

        assert!(result.is_ok());
        assert_eq!(state, [1, 1, 1]);
    }

    #[test]
    fn should_return_contradiction() {
        let result = propagate(
            &mut (),
            [0].into_iter().collect::<HashWorklist<_>>(),
            |_, _| Err("Contradiction"),
            |_, _| Vec::new(),
        );

        assert_eq!(result, Err("Contradiction"));
    }
}
