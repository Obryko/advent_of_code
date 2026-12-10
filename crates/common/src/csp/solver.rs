use crate::csp::worklist::{HashWorklist, Worklist};
use crate::search::backtracking::{SearchStep, backtrack};
use std::hash::Hash;

use super::constraint::{Constraint, ConstraintStatus, Contradiction};
use super::domain::Domain;
use super::heuristics::minimum_remaining_values;
use super::propagation::propagate;

pub trait CspProblem {
    type State;
    type Variable;
    type Domain: Domain;
    type Dependencies: IntoIterator<Item = Self::Variable>;

    fn variables(&self, state: &Self::State) -> impl Iterator<Item = Self::Variable>;

    fn domain<'a>(&self, state: &'a Self::State, variable: &Self::Variable) -> &'a Self::Domain;

    fn assign(
        &self,
        state: &mut Self::State,
        variable: &Self::Variable,
        value: <Self::Domain as Domain>::Value,
    );

    fn revise(
        &self,
        state: &mut Self::State,
        variable: &Self::Variable,
    ) -> Result<bool, Contradiction>;

    fn dependencies(&self, state: &Self::State, variable: &Self::Variable) -> Self::Dependencies;
}

pub fn solve_with_worklist<P, W>(
    problem: &P,
    initial: P::State,
    constraints: &[&dyn Constraint<P::State>],
    mut create_worklist: impl FnMut(&P::State) -> W,
) -> Option<P::State>
where
    P: CspProblem,
    P::State: Clone,
    W: Worklist<P::Variable>,
{
    backtrack(initial, &mut |state| {
        if problem
            .variables(state)
            .any(|variable| problem.domain(state, &variable).is_empty())
        {
            return SearchStep::Reject;
        }

        let mut worklist = create_worklist(state);
        worklist.extend(problem.variables(state));

        let propagation = propagate(
            state,
            worklist,
            |state, variable| problem.revise(state, variable),
            |state, variable| problem.dependencies(state, variable),
        );

        if propagation.is_err() {
            return SearchStep::Reject;
        }

        let mut all_satisfied = true;

        for constraint in constraints {
            match constraint.evaluate(state) {
                ConstraintStatus::Violated => {
                    return SearchStep::Reject;
                }
                ConstraintStatus::Undetermined => {
                    all_satisfied = false;
                }
                ConstraintStatus::Satisfied => {}
            }
        }

        if problem
            .variables(state)
            .any(|variable| problem.domain(state, &variable).is_empty())
        {
            return SearchStep::Reject;
        }

        let variable = minimum_remaining_values(problem.variables(state).map(|variable| {
            let count = problem.domain(state, &variable).len();
            (variable, count)
        }));

        let Some(variable) = variable else {
            return if all_satisfied {
                SearchStep::Solved
            } else {
                SearchStep::Reject
            };
        };

        let branches = problem
            .domain(state, &variable)
            .iter()
            .map(|value| {
                let mut next = (*state).clone();
                problem.assign(&mut next, &variable, value);
                next
            })
            .collect();

        SearchStep::Branch(branches)
    })
}

pub fn solve<P>(
    problem: &P,
    initial: P::State,
    constraints: &[&dyn Constraint<P::State>],
) -> Option<P::State>
where
    P: CspProblem,
    P::State: Clone,
    P::Variable: Clone + Eq + Hash,
{
    solve_with_worklist(problem, initial, constraints, |_| HashWorklist::new())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Clone, PartialEq, Eq)]
    struct TestDomain(Vec<u8>);

    impl Domain for TestDomain {
        type Value = u8;

        fn len(&self) -> usize {
            self.0.len()
        }

        fn contains(&self, value: u8) -> bool {
            self.0.contains(&value)
        }

        fn remove(&mut self, value: u8) -> bool {
            let previous = self.0.len();

            self.0.retain(|&candidate| candidate != value);

            previous != self.0.len()
        }

        fn iter(&self) -> impl Iterator<Item = u8> {
            self.0.iter().copied()
        }
    }
    struct EqualityProblem;

    impl CspProblem for EqualityProblem {
        type State = [TestDomain; 2];
        type Variable = usize;
        type Domain = TestDomain;
        type Dependencies = [usize; 1];

        fn variables(&self, _: &Self::State) -> impl Iterator<Item = usize> {
            0..2
        }

        fn domain<'a>(&self, state: &'a Self::State, variable: &usize) -> &'a TestDomain {
            &state[*variable]
        }

        fn assign(&self, state: &mut Self::State, variable: &usize, value: u8) {
            state[*variable] = TestDomain(vec![value]);
        }

        fn revise(&self, state: &mut Self::State, variable: &usize) -> Result<bool, Contradiction> {
            let index = *variable;
            let other = 1 - index;

            let previous = state[index].clone();

            for value in previous.iter() {
                if !state[other].contains(value) {
                    state[index].remove(value);
                }
            }

            if state[index].is_empty() {
                return Err(Contradiction);
            }

            Ok(previous != state[index])
        }

        fn dependencies(&self, _: &Self::State, variable: &usize) -> [usize; 1] {
            [1 - *variable]
        }
    }

    #[test]
    fn should_solve_problem() {
        let initial = [TestDomain(vec![1, 2]), TestDomain(vec![1, 2])];

        let result = solve(&EqualityProblem, initial, &[]);

        assert_eq!(result, Some([TestDomain(vec![1]), TestDomain(vec![1]),]));
    }

    #[test]
    fn should_reject_contradictory_domains() {
        let initial = [TestDomain(vec![1]), TestDomain(vec![2])];

        assert_eq!(solve(&EqualityProblem, initial, &[]), None);
    }

    #[test]
    fn should_backtrack_after_constraint_violation() {
        let initial = [TestDomain(vec![1, 2]), TestDomain(vec![1, 2])];

        let constraint = |state: &[TestDomain; 2]| match state[0].resolved() {
            Some(2) => ConstraintStatus::Satisfied,
            Some(_) => ConstraintStatus::Violated,
            None => ConstraintStatus::Undetermined,
        };

        let result = solve(&EqualityProblem, initial, &[&constraint]);

        assert_eq!(result, Some([TestDomain(vec![2]), TestDomain(vec![2]),]));
    }

    #[test]
    fn should_reject_empty_domain() {
        let initial = [TestDomain(vec![]), TestDomain(vec![1, 2])];

        assert_eq!(solve(&EqualityProblem, initial, &[]), None);
    }

    #[test]
    fn should_reject_unverified_solution() {
        let initial = [TestDomain(vec![1]), TestDomain(vec![1])];

        let constraint = |_: &[TestDomain; 2]| ConstraintStatus::Undetermined;

        assert_eq!(solve(&EqualityProblem, initial, &[&constraint]), None);
    }
}
