#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ConstraintStatus {
    Satisfied,
    Undetermined,
    Violated,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Contradiction;

impl std::fmt::Display for Contradiction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Constraint contradiction")
    }
}

impl std::error::Error for Contradiction {}

/// Evaluates a constraint against the current partial state.
///
/// `Violated` must mean that no further narrowing of domains
/// can produce a valid solution within the current branch.
///
/// For a complete valid assignment, the constraint must
/// return `Satisfied`.
pub trait Constraint<S> {
    fn evaluate(&self, state: &S) -> ConstraintStatus;
}

impl<S, F> Constraint<S> for F
where
    F: Fn(&S) -> ConstraintStatus,
{
    fn evaluate(&self, state: &S) -> ConstraintStatus {
        self(state)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_evaluate_constraint_from_closure() {
        let constraint = |value: &i32| match *value {
            0 => ConstraintStatus::Undetermined,
            1 => ConstraintStatus::Satisfied,
            _ => ConstraintStatus::Violated,
        };

        assert_eq!(constraint.evaluate(&0), ConstraintStatus::Undetermined);
        assert_eq!(constraint.evaluate(&1), ConstraintStatus::Satisfied);
        assert_eq!(constraint.evaluate(&2), ConstraintStatus::Violated);
    }
}
