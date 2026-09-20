//! A persona: the standing contact graph of a *qualifying person*, and the
//! cost of that person's own individuation — χ, not σ.
//!
//! [`scenario`](crate::scenario) answers "how expensive is it to *reach* a
//! given contact position from the undifferentiated medium." This module
//! answers a different, prior question: given that some contact position
//! (the Stadtrat plenum, a professor's inbox, a manufacturing workshop) is
//! only ever actually granted to a *specific kind* of person — not to
//! anyone who sends an email — what does it cost for a person to **be**
//! that kind of agent at all?
//!
//! The two questions use different kernel primitives on purpose:
//!
//! * A scenario is a [`MediumGraph`](closure_kernel::MediumGraph): positions
//!   plus a distinguished medium ⊥, and σ(v) is a per-vertex max-flow
//!   separation against ⊥ (Theorem 3.2).
//! * A persona is a plain [`ContactGraph`](closure_kernel::ContactGraph): no
//!   medium at all, because there is no "outside" a person is being
//!   separated from here — only the traits, credentials, and standing
//!   relationships that jointly constitute *this* person as distinguishable
//!   from an arbitrary member of the population. χ is the graph's global
//!   separation cost (Def. 2.3, computed by Stoer–Wagner in cubic time),
//!   exactly the quantity [`Agent::chi`](closure_kernel::Agent::chi) caches
//!   for a runtime agent. A low χ means the qualifying bundle has a cheap
//!   internal seam — drop one or two traits and the person stops being
//!   distinguishable as "that kind of agent" at all, which is the formal
//!   sense in which "not anyone can pull that off."
//!
//! Edge weights here are the cost of *acquiring or maintaining the joint
//! bond* between two traits — e.g. the edge between "PhD" and "published
//! hydrofoil-relevant research" is cheap once both already hold (they
//! usually arrive together), while the edge between "no institutional
//! affiliation" and "Stadtrat sponsor's trust" is expensive (an outsider has
//! to manufacture that trust from nothing). The comment beside each edge
//! records the reasoning.

use crate::scenario::PositionReport;
use closure_kernel::{ContactGraph, EdgeWeight, Position};
use serde::Serialize;
use std::collections::BTreeMap;

/// A standing (medium-free) graph of the traits that jointly constitute one
/// qualifying persona.
#[derive(Debug)]
pub struct PersonaBuilder {
    pub name: String,
    pub role: String,
    names: Vec<String>,
    edges: Vec<(String, String, EdgeWeight)>,
}

impl PersonaBuilder {
    #[must_use]
    pub fn new(name: impl Into<String>, role: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            role: role.into(),
            names: Vec::new(),
            edges: Vec::new(),
        }
    }

    /// Declare a trait (a credential, relationship, or track-record item).
    /// Idempotent.
    pub fn trait_(&mut self, name: impl Into<String>) -> &mut Self {
        let name = name.into();
        if !self.names.contains(&name) {
            self.names.push(name);
        }
        self
    }

    /// A weighted bond between two traits: the cost of holding both jointly,
    /// as opposed to holding either alone.
    pub fn bond(&mut self, a: impl Into<String>, b: impl Into<String>, w: EdgeWeight) -> &mut Self {
        let (a, b) = (a.into(), b.into());
        self.trait_(a.clone());
        self.trait_(b.clone());
        self.edges.push((a, b, w));
        self
    }

    fn build(&self) -> anyhow::Result<(ContactGraph, BTreeMap<String, Position>)> {
        let index: BTreeMap<String, Position> = self
            .names
            .iter()
            .enumerate()
            .map(|(i, n)| (n.clone(), i as Position))
            .collect();

        let mut graph = ContactGraph::new(index.len() as u32);
        for (a, b, w) in &self.edges {
            graph.add_edge(index[a], index[b], *w)?;
        }
        Ok((graph, index))
    }

    /// Compute χ (the graph's global separation cost) and, for context, the
    /// per-trait cost of cutting that single trait away from the rest of the
    /// bundle — the traits with the lowest individual cut cost are the
    /// cheapest single points of failure in the persona.
    pub fn report(&self) -> anyhow::Result<PersonaReport> {
        let (graph, index) = self.build()?;

        if index.len() < 2 {
            anyhow::bail!("a persona needs at least two traits to have a separation cost at all");
        }

        let chi = graph
            .separation_cost()
            .expect("built with >= 2 traits and >= 1 bond, so a cut exists");

        let mut traits = Vec::with_capacity(index.len());
        for (name, pos) in &index {
            let singleton_cut = graph.cut_weight(&std::collections::BTreeSet::from([*pos]));
            traits.push(PositionReport {
                name: name.clone(),
                separation_cost: singleton_cut,
                determinate: true,
                minimiser_count: 1,
            });
        }
        traits.sort_by(|a, b| {
            a.separation_cost
                .partial_cmp(&b.separation_cost)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        Ok(PersonaReport {
            name: self.name.clone(),
            role: self.role.clone(),
            trait_count: index.len() as u32,
            bond_count: self.edges.len(),
            chi,
            floor: graph.floor(),
            weakest_trait: traits.first().cloned(),
            traits,
        })
    }
}

/// Full report for one persona: χ, and the per-trait breakdown.
#[derive(Debug, Clone, Serialize)]
pub struct PersonaReport {
    pub name: String,
    pub role: String,
    pub trait_count: u32,
    pub bond_count: usize,
    /// χ: the global minimum cut of the standing graph — the cost of
    /// separating this bundle of traits from an arbitrary member of the
    /// population at all (Def. 2.3, Theorem 9.3's conserved invariant).
    pub chi: EdgeWeight,
    /// β: the cheapest single bond anywhere in the graph.
    pub floor: Option<EdgeWeight>,
    /// The trait whose own cut (isolating it alone from every other trait)
    /// is cheapest — the single weakest link in the qualifying bundle.
    /// Reuses [`PositionReport`]'s shape for consistency with scenario
    /// output, though `determinate`/`minimiser_count` are not meaningful
    /// here (fixed `true`/`1`) since this is a singleton cut, not a search
    /// over minimisers.
    pub weakest_trait: Option<PositionReport>,
    pub traits: Vec<PositionReport>,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two triangles joined by one thin bridge (Theorem 3.3's witness graph,
    /// reused here): chi is the bridge weight, not any triangle edge, and no
    /// singleton trait attains it — the cheapest cut is the whole
    /// three-trait region on either side of the bridge.
    #[test]
    fn chi_can_be_a_regional_cut_not_a_singleton() {
        let mut p = PersonaBuilder::new("bridge", "witness");
        for (a, b) in [
            ("a", "b"),
            ("b", "c"),
            ("a", "c"),
            ("d", "e"),
            ("e", "f"),
            ("d", "f"),
        ] {
            p.bond(a, b, 10.0);
        }
        p.bond("c", "d", 1.0);
        let report = p.report().unwrap();

        assert_eq!(report.chi, 1.0, "the bridge is the global minimum cut");
        assert_eq!(report.floor, Some(1.0));
        // Every singleton cut is at least 20 (two 10-weight edges), so no
        // single trait's own cut equals chi: the weakest *trait* reported is
        // a much weaker signal than chi itself here, which is the point of
        // reporting both rather than only the singleton breakdown.
        let weakest = report.weakest_trait.unwrap();
        assert!(weakest.separation_cost > report.chi);
    }

    /// A star: one hub bonded to several independent traits with no bonds
    /// between the leaves. The cheapest cut is always a single leaf's own
    /// bond to the hub, so chi equals the weakest trait's singleton cut.
    #[test]
    fn chi_matches_the_weakest_trait_on_a_star() {
        let mut p = PersonaBuilder::new("star", "witness");
        p.bond("hub", "cheap", 2.0);
        p.bond("hub", "expensive", 9.0);
        p.bond("hub", "middling", 5.0);
        let report = p.report().unwrap();

        assert_eq!(report.chi, 2.0);
        assert_eq!(report.weakest_trait.unwrap().name, "cheap");
    }

    #[test]
    fn a_persona_needs_at_least_two_traits() {
        let p = PersonaBuilder::new("empty", "nothing declared");
        assert!(p.report().is_err());

        let mut one = PersonaBuilder::new("one", "a single trait");
        one.trait_("a");
        assert!(one.report().is_err());
    }
}
