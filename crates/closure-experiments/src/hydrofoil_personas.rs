//! The cost of *being* the person who can occupy each hardest position from
//! [`crate::hydrofoil`] — not the cost of reaching them, but the cost of
//! individuating as a qualifying agent at all.
//!
//! Four personas, one per scenario in [`crate::hydrofoil`], each a standing
//! [`PersonaBuilder`](crate::persona::PersonaBuilder) graph of the traits
//! that jointly make someone credible in that role. The traits and bond
//! weights are estimates for the purpose of exercising the module — see the
//! module-level note in [`crate::hydrofoil`] for the same caveat, which
//! applies here in full: revise these as real information replaces the
//! placeholders.

use crate::persona::{PersonaBuilder, PersonaReport};

/// The person who can get an audience with the Zürich Stadtrat for a private
/// waterway-transport venture. Council time is not granted to a cold pitch;
/// in practice it goes to someone with standing sponsorship (a sitting
/// Gemeinderat member willing to put the item on an agenda), a track record
/// the departments already trust (prior successful dealings with Tiefbauamt
/// or a comparable regulator), and public legitimacy (press or public
/// profile that makes ignoring the pitch politically costier than hearing
/// it). No single trait suffices; the bundle is what is expensive.
#[must_use]
pub fn stadtrat_worthy() -> PersonaReport {
    let mut p = PersonaBuilder::new(
        "stadtrat_worthy",
        "The person who can get a hearing in front of the Zürich Stadtrat \
         or equivalent for this venture",
    );

    // Sponsorship: a sitting council or parliament member willing to
    // advocate the item onto an agenda. This is the single most load-bearing
    // trait — without it, the other traits have nowhere to be presented.
    p.bond("gemeinderat_sponsor", "agenda_placement", 3.0);

    // Institutional trust: a track record of prior lawful, uneventful
    // dealings with the regulators who gate the hearing (Tiefbauamt,
    // Seepolizei) — built over the venture's operating history, not
    // acquired instantly.
    p.bond("regulator_track_record", "agenda_placement", 4.0);
    p.bond("regulator_track_record", "gemeinderat_sponsor", 3.5);

    // Public legitimacy: enough press or public profile that declining the
    // pitch has a visible cost to the council. Cheap to acquire once
    // sponsorship exists (a sponsor's office issues statements), expensive
    // to acquire alone.
    p.bond("public_legitimacy", "gemeinderat_sponsor", 2.0);
    p.bond("public_legitimacy", "agenda_placement", 4.5);

    // A credible written proposal (engineering, safety, financing) is
    // necessary but, alone, cheap and commonly available — it is not what
    // gates the hearing, only what makes the hearing worth granting once
    // granted. Bonded weakly to the rest.
    p.bond("credible_written_proposal", "agenda_placement", 1.5);
    p.bond("credible_written_proposal", "regulator_track_record", 1.0);

    p.report()
        .expect("hydrofoil_personas::stadtrat_worthy is a valid graph")
}

/// The person who can secure production capacity at a carbon-composite
/// mould/layup workshop for a bespoke hydrofoil wing and mast run. Shop
/// capacity in the Swiss composite-sporting-goods sector is allocated to
/// buyers who can demonstrate a validated engineering design (so the shop is
/// not liable for a bad layup schedule), a purchase order of a size that is
/// worth tooling up for, and either an existing relationship or a referral
/// from someone the shop already trusts — cold outreach with none of these
/// is routinely declined regardless of how the email is worded.
#[must_use]
pub fn manufacturing_worthy() -> PersonaReport {
    let mut p = PersonaBuilder::new(
        "manufacturing_worthy",
        "The person who can secure carbon-fibre wing/mast production \
         capacity at a specialist composite workshop",
    );

    // A validated engineering design (load cases, ply schedule) signed off
    // by a structural engineer is the precondition a shop needs before it
    // will even quote — without it, capacity is not offered at any price.
    p.bond("validated_design", "capacity_offer", 4.0);

    // Order size sufficient to justify tooling: a one-off prototype is
    // costed very differently from a batch, and small orders are routinely
    // declined by shops with fuller books.
    p.bond("viable_order_size", "capacity_offer", 4.5);
    p.bond("viable_order_size", "validated_design", 1.5);

    // A warm referral (from an existing customer, a materials supplier, or
    // an engineer the shop already works with) is what converts a cold
    // inquiry into a quote in practice; without it the first two traits
    // alone are still often not enough to get a response.
    p.bond("warm_referral", "capacity_offer", 3.5);
    p.bond("warm_referral", "validated_design", 1.0);

    // Payment/financing credibility: proof of funds or a deposit, cheap to
    // demonstrate once the order is real, but a hard gate for an unfunded
    // inquiry.
    p.bond("financing_credibility", "capacity_offer", 3.0);
    p.bond("financing_credibility", "viable_order_size", 1.0);

    p.report()
        .expect("hydrofoil_personas::manufacturing_worthy is a valid graph")
}

/// The person a university researcher actually responds to and meets with.
/// Professors do not attend every meeting they are invited to by email —
/// response is gated by relevance-legible framing (the request reads as
/// answerable inside the researcher's own current work, not a generic ask),
/// a route that bypasses the cold inbox (an industry-liaison office, a
/// mutual colleague, or a student/postdoc contact), and something offered in
/// return that the lab actually wants (data, a case study, a possible
/// funded collaboration) rather than only a request for the researcher's
/// time.
#[must_use]
pub fn researcher_worthy() -> PersonaReport {
    let mut p = PersonaBuilder::new(
        "researcher_worthy",
        "The person a university researcher will actually respond to and \
         meet with, not merely receive an email from",
    );

    // Relevance-legible framing: the request has to read, in the first two
    // sentences, as inside the lab's own current research questions — a
    // generic pitch is filtered before it is read closely.
    p.bond("relevance_legible_framing", "researcher_responds", 4.0);

    // A warm route around the cold inbox: liaison office, mutual colleague,
    // or an existing student/postdoc contact. This is the single most
    // load-bearing trait for academic response rates specifically, because
    // cold academic email has a very low baseline response rate regardless
    // of content quality.
    p.bond("warm_academic_route", "researcher_responds", 4.5);
    p.bond("warm_academic_route", "relevance_legible_framing", 1.5);

    // Reciprocal value: something the lab plausibly wants back — real
    // operating data, a case study, or a funded-collaboration prospect —
    // as opposed to a one-sided request for the researcher's time.
    p.bond("reciprocal_value_offered", "researcher_responds", 3.5);
    p.bond("reciprocal_value_offered", "relevance_legible_framing", 1.0);

    // Domain fluency: being able to hold a technical conversation once a
    // meeting happens, so the meeting is not wasted and a second one is
    // possible. Necessary for a durable relationship, but does not by
    // itself gate the *first* response, hence weaker bonds into the
    // response node and a stronger one into follow-up viability.
    p.bond("domain_fluency", "researcher_responds", 1.5);
    p.bond("domain_fluency", "reciprocal_value_offered", 2.0);

    p.report()
        .expect("hydrofoil_personas::researcher_worthy is a valid graph")
}

/// The person accepted as a peer within the Zürichsee freshwater
/// board-sports scene, as opposed to an outsider running a survey. Acceptance
/// in a small on-water community is gated by actually being seen on the
/// water regularly (not a one-off appearance), holding or borrowing
/// equipment competently (incompetence at the sport itself is disqualifying
/// in a scene organised around skill), and being vouched for by at least one
/// existing member rather than arriving cold to a club or launch site.
#[must_use]
pub fn citizen_worthy() -> PersonaReport {
    let mut p = PersonaBuilder::new(
        "citizen_worthy",
        "The person accepted as a peer, not an outsider, within the \
         Zürichsee freshwater board-sports scene",
    );

    // Repeated on-water presence at the same launch sites: a one-off
    // appearance reads as a tourist or a researcher, not a member of the
    // scene; acceptance requires being a recognisable regular.
    p.bond("repeated_onwater_presence", "scene_acceptance", 3.0);

    // Demonstrated competence at the sport itself: a scene organised around
    // skill does not extend peer status to someone who cannot ride.
    p.bond("demonstrated_competence", "scene_acceptance", 3.5);
    p.bond("demonstrated_competence", "repeated_onwater_presence", 1.0);

    // A vouching member: someone already in the scene who introduces the
    // person as one of their own, which is the actual mechanism by which
    // outsiders become insiders in small sport communities.
    p.bond("vouching_member", "scene_acceptance", 3.0);
    p.bond("vouching_member", "repeated_onwater_presence", 1.5);

    // Owning or reliably borrowing appropriate equipment: necessary just to
    // be on the water at all, cheap once the other traits exist (gear gets
    // lent within an accepting scene) but a real gate for a total newcomer.
    p.bond("equipment_access", "repeated_onwater_presence", 1.5);
    p.bond("equipment_access", "demonstrated_competence", 1.0);

    p.report()
        .expect("hydrofoil_personas::citizen_worthy is a valid graph")
}

/// All four personas, in the same order as [`crate::hydrofoil::all`].
#[must_use]
pub fn all() -> Vec<PersonaReport> {
    vec![
        stadtrat_worthy(),
        manufacturing_worthy(),
        researcher_worthy(),
        citizen_worthy(),
    ]
}
