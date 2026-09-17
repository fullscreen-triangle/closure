//! Four separate contact-graph scenarios for a personal hydrofoil
//! transportation service pitched in Zürich.
//!
//! Each scenario is its own graph — the task specifies these as separate,
//! not as regions of one larger graph — and each quantifies the cost of the
//! venture individuating itself against a different medium:
//!
//! 1. [`stadtrat`] — speaking in front of the Zürich Stadtrat or equivalent.
//! 2. [`manufacturing`] — the carbon-fibre supply chain for wings and masts.
//! 3. [`researchers`] — university researchers whose work bears on the hull,
//!    foil, or waterway-safety questions the venture will be asked about.
//! 4. [`citizens`] — a sufficient number of citizens specifically active in
//!    freshwater board sports on the Zürichsee/Limmat.
//!
//! Edge weights are a cost scale, not a currency: `1.0` is a cold, unaided
//! approach (find a public contact address and ask); larger numbers are
//! costlier (an unlisted gatekeeper, a competitive process, a credential
//! requirement); smaller fractional weights are a contact that is nearly
//! free once a specific other position is already reached (a colleague
//! introduction, a shared venue). These are estimates for the purpose of
//! exercising the module, not verified quotations, and the comment beside
//! each `medium_edge`/`edge` call records the reasoning behind that number
//! so it can be revised as real information replaces the placeholders.

use crate::scenario::{ScenarioBuilder, ScenarioReport};

/// Speaking in front of the Zürich Stadtrat (city executive council) or
/// the equivalent body for a matter of this kind — a new transport service
/// on public waterways almost certainly first needs Tiefbauamt (civil
/// engineering / waterways) and Stadtpolizei (water police) sign-off before
/// a Stadtrat hearing is even the right venue, so those gating offices are
/// modelled as positions the direct route to Stadtrat runs through.
#[must_use]
pub fn stadtrat() -> ScenarioReport {
    let mut b = ScenarioBuilder::new(
        "stadtrat",
        "Be able to speak in front of the Zürich Stadtrat or equivalent \
         about operating a personal hydrofoil transport service on \
         Zürich's waterways",
    )
    .default_medium_weight(6.0);

    // Cold contact with the Stadtrat directly is the hardest position:
    // council time is scarce, agenda-gated, and not granted to an unheard-of
    // private venture without institutional sponsorship.
    b.medium_edge("stadtrat_plenum", 12.0);

    // The departments whose sign-off is a practical precondition for a
    // waterway transport pitch. These are individually reachable by a member
    // of the public (public info desks, published contact forms) at a much
    // lower cold-contact cost than the plenum itself.
    b.medium_edge("tiefbauamt_wasserbau", 4.0); // civil engineering / waterways
    b.medium_edge("stadtpolizei_seepolizei", 4.0); // water police, navigation safety
    b.medium_edge("amt_fuer_umweltschutz", 5.0); // environmental protection (noise, wake, wildlife)
    b.medium_edge("standeskanzlei_ratsschreiber", 5.0); // city chancellery / council clerk, agenda gatekeeper
    b.medium_edge("gemeinderat_verkehrskommission", 6.0); // city parliament's transport committee

    // Once a department is reached, its own referral into the plenum is far
    // cheaper than a cold approach: this is the substance of "gating" — the
    // Stadtrat is reachable, but by a specific narrow route.
    b.edge("tiefbauamt_wasserbau", "stadtrat_plenum", 2.0);
    b.edge("stadtpolizei_seepolizei", "stadtrat_plenum", 2.0);
    b.edge("amt_fuer_umweltschutz", "stadtrat_plenum", 2.5);
    b.edge("standeskanzlei_ratsschreiber", "stadtrat_plenum", 1.5);
    b.edge("gemeinderat_verkehrskommission", "stadtrat_plenum", 1.0);

    // The departments are themselves interconnected: a waterways sign-off
    // question routinely touches both civil engineering and water police,
    // and environmental review sits between them.
    b.edge("tiefbauamt_wasserbau", "stadtpolizei_seepolizei", 1.5);
    b.edge("tiefbauamt_wasserbau", "amt_fuer_umweltschutz", 1.5);
    b.edge("stadtpolizei_seepolizei", "amt_fuer_umweltschutz", 2.0);
    b.edge(
        "gemeinderat_verkehrskommission",
        "standeskanzlei_ratsschreiber",
        1.0,
    );

    b.report().expect("hydrofoil::stadtrat is a valid graph")
}

/// The manufacturing contacts needed for carbon-fibre wings and masts for
/// the board: the material and layup supply chain, plus the CNC/mould shops
/// that turn a design into hardware. Switzerland has a dense composite/carbon
/// sporting-goods manufacturing base concentrated around the "Swiss Composite
/// Valley" (Fribourg/Vaud/Valais) and specialist foil/mast shops serving the
/// windsurf/kite/wing-foil market; a Zürich-based venture reaches these as
/// out-of-canton contacts, which is reflected in a higher medium weight than
/// the in-canton scenarios.
#[must_use]
pub fn manufacturing() -> ScenarioReport {
    let mut b = ScenarioBuilder::new(
        "manufacturing",
        "Be able to talk to all the necessary contacts for manufacturing \
         carbon-fibre wings and masts for the hydrofoil board",
    )
    .default_medium_weight(7.0);

    // Raw material and prepreg suppliers: the actual carbon-fibre cloth and
    // resin system. These are B2B industrial contacts, not consumer-facing,
    // hence a high cold-contact cost.
    b.medium_edge("carbon_prepreg_supplier", 8.0);
    b.medium_edge("resin_system_supplier", 7.0);

    // Design and structural engineering: the foil/mast shape has to be
    // engineered before it can be laid up, so a composite structural
    // engineer or naval-architecture consultancy is a near-prerequisite.
    b.medium_edge("composite_structural_engineer", 6.0);

    // Mould-making and layup/autoclave manufacturing: specialist shops that
    // actually produce a wing or mast from a design and material. This is
    // the hardest position in the graph — capacity at a shop with hydrofoil
    // or windsurf-mast experience is the real bottleneck.
    b.medium_edge("mould_and_layup_workshop", 9.0);
    b.medium_edge("cnc_mould_machining", 7.0);

    // Finishing, QA and certification: post-cure trimming, non-destructive
    // testing, and the load-testing needed before anything is put under a
    // rider.
    b.medium_edge("finishing_and_qa", 5.0);
    b.medium_edge("load_testing_lab", 6.0);

    // Existing foil-sport component brands are a shortcut: an established
    // wing/kite-foil manufacturer with adjacent capacity is easier to reach
    // cold than a bespoke workshop, because they have public sales channels.
    b.medium_edge("established_foil_component_brand", 4.0);

    // The chain from material to finished part.
    b.edge("carbon_prepreg_supplier", "mould_and_layup_workshop", 2.0);
    b.edge("resin_system_supplier", "mould_and_layup_workshop", 1.5);
    b.edge(
        "composite_structural_engineer",
        "mould_and_layup_workshop",
        1.5,
    );
    b.edge("composite_structural_engineer", "cnc_mould_machining", 2.0);
    b.edge("cnc_mould_machining", "mould_and_layup_workshop", 1.0);
    b.edge("mould_and_layup_workshop", "finishing_and_qa", 1.0);
    b.edge("finishing_and_qa", "load_testing_lab", 1.5);

    // An established brand shortcuts directly to layup capacity and QA
    // practice, which is the point of approaching one.
    b.edge(
        "established_foil_component_brand",
        "mould_and_layup_workshop",
        2.5,
    );
    b.edge("established_foil_component_brand", "finishing_and_qa", 2.0);

    b.report()
        .expect("hydrofoil::manufacturing is a valid graph")
}

/// University researchers whose work is directly relevant: hydrofoil and
/// planing-hull hydrodynamics, lightweight composite structures, and
/// battery/e-drive systems if the service is electric — concentrated at ETH
/// Zürich and, for composites specifically, Empa. UZH is included for
/// environmental-limnology contacts, since a waterway service invites
/// questions about the Zürichsee/Limmat ecosystem.
#[must_use]
pub fn researchers() -> ScenarioReport {
    let mut b = ScenarioBuilder::new(
        "researchers",
        "Be able to contact university researchers relevant to a personal \
         hydrofoil transport service (hydrodynamics, composite structures, \
         e-drive systems, freshwater ecology)",
    )
    .default_medium_weight(5.0);

    // ETH Zürich is the dominant node: multiple institutes with direct
    // relevance, and a public faculty directory makes cold contact cheaper
    // than an industrial supplier, but still requires finding the right lab.
    b.medium_edge("eth_hydrodynamics_lab", 5.0); // e.g. Institute of Fluid Dynamics
    b.medium_edge("eth_composite_structures_lab", 5.0); // lightweight/composite structures
    b.medium_edge("eth_electric_drives_lab", 5.0); // power electronics / e-drives, if electric
    b.medium_edge("eth_autonomous_systems_lab", 6.0); // relevant if any autonomy/assist features

    // Empa (materials science and technology) is the applied-materials
    // counterpart to ETH's composite-structures theory, and typically works
    // closely with industry, so it is a slightly easier practical contact
    // for a manufacturing-facing question.
    b.medium_edge("empa_carbon_composites_group", 4.5);

    // UZH's limnology/aquatic-ecosystems group is the natural contact for
    // wake, noise, and wildlife-impact questions on the Zürichsee/Limmat —
    // exactly what the Amt für Umweltschutz in the stadtrat scenario will
    // ask about, which is why this position connects cheaply to it.
    b.medium_edge("uzh_limnology_group", 5.0);

    // Technical liaison offices at both universities are the actual route
    // into a lab for an outside venture without an existing academic
    // relationship; going through them is cheaper than a cold approach to a
    // specific professor.
    b.medium_edge("eth_industry_liaison", 3.5);
    b.medium_edge("uzh_industry_liaison", 4.0);

    b.edge("eth_industry_liaison", "eth_hydrodynamics_lab", 1.0);
    b.edge("eth_industry_liaison", "eth_composite_structures_lab", 1.0);
    b.edge("eth_industry_liaison", "eth_electric_drives_lab", 1.0);
    b.edge("eth_industry_liaison", "eth_autonomous_systems_lab", 1.5);
    b.edge("uzh_industry_liaison", "uzh_limnology_group", 1.0);

    // Cross-institute contacts that already exist in practice: composite
    // structures work is shared between ETH and Empa, and hydrodynamics
    // researchers are the natural people to ask about wake/limnology
    // interactions.
    b.edge(
        "eth_composite_structures_lab",
        "empa_carbon_composites_group",
        1.5,
    );
    b.edge("eth_hydrodynamics_lab", "uzh_limnology_group", 2.0);

    b.report().expect("hydrofoil::researchers is a valid graph")
}

/// A sufficient number of citizens specifically into freshwater board
/// sports — the people the venture actually needs to reach on the water
/// itself, and the population it draws early adopters, critics, and safety
/// feedback from. Modelled by discipline (wing foiling, kite foiling, SUP
/// foiling, wakesurfing/wakefoiling) and by access route (club membership,
/// rental/school customer, open-water informal scene), since those are
/// structurally different contact costs even though all are private
/// individuals.
#[must_use]
pub fn citizens() -> ScenarioReport {
    let mut b = ScenarioBuilder::new(
        "citizens",
        "Be able to contact a sufficient number of citizens specifically \
         into freshwater board sports on the Zürichsee and Limmat",
    )
    .default_medium_weight(3.0);

    // Club-affiliated riders are the cheapest citizen population to reach:
    // Swiss watersport clubs on the Zürichsee (windsurf/kite/wing clubs)
    // have public membership contact points and regular meetups.
    b.medium_edge("wingfoil_club_members", 2.0);
    b.medium_edge("kitefoil_club_members", 2.0);

    // Foil-school and rental-shop customers are reachable through the
    // business, not directly — a slightly higher cost than club members, who
    // are self-organised and publicly findable.
    b.medium_edge("foil_school_customers", 3.0);
    b.medium_edge("sup_foil_rental_customers", 3.0);

    // Wakesurf/wakefoil riders on the Zürichsee tend to be boat-owner
    // adjacent and less centrally organised than the wind/kite scene, so
    // cold contact is costlier.
    b.medium_edge("wakefoil_boat_owners", 4.0);

    // The informal open-water scene — riders known by sight at the same
    // launch spots but not affiliated with any club or shop — is the
    // hardest population to reach systematically, since there is no
    // directory at all.
    b.medium_edge("unaffiliated_open_water_riders", 5.0);

    // Regional watersport association is a hub: most club members are
    // reachable through it, and it is the natural single contact point for
    // "how many people are actually into this."
    b.medium_edge("zurichsee_watersport_association", 2.5);

    b.edge(
        "zurichsee_watersport_association",
        "wingfoil_club_members",
        1.0,
    );
    b.edge(
        "zurichsee_watersport_association",
        "kitefoil_club_members",
        1.0,
    );
    b.edge(
        "zurichsee_watersport_association",
        "wakefoil_boat_owners",
        1.5,
    );

    // Shops/schools sit between the association and its rental customers.
    b.edge(
        "foil_school_customers",
        "zurichsee_watersport_association",
        1.5,
    );
    b.edge("sup_foil_rental_customers", "foil_school_customers", 1.0);

    // The open-water scene overlaps most with club members who also ride
    // informally, and with kitefoilers who share launch sites.
    b.edge(
        "unaffiliated_open_water_riders",
        "wingfoil_club_members",
        2.0,
    );
    b.edge(
        "unaffiliated_open_water_riders",
        "kitefoil_club_members",
        2.0,
    );

    b.report().expect("hydrofoil::citizens is a valid graph")
}

/// All four scenarios, in task order.
#[must_use]
pub fn all() -> Vec<ScenarioReport> {
    vec![stadtrat(), manufacturing(), researchers(), citizens()]
}
