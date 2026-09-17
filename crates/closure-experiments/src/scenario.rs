//! A scenario: a named finite weighted contact graph, the positions in it,
//! and the per-position separation cost against the medium.
//!
//! This is deliberately thin over `closure-kernel`. The kernel supplies the
//! graph, the medium, and the max-flow separation; a scenario is just the
//! data entry point — a list of positions and weighted contacts — plus a
//! `report()` that runs every position through `MediumGraph::separation` and
//! serialises the result.

use closure_kernel::{EdgeWeight, MediumGraph, Position};
use serde::Serialize;
use std::collections::BTreeMap;

/// One named vertex in a scenario, with the contacts it needs before it is
/// reachable at all (edges to other named vertices) and its cost of contact
/// with the medium — the general, undifferentiated background the venture is
/// otherwise separated from.
#[derive(Debug)]
pub struct ScenarioBuilder {
    pub name: String,
    pub objective: String,
    names: Vec<String>,
    edges: Vec<(String, String, EdgeWeight)>,
    medium_edges: Vec<(String, EdgeWeight)>,
    default_medium_weight: EdgeWeight,
}

impl ScenarioBuilder {
    #[must_use]
    pub fn new(name: impl Into<String>, objective: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            objective: objective.into(),
            names: Vec::new(),
            edges: Vec::new(),
            medium_edges: Vec::new(),
            default_medium_weight: 1.0,
        }
    }

    /// Default weight of the medium edge for any position not given an
    /// explicit one via [`Self::medium_edge`]. This is the cost of reaching
    /// that position "cold," with no prior contact at all.
    #[must_use]
    pub fn default_medium_weight(mut self, w: EdgeWeight) -> Self {
        self.default_medium_weight = w;
        self
    }

    /// Declare a position. Idempotent: naming the same position twice is a
    /// no-op after the first call.
    pub fn position(&mut self, name: impl Into<String>) -> &mut Self {
        let name = name.into();
        if !self.names.contains(&name) {
            self.names.push(name);
        }
        self
    }

    /// A weighted contact between two positions: the cost of the venture
    /// crossing from one to the other once both are individuated (an
    /// introduction, a shared venue, a standing relationship).
    pub fn edge(&mut self, a: impl Into<String>, b: impl Into<String>, w: EdgeWeight) -> &mut Self {
        let (a, b) = (a.into(), b.into());
        self.position(a.clone());
        self.position(b.clone());
        self.edges.push((a, b, w));
        self
    }

    /// Override the medium-edge weight for one position: how costly it is to
    /// reach that specific position with no other contact already
    /// established, if that differs from the scenario default.
    pub fn medium_edge(&mut self, name: impl Into<String>, w: EdgeWeight) -> &mut Self {
        let name = name.into();
        self.position(name.clone());
        self.medium_edges.push((name, w));
        self
    }

    /// Build the underlying `MediumGraph` and index positions by name.
    fn build(&self) -> anyhow::Result<(MediumGraph, BTreeMap<String, Position>)> {
        let index: BTreeMap<String, Position> = self
            .names
            .iter()
            .enumerate()
            .map(|(i, n)| (n.clone(), i as Position))
            .collect();

        let mut base = closure_kernel::ContactGraph::new(index.len() as u32);
        for (a, b, w) in &self.edges {
            base.add_edge(index[a], index[b], *w)?;
        }

        let mut graph = MediumGraph::new(base, self.default_medium_weight)?;
        for (name, w) in &self.medium_edges {
            graph.set_medium_edge(index[name], *w)?;
        }

        Ok((graph, index))
    }

    /// Run every position through `MediumGraph::separation` and produce the
    /// scenario report.
    pub fn report(&self) -> anyhow::Result<ScenarioReport> {
        let (graph, index) = self.build()?;

        let mut positions = Vec::with_capacity(index.len());
        for (name, pos) in &index {
            let sep = graph
                .separation(*pos)
                .expect("position came from the same index the graph was built from");
            positions.push(PositionReport {
                name: name.clone(),
                separation_cost: sep.cost(),
                determinate: sep.is_determinate(),
                minimiser_count: sep.minimisers().len(),
            });
        }
        // Report in descending order of cost: the hardest contact to reach
        // first, since that is the one that gates the objective.
        positions.sort_by(|a, b| {
            b.separation_cost
                .partial_cmp(&a.separation_cost)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        let floor = graph.floor();
        let hardest = positions.first().map(|p| p.separation_cost);
        let easiest = positions.last().map(|p| p.separation_cost);
        let total_cost: EdgeWeight = positions.iter().map(|p| p.separation_cost).sum();

        Ok(ScenarioReport {
            name: self.name.clone(),
            objective: self.objective.clone(),
            order: index.len() as u32,
            edge_count: self.edges.len(),
            floor,
            hardest_position: hardest,
            easiest_position: easiest,
            total_separation_cost: total_cost,
            mean_separation_cost: if positions.is_empty() {
                0.0
            } else {
                total_cost / positions.len() as f64
            },
            positions,
        })
    }
}

/// Separation result for a single named position.
#[derive(Debug, Clone, Serialize)]
pub struct PositionReport {
    pub name: String,
    /// σ(v): minimum-cost cut separating this position from the medium.
    pub separation_cost: EdgeWeight,
    /// Whether the graph determines a single resting cut for this position
    /// (`false` means the venture's access to this position is genuinely
    /// ambiguous — more than one minimum-cost boundary exists).
    pub determinate: bool,
    pub minimiser_count: usize,
}

/// Full report for one scenario.
#[derive(Debug, Clone, Serialize)]
pub struct ScenarioReport {
    pub name: String,
    pub objective: String,
    pub order: u32,
    pub edge_count: usize,
    /// β: least edge weight anywhere in the graph, including medium edges.
    pub floor: Option<EdgeWeight>,
    pub hardest_position: Option<EdgeWeight>,
    pub easiest_position: Option<EdgeWeight>,
    pub total_separation_cost: EdgeWeight,
    pub mean_separation_cost: EdgeWeight,
    pub positions: Vec<PositionReport>,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two positions, a cheap edge between them, and an expensive medium: the
    /// cheapest way to separate either one from the medium is to cut its own
    /// medium edge, not the edge between them.
    #[test]
    fn cheapest_medium_edge_gates_separation_cost() {
        let mut b = ScenarioBuilder::new("smoke", "sanity check").default_medium_weight(10.0);
        b.edge("a", "b", 1.0);
        let report = b.report().unwrap();

        assert_eq!(report.order, 2);
        assert_eq!(report.edge_count, 1);
        assert_eq!(report.floor, Some(1.0), "the a-b edge is the cheapest");
        let a = report.positions.iter().find(|p| p.name == "a").unwrap();
        // sigma(a) = min(cut{a} = w(ab) + w(a-medium), cut{a,b} = 2 * w(b-medium))
        //          = min(1 + 10, 20) = 11
        assert!((a.separation_cost - 11.0).abs() < 1e-9);
        assert!(a.determinate);
    }

    /// An explicit `medium_edge` override changes the cheapest cut, but the
    /// cost is still the *global* minimum over every feasible cut, not just
    /// the position's own medium edge in isolation. With only two positions,
    /// the two feasible cuts for either one are `{a}`/`{b}` (crossing the
    /// expensive a-b edge) and `{a,b}` (crossing neither medium-external
    /// edge, only both medium edges) — so both positions share the same
    /// cheapest cut and therefore the same separation cost.
    #[test]
    fn medium_edge_override_changes_the_global_minimum_cut() {
        let mut b = ScenarioBuilder::new("smoke", "sanity check").default_medium_weight(5.0);
        b.edge("a", "b", 100.0);
        b.medium_edge("a", 1.0);
        let report = b.report().unwrap();

        let a = report.positions.iter().find(|p| p.name == "a").unwrap();
        let b_pos = report.positions.iter().find(|p| p.name == "b").unwrap();
        // cut{a} = w(ab) + w(a-medium) = 100 + 1 = 101
        // cut{a,b} = w(a-medium) + w(b-medium) = 1 + 5 = 6 (ab is internal)
        // sigma(a) = min(101, 6) = 6, and by the same cut, sigma(b) = 6.
        assert!((a.separation_cost - 6.0).abs() < 1e-9);
        assert!((b_pos.separation_cost - 6.0).abs() < 1e-9);
    }

    /// `MediumGraph` requires at least two positions (Definition 2.1); an
    /// empty or single-position scenario is a builder error, not a
    /// zero-valued report.
    #[test]
    fn a_scenario_needs_at_least_two_positions() {
        let b = ScenarioBuilder::new("empty", "nothing declared");
        assert!(b.report().is_err());

        let mut one = ScenarioBuilder::new("one", "a single position");
        one.position("a");
        assert!(one.report().is_err());
    }
}
