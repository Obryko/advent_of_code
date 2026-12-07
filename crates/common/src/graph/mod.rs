#[cfg(test)]
mod tests;

use crate::search::bfs::bfs;
use std::collections::{HashMap, HashSet};
use std::hash::Hash;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GraphKind {
    Directed,
    #[default]
    Undirected,
}

#[derive(Debug, Clone, Default)]
pub struct Graph<N> {
    kind: GraphKind,
    adjacency: HashMap<N, HashSet<N>>,
}

impl<N> Graph<N>
where
    N: Eq + Hash + Clone,
{
    #[must_use]
    pub fn new(kind: GraphKind) -> Self {
        Self {
            kind,
            adjacency: HashMap::new(),
        }
    }
    #[must_use]
    pub fn directed() -> Self {
        Self::new(GraphKind::Directed)
    }
    #[must_use]
    pub fn undirected() -> Self {
        Self::new(GraphKind::Undirected)
    }

    #[must_use]
    pub fn is_kind(&self, kind: GraphKind) -> bool {
        self.kind == kind
    }

    pub fn add_node(&mut self, node: N) {
        self.adjacency.entry(node).or_default();
    }
    pub fn add_edge(&mut self, from: N, to: N) {
        if from == to {
            return;
        }
        self.adjacency
            .entry(from.clone())
            .or_default()
            .insert(to.clone());

        match self.kind {
            GraphKind::Directed => {
                self.adjacency.entry(to).or_default();
            }
            GraphKind::Undirected => {
                self.adjacency.entry(to).or_default().insert(from);
            }
        }
    }

    pub fn remove_node(&mut self, node: &N) -> bool {
        let Some(neighbors) = self.adjacency.remove(node) else {
            return false;
        };

        match self.kind {
            GraphKind::Directed => {
                self.adjacency.values_mut().for_each(|adj| {
                    adj.remove(node);
                });
            }
            GraphKind::Undirected => {
                for neighbor in neighbors {
                    if let Some(adj) = self.adjacency.get_mut(&neighbor) {
                        adj.remove(node);
                    }
                }
            }
        }

        true
    }
    pub fn remove_edge(&mut self, from: &N, to: &N) -> bool {
        if from == to {
            return false;
        }

        match self.kind {
            GraphKind::Directed => self
                .adjacency
                .get_mut(from)
                .is_some_and(|adj| adj.remove(to)),

            GraphKind::Undirected => {
                let [Some(source), Some(target)] = self.adjacency.get_disjoint_mut([from, to])
                else {
                    return false;
                };

                if !source.contains(to) || !target.contains(from) {
                    return false;
                }

                source.remove(to);
                target.remove(from);

                true
            }
        }
    }

    pub fn contains_node(&self, node: &N) -> bool {
        self.adjacency.contains_key(node)
    }
    pub fn contains_edge(&self, from: &N, to: &N) -> bool {
        self.adjacency.get(from).is_some_and(|adj| adj.contains(to))
    }

    #[must_use]
    pub fn node_count(&self) -> usize {
        self.adjacency.len()
    }
    #[must_use]
    pub fn edge_count(&self) -> usize {
        let divider = match self.kind {
            GraphKind::Directed => 1,
            GraphKind::Undirected => 2,
        };
        self.adjacency.values().map(HashSet::len).sum::<usize>() / divider
    }

    pub fn nodes(&self) -> impl Iterator<Item = &N> {
        self.adjacency.keys()
    }
    pub fn neighbors(&self, node: &N) -> impl Iterator<Item = &N> {
        let incoming = (self.kind == GraphKind::Directed).then(|| self.in_neighbors(node));

        self.out_neighbors(node).chain(
            incoming
                .into_iter()
                .flatten()
                .filter(move |neighbor| !self.contains_edge(node, *neighbor)),
        )
    }

    pub fn in_neighbors(&self, node: &N) -> impl Iterator<Item = &N> {
        self.adjacency
            .iter()
            .filter_map(move |(n, adj)| adj.contains(node).then_some(n))
    }

    pub fn out_neighbors(&self, node: &N) -> impl Iterator<Item = &N> {
        self.adjacency.get(node).into_iter().flatten()
    }

    pub fn degree(&self, node: &N) -> Option<usize> {
        if self.kind == GraphKind::Undirected {
            return self.out_degree(node);
        }
        self.out_degree(node)
            .zip(self.in_degree(node))
            .map(|(out_degree, in_degree)| out_degree + in_degree)
    }
    pub fn in_degree(&self, node: &N) -> Option<usize> {
        if self.kind == GraphKind::Undirected {
            return self.out_degree(node);
        }

        self.adjacency.get(node)?;

        Some(self.in_neighbors(node).count())
    }
    pub fn out_degree(&self, node: &N) -> Option<usize> {
        self.adjacency.get(node).map(HashSet::len)
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.adjacency.is_empty()
    }

    pub fn nodes_with_degree(&self, degree: usize) -> impl Iterator<Item = &N> + '_ {
        self.nodes()
            .filter(move |node| self.degree(node) == Some(degree))
    }

    #[must_use]
    pub fn min_degree(&self) -> Option<usize> {
        self.nodes().filter_map(|node| self.degree(node)).min()
    }

    #[must_use]
    pub fn max_degree(&self) -> Option<usize> {
        self.nodes().filter_map(|node| self.degree(node)).max()
    }
    pub fn is_regular(&self) -> bool {
        self.min_degree() == self.max_degree()
    }

    #[must_use]
    pub fn is_connected(&self) -> bool {
        self.is_weakly_connected()
    }

    #[must_use]
    pub fn is_weakly_connected(&self) -> bool {
        self.nodes()
            .next()
            .is_some_and(|node| bfs(&node, |&n| self.neighbors(n)).len() == self.node_count())
    }

    #[must_use]
    pub fn is_strongly_connected(&self) -> bool {
        if self.is_kind(GraphKind::Undirected) {
            return self.is_weakly_connected();
        }

        self.nodes().next().is_some_and(|node| {
            let count = self.node_count();

            bfs(&node, |&n| self.out_neighbors(n)).len() == count
                && bfs(&node, |&n| self.in_neighbors(n)).len() == count
        })
    }

    pub fn degree_distribution(&self) -> HashMap<usize, usize> {
        self.nodes()
            .filter_map(|node| self.degree(node))
            .fold(HashMap::new(), |mut acc, degree| {
                *acc.entry(degree).or_default() += 1;
                acc
            })
    }
}
