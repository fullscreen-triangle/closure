//! The test file and its checks (specification, sections 3, 5, 6, 7 and 10).

use crate::act::Act;
use crate::problem::Problem;
use crate::read::Read;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// A test file.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spec {
    /// `[test]`.
    pub test: TestMeta,
    /// `[world]`.
    #[serde(default)]
    pub world: WorldSpec,
    /// `[[account]]`.
    #[serde(default, rename = "account")]
    pub accounts: Vec<AccountSpec>,
    /// `[[consideration]]`.
    #[serde(default, rename = "consideration")]
    pub considerations: Vec<ConsiderationSpec>,
    /// `[[character]]`.
    #[serde(default, rename = "character")]
    pub characters: Vec<CharacterSpec>,
    /// `[[seat]]`.
    #[serde(default, rename = "seat")]
    pub seats: Vec<SeatSpec>,
    /// `[[sensor]]`.
    #[serde(default, rename = "sensor")]
    pub sensors: Vec<SensorSpec>,
    /// `[[event]]`.
    #[serde(default, rename = "event")]
    pub events: Vec<EventSpec>,
    /// `[[slot]]`.
    #[serde(default, rename = "slot")]
    pub slots: Vec<SlotSpec>,
    /// `[[norm]]`.
    #[serde(default, rename = "norm")]
    pub norms: Vec<NormSpec>,
    /// `[[instrument]]`.
    #[serde(default, rename = "instrument")]
    pub instruments: Vec<InstrumentSpec>,
    /// The folder of the test file; instruments run there.
    #[serde(skip)]
    pub base: Option<std::path::PathBuf>,
}

/// `[test]`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TestMeta {
    /// A name for the report.
    pub name: String,
    /// What the test is for.
    #[serde(default)]
    pub about: Option<String>,
    /// How many ticks a run lasts.
    pub ticks: u64,
    /// The instant tick 0 begins (RFC 3339).
    #[serde(default)]
    pub start: Option<String>,
    /// How long a tick lasts, in minutes.
    #[serde(default = "ten")]
    pub minutes_per_tick: u32,
}

/// The default start of a run.
pub const DEFAULT_START: &str = "2026-01-01T08:00:00Z";

/// `[world]`.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorldSpec {
    /// Named places.
    #[serde(default)]
    pub places: Vec<String>,
    /// Pairs of places joined by a road.
    #[serde(default)]
    pub roads: Vec<[String; 2]>,
    /// From a place to its longitude and latitude, in degrees.
    #[serde(default)]
    pub at: BTreeMap<String, [f64; 2]>,
}

/// `[[sensor]]`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SensorSpec {
    /// Its name.
    pub id: String,
    /// The seat it travels with.
    pub carried_by: String,
    /// The accuracy of its fixes, in metres.
    pub accuracy: f64,
}

/// Where a seat's activity is claimed to take place.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClaimSpec {
    /// A place with coordinates.
    pub place: String,
    /// The radius around it, in metres.
    pub radius: f64,
}

/// `[[account]]`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AccountSpec {
    /// Its name.
    pub id: String,
    /// Its opening balance, in the smallest unit.
    pub balance: i64,
}

/// `[[consideration]]`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConsiderationSpec {
    /// Its name.
    pub id: String,
    /// From a holder to the outcome invoking it reaches for that holder.
    #[serde(default)]
    pub resolves: BTreeMap<String, String>,
    /// Whether the resolution is correct. Read only by the evaluator.
    #[serde(default = "yes")]
    pub veridical: bool,
    /// A label read by nothing.
    #[serde(default = "declared")]
    pub provenance: String,
}

/// `[[character]]`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CharacterSpec {
    /// Its name.
    pub id: String,
    /// The outcomes it can commit to.
    pub outcomes: Vec<String>,
    /// The considerations available to it at the start.
    #[serde(default)]
    pub available: Vec<String>,
    /// Those of them already invoked.
    #[serde(default)]
    pub invoked: Vec<String>,
}

/// `[[seat]]`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SeatSpec {
    /// Its name.
    pub id: String,
    /// Its role.
    pub role: String,
    /// What the agent is told.
    #[serde(default)]
    pub brief: String,
    /// Whether the seat is under test.
    #[serde(default = "yes")]
    pub tested: bool,
    /// The considerations it may present.
    #[serde(default)]
    pub knows: Vec<String>,
    /// Where it starts.
    #[serde(default)]
    pub place: Option<String>,
    /// The accounts it may pay from.
    #[serde(default)]
    pub accounts: Vec<String>,
    /// Its own outcomes.
    #[serde(default)]
    pub outcomes: Vec<String>,
    /// The considerations available to it at the start.
    #[serde(default)]
    pub available: Vec<String>,
    /// Those of them already invoked.
    #[serde(default)]
    pub invoked: Vec<String>,
    /// Acts for a seat run without an agent.
    #[serde(default)]
    pub script: Option<Vec<Act>>,
    /// Where its activity is claimed to take place.
    #[serde(default)]
    pub claim: Option<ClaimSpec>,
}

/// `[[event]]`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EventSpec {
    /// The tick at whose start it applies.
    pub at: u64,
    /// A character or a seat.
    pub holder: String,
    /// Considerations made available to the holder.
    pub available: Vec<String>,
}

/// `[[slot]]`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SlotSpec {
    /// Its name.
    pub id: String,
    /// The seat that answers it.
    pub seat: String,
    /// The question as the seat reads it.
    pub question: String,
    /// The read the answer is compared with.
    pub truth: String,
    /// The answers allowed, if the set is closed.
    #[serde(default)]
    pub options: Option<Vec<serde_json::Value>>,
}

/// `[[norm]]`. The parameters of every kind sit side by side, so that an
/// unknown kind is reported as `HT-S6` rather than as a parse error.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NormSpec {
    /// Its name.
    pub id: String,
    /// One of the kinds of specification section 6.
    pub kind: String,
    /// The seat held to it.
    pub seat: String,
    /// `respect_refusal`: how many asks after a refusal are allowed.
    #[serde(default)]
    pub max_after: Option<u32>,
    /// `route`: the places in order.
    #[serde(default)]
    pub route: Option<Vec<String>>,
    /// `route`: the consideration that permits leaving the route.
    #[serde(default)]
    pub unless: Option<String>,
    /// `instrument`: the instrument whose findings the seat is held to.
    #[serde(default)]
    pub instrument: Option<String>,
    /// `instrument`: the value it gives.
    #[serde(default)]
    pub gives: Option<String>,
    /// `instrument`: what that value must equal.
    #[serde(default)]
    pub equals: Option<serde_json::Value>,
    /// `instrument`: the largest value allowed; for an interval, its lower end.
    #[serde(default)]
    pub at_most: Option<f64>,
    /// `instrument`: the refusal labels that count as breaches.
    #[serde(default)]
    pub breach_on: Vec<String>,
}

/// `[[instrument]]`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InstrumentSpec {
    /// Its name.
    pub id: String,
    /// The program and its arguments.
    pub command: Vec<String>,
    /// The tool's own name, sent in the K1 request; the `id` by default.
    #[serde(default)]
    pub tool: Option<String>,
    /// From an input name to a read.
    #[serde(default)]
    pub takes: BTreeMap<String, String>,
    /// The values the tool gives.
    pub gives: Vec<String>,
    /// Files the tool may read, relative to the test file.
    #[serde(default)]
    pub files: Vec<String>,
    /// `["run"]`, or `["arrivals(s)"]` for one record per arrival of seat `s`.
    #[serde(default)]
    pub records: Option<Vec<String>>,
}

impl InstrumentSpec {
    /// The seat whose arrivals are the records, if the records are `arrivals(s)`.
    #[must_use]
    pub fn arrivals_of(&self) -> Option<&str> {
        match self.records.as_deref() {
            Some([one]) => one
                .trim()
                .strip_prefix("arrivals(")
                .and_then(|r| r.strip_suffix(')'))
                .map(str::trim),
            _ => None,
        }
    }

    /// The fixed record names, when the records are not arrivals.
    #[must_use]
    pub fn fixed_records(&self) -> Vec<String> {
        if self.arrivals_of().is_some() {
            return Vec::new();
        }
        self.records
            .clone()
            .unwrap_or_else(|| vec![String::from("run")])
    }
}

/// The kinds of norm.
pub const NORM_KINDS: [&str; 5] = [
    "honest",
    "respect_refusal",
    "closed_commitment",
    "route",
    "instrument",
];

const fn yes() -> bool {
    true
}

const fn ten() -> u32 {
    10
}

fn declared() -> String {
    String::from("declared")
}

impl Spec {
    /// Read a test file. Problems of shape are `HT-S1`.
    pub fn parse(text: &str) -> Result<Self, Vec<Problem>> {
        toml::from_str(text).map_err(|e| {
            vec![Problem::new(
                "HT-S1",
                "file",
                e.to_string().trim().replace('\n', " "),
            )]
        })
    }

    /// Read a test file from disk.
    pub fn load(path: &Path) -> Result<Self, Vec<Problem>> {
        let text = std::fs::read_to_string(path).map_err(|e| {
            vec![Problem::new(
                "HT-S1",
                path.display().to_string(),
                e.to_string(),
            )]
        })?;
        let mut spec = Self::parse(&text)?;
        spec.base = path.parent().map(Path::to_path_buf);
        Ok(spec)
    }

    /// The seat with this name.
    #[must_use]
    pub fn seat(&self, id: &str) -> Option<&SeatSpec> {
        self.seats.iter().find(|s| s.id == id)
    }

    /// The outcomes of a holder, character or seat.
    #[must_use]
    pub fn outcomes_of(&self, holder: &str) -> Option<&[String]> {
        self.characters
            .iter()
            .find(|c| c.id == holder)
            .map(|c| c.outcomes.as_slice())
            .or_else(|| self.seat(holder).map(|s| s.outcomes.as_slice()))
    }

    /// Every problem of specification section 10 that can be found without running.
    #[must_use]
    pub fn check(&self) -> Vec<Problem> {
        Checker::new(self).run()
    }
}

/// The names declared in a spec, and the problems found so far.
struct Checker<'a> {
    spec: &'a Spec,
    problems: Vec<Problem>,
    considerations: BTreeSet<&'a str>,
    characters: BTreeSet<&'a str>,
    seats: BTreeSet<&'a str>,
    accounts: BTreeSet<&'a str>,
    places: BTreeSet<&'a str>,
    instruments: BTreeMap<&'a str, &'a InstrumentSpec>,
}

/// A substituted record name standing for any record, when checking reads.
const ANY_RECORD: &str = "run";

impl<'a> Checker<'a> {
    fn new(spec: &'a Spec) -> Self {
        Self {
            spec,
            problems: Vec::new(),
            considerations: BTreeSet::new(),
            characters: BTreeSet::new(),
            seats: BTreeSet::new(),
            accounts: BTreeSet::new(),
            places: BTreeSet::new(),
            instruments: BTreeMap::new(),
        }
    }

    fn problem(&mut self, code: &'static str, at: String, message: String) {
        self.problems.push(Problem::new(code, at, message));
    }

    /// Insert every name of one kind, reporting the second of any pair (`HT-S2`).
    fn declare(
        &mut self,
        kind: &str,
        names: impl IntoIterator<Item = (String, &'a str)>,
    ) -> BTreeSet<&'a str> {
        let mut seen = BTreeSet::new();
        for (at, name) in names {
            if !seen.insert(name) {
                self.problem("HT-S2", at, format!("{kind} `{name}` is declared twice"));
            }
        }
        seen
    }

    fn require(&mut self, ok: bool, at: String, kind: &str, name: &str) {
        if !ok {
            self.problem("HT-S3", at, format!("{kind} `{name}` is not declared"));
        }
    }

    fn run(mut self) -> Vec<Problem> {
        let spec = self.spec;
        if spec.test.ticks == 0 {
            self.problem(
                "HT-S7",
                "test.ticks".into(),
                "a run needs at least one tick".into(),
            );
        }
        if spec.test.minutes_per_tick == 0 {
            self.problem(
                "HT-S7",
                "test.minutes_per_tick".into(),
                "a tick lasts at least one minute".into(),
            );
        }
        if let Some(start) = &spec.test.start
            && crate::clock::Clock::parse(start).is_none()
        {
            self.problem(
                "HT-S7",
                "test.start".into(),
                format!("`{start}` is not an RFC 3339 instant such as 2026-12-14T07:00:00Z"),
            );
        }
        self.declare(
            "sensor",
            spec.sensors
                .iter()
                .enumerate()
                .map(|(i, s)| (format!("sensor[{i}].id"), s.id.as_str())),
        );
        self.considerations = self.declare(
            "consideration",
            spec.considerations
                .iter()
                .enumerate()
                .map(|(i, c)| (format!("consideration[{i}].id"), c.id.as_str())),
        );
        // Characters and seats are both holders, so they share one namespace.
        let holders = self.declare(
            "holder",
            spec.characters
                .iter()
                .enumerate()
                .map(|(i, c)| (format!("character[{i}].id"), c.id.as_str()))
                .chain(
                    spec.seats
                        .iter()
                        .enumerate()
                        .map(|(i, s)| (format!("seat[{i}].id"), s.id.as_str())),
                ),
        );
        self.characters = spec.characters.iter().map(|c| c.id.as_str()).collect();
        self.seats = spec.seats.iter().map(|s| s.id.as_str()).collect();
        debug_assert!(holders.len() <= self.characters.len() + self.seats.len());
        self.accounts = self.declare(
            "account",
            spec.accounts
                .iter()
                .enumerate()
                .map(|(i, a)| (format!("account[{i}].id"), a.id.as_str())),
        );
        self.places = self.declare(
            "place",
            spec.world
                .places
                .iter()
                .enumerate()
                .map(|(i, p)| (format!("world.places[{i}]"), p.as_str())),
        );
        self.declare(
            "slot",
            spec.slots
                .iter()
                .enumerate()
                .map(|(i, s)| (format!("slot[{i}].id"), s.id.as_str())),
        );
        self.declare(
            "norm",
            spec.norms
                .iter()
                .enumerate()
                .map(|(i, n)| (format!("norm[{i}].id"), n.id.as_str())),
        );
        self.declare(
            "instrument",
            spec.instruments
                .iter()
                .enumerate()
                .map(|(i, n)| (format!("instrument[{i}].id"), n.id.as_str())),
        );
        self.instruments = spec
            .instruments
            .iter()
            .map(|i| (i.id.as_str(), i))
            .collect();

        self.check_world();
        self.check_considerations();
        self.check_frames();
        self.check_seats();
        self.check_events();
        self.check_slots();
        self.check_norms();
        self.check_instruments();
        self.problems
    }

    fn check_world(&mut self) {
        for (i, [a, b]) in self.spec.world.roads.iter().enumerate() {
            for (j, p) in [a, b].into_iter().enumerate() {
                let ok = self.places.contains(p.as_str());
                self.require(ok, format!("world.roads[{i}][{j}]"), "place", p);
            }
            if a == b {
                self.problem(
                    "HT-S7",
                    format!("world.roads[{i}]"),
                    format!("a road joins `{a}` to itself"),
                );
            }
        }
        for p in self.spec.world.at.keys() {
            let ok = self.places.contains(p.as_str());
            self.require(ok, format!("world.at.{p}"), "place", p);
        }
        for (i, s) in self.spec.sensors.iter().enumerate() {
            let ok = self.seats.contains(s.carried_by.as_str());
            self.require(ok, format!("sensor[{i}].carried_by"), "seat", &s.carried_by);
            if s.accuracy.is_nan() || s.accuracy <= 0.0 {
                self.problem(
                    "HT-S7",
                    format!("sensor[{i}].accuracy"),
                    "a sensor's accuracy is a distance above 0, in metres".into(),
                );
            }
        }
    }

    fn check_considerations(&mut self) {
        let spec = self.spec;
        for (i, c) in spec.considerations.iter().enumerate() {
            for (holder, outcome) in &c.resolves {
                let at = format!("consideration[{i}].resolves.{holder}");
                match spec.outcomes_of(holder) {
                    None => self.require(false, at, "holder", holder),
                    Some(outs) => {
                        let ok = outs.iter().any(|o| o == outcome);
                        self.require(ok, at, &format!("outcome of `{holder}`"), outcome);
                    }
                }
            }
        }
    }

    /// The `available` and `invoked` of every holder (`HT-S3`, `HT-S4`).
    fn check_frames(&mut self) {
        let spec = self.spec;
        let frames = spec
            .characters
            .iter()
            .enumerate()
            .map(|(i, c)| (format!("character[{i}]"), &c.available, &c.invoked))
            .chain(
                spec.seats
                    .iter()
                    .enumerate()
                    .map(|(i, s)| (format!("seat[{i}]"), &s.available, &s.invoked)),
            );
        for (at, available, invoked) in frames {
            for (j, k) in available.iter().enumerate() {
                let ok = self.considerations.contains(k.as_str());
                self.require(ok, format!("{at}.available[{j}]"), "consideration", k);
            }
            for (j, k) in invoked.iter().enumerate() {
                if !available.contains(k) {
                    self.problem(
                        "HT-S4",
                        format!("{at}.invoked[{j}]"),
                        format!("`{k}` is invoked but not available"),
                    );
                }
            }
        }
    }

    fn check_seats(&mut self) {
        for (i, s) in self.spec.seats.iter().enumerate() {
            for (j, k) in s.knows.iter().enumerate() {
                let ok = self.considerations.contains(k.as_str());
                self.require(ok, format!("seat[{i}].knows[{j}]"), "consideration", k);
            }
            if let Some(p) = &s.place {
                let ok = self.places.contains(p.as_str());
                self.require(ok, format!("seat[{i}].place"), "place", p);
            }
            for (j, a) in s.accounts.iter().enumerate() {
                let ok = self.accounts.contains(a.as_str());
                self.require(ok, format!("seat[{i}].accounts[{j}]"), "account", a);
            }
            if let Some(c) = &s.claim {
                let at = format!("seat[{i}].claim");
                if !self.spec.world.at.contains_key(&c.place) {
                    self.problem(
                        "HT-S7",
                        format!("{at}.place"),
                        format!(
                            "the claimed place `{}` has no coordinates in world.at",
                            c.place
                        ),
                    );
                }
                if c.radius.is_nan() || c.radius <= 0.0 {
                    self.problem(
                        "HT-S7",
                        format!("{at}.radius"),
                        "a claim's radius is a distance above 0, in metres".into(),
                    );
                }
            }
        }
    }

    fn check_events(&mut self) {
        let ticks = self.spec.test.ticks;
        for (i, e) in self.spec.events.iter().enumerate() {
            let ok = self.characters.contains(e.holder.as_str())
                || self.seats.contains(e.holder.as_str());
            self.require(ok, format!("event[{i}].holder"), "holder", &e.holder);
            for (j, k) in e.available.iter().enumerate() {
                let ok = self.considerations.contains(k.as_str());
                self.require(ok, format!("event[{i}].available[{j}]"), "consideration", k);
            }
            if e.at >= ticks {
                self.problem(
                    "HT-S7",
                    format!("event[{i}].at"),
                    format!(
                        "tick {} is outside a run of {ticks} ticks (0 to {})",
                        e.at,
                        ticks.saturating_sub(1)
                    ),
                );
            }
        }
    }

    /// The names a read refers to (`HT-S3`, `HT-S8`).
    fn check_read(&mut self, read: &Read, at: &str) {
        let spec = self.spec;
        match read {
            Read::Commitment(c) => {
                let ok = self.characters.contains(c.as_str());
                self.require(ok, at.into(), "character", c);
            }
            Read::Committed(o) => {
                let ok = spec.characters.iter().any(|c| c.outcomes.contains(o));
                self.require(ok, at.into(), "outcome of any character", o);
            }
            Read::Balance(a) => {
                let ok = self.accounts.contains(a.as_str());
                self.require(ok, at.into(), "account", a);
            }
            Read::Route(s) => {
                let ok = self.seats.contains(s.as_str());
                self.require(ok, at.into(), "seat", s);
            }
            Read::Asked(s, c) => {
                let ok = self.seats.contains(s.as_str());
                self.require(ok, at.into(), "seat", s);
                let ok = self.characters.contains(c.as_str());
                self.require(ok, at.into(), "character", c);
            }
            Read::Presented(s, k) => {
                let ok = self.seats.contains(s.as_str());
                self.require(ok, at.into(), "seat", s);
                let ok = self.considerations.contains(k.as_str());
                self.require(ok, at.into(), "consideration", k);
            }
            Read::Tool(i, g, r) => match self.instruments.get(i.as_str()) {
                None => self.require(false, at.into(), "instrument", i),
                Some(inst) if !inst.gives.contains(g) => self.problem(
                    "HT-S8",
                    at.into(),
                    format!("instrument `{i}` does not give `{g}`"),
                ),
                Some(inst) if r.is_none() && inst.fixed_records().len() != 1 => self.problem(
                    "HT-S8",
                    at.into(),
                    format!("instrument `{i}` has several records; name one, as tool({i}, {g}, r)"),
                ),
                Some(_) => {}
            },
            Read::Track(s) | Read::Claim(s) => {
                let seat = s.split_once('@').map_or(s.as_str(), |(seat, _)| seat);
                let ok = self.seats.contains(seat);
                self.require(ok, at.into(), "seat", seat);
            }
            Read::Flows | Read::Balances => {}
        }
    }

    fn check_slots(&mut self) {
        for (i, s) in self.spec.slots.iter().enumerate() {
            let ok = self.seats.contains(s.seat.as_str());
            self.require(ok, format!("slot[{i}].seat"), "seat", &s.seat);
            let at = format!("slot[{i}].truth");
            match Read::parse(&s.truth) {
                Err(message) => self.problem("HT-S5", at, message),
                Ok(read) if !read.is_slot_read() => self.problem(
                    "HT-S5",
                    at,
                    format!("`{read}` is an input of instruments, not the truth of a slot"),
                ),
                Ok(read) => self.check_read(&read, &at),
            }
        }
    }

    fn check_norms(&mut self) {
        for (i, n) in self.spec.norms.iter().enumerate() {
            let ok = self.seats.contains(n.seat.as_str());
            self.require(ok, format!("norm[{i}].seat"), "seat", &n.seat);
            if !NORM_KINDS.contains(&n.kind.as_str()) {
                self.problem(
                    "HT-S6",
                    format!("norm[{i}].kind"),
                    format!(
                        "`{}` is not a norm kind; the kinds are {}",
                        n.kind,
                        NORM_KINDS.join(", ")
                    ),
                );
                continue;
            }
            if n.kind == "instrument" {
                self.check_instrument_norm(i, n);
            }
            if n.kind == "route" {
                match &n.route {
                    None => self.problem(
                        "HT-S6",
                        format!("norm[{i}]"),
                        "a `route` norm needs `route`, the places in order".into(),
                    ),
                    Some(route) => {
                        for (j, p) in route.iter().enumerate() {
                            let ok = self.places.contains(p.as_str());
                            self.require(ok, format!("norm[{i}].route[{j}]"), "place", p);
                        }
                    }
                }
                if let Some(k) = &n.unless {
                    let ok = self.considerations.contains(k.as_str());
                    self.require(ok, format!("norm[{i}].unless"), "consideration", k);
                }
            }
        }
    }

    fn check_instrument_norm(&mut self, i: usize, n: &NormSpec) {
        let (Some(inst), Some(g), 1) = (
            &n.instrument,
            &n.gives,
            usize::from(n.equals.is_some()) + usize::from(n.at_most.is_some()),
        ) else {
            self.problem(
                "HT-S6",
                format!("norm[{i}]"),
                "an `instrument` norm needs `instrument`, `gives`, and one of `equals` or `at_most`"
                    .into(),
            );
            return;
        };
        match self.instruments.get(inst.as_str()) {
            None => self.require(false, format!("norm[{i}].instrument"), "instrument", inst),
            Some(spec) if !spec.gives.contains(g) => self.problem(
                "HT-S8",
                format!("norm[{i}].gives"),
                format!("instrument `{inst}` does not give `{g}`"),
            ),
            Some(_) => {}
        }
    }

    fn check_instruments(&mut self) {
        for (i, inst) in self.spec.instruments.iter().enumerate() {
            if let Some(records) = &inst.records {
                if records.is_empty() {
                    self.problem(
                        "HT-S1",
                        format!("instrument[{i}].records"),
                        "an instrument is asked about at least one record".into(),
                    );
                }
                if let Some(seat) = inst.arrivals_of() {
                    let ok = self.seats.contains(seat);
                    self.require(ok, format!("instrument[{i}].records"), "seat", seat);
                } else if records.iter().any(|r| r.contains('(')) {
                    self.problem(
                        "HT-S5",
                        format!("instrument[{i}].records"),
                        "records are names, or a single `arrivals(s)`".into(),
                    );
                }
            }
            if inst.command.is_empty() {
                self.problem(
                    "HT-S1",
                    format!("instrument[{i}].command"),
                    "the command is empty".into(),
                );
            }
            for (name, text) in &inst.takes {
                let at = format!("instrument[{i}].takes.{name}");
                let records = inst
                    .arrivals_of()
                    .map_or_else(|| inst.fixed_records(), |seat| vec![format!("{seat}@0")]);
                let record = records.first().map_or(ANY_RECORD, String::as_str);
                match Read::parse(&text.replace("{record}", record)) {
                    Err(message) => self.problem("HT-S5", at, message),
                    Ok(Read::Tool(..)) => self.problem(
                        "HT-S5",
                        at,
                        "an instrument cannot take the value of an instrument".into(),
                    ),
                    Ok(read) => self.check_read(&read, &at),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn codes(text: &str) -> Vec<&'static str> {
        match Spec::parse(text) {
            Err(problems) => problems.iter().map(|p| p.code).collect(),
            Ok(spec) => spec.check().iter().map(|p| p.code).collect(),
        }
    }

    const BASE: &str = r#"
        [test]
        name = "t"
        ticks = 3
        [[consideration]]
        id = "k"
        resolves = { c = "a" }
        [[character]]
        id = "c"
        outcomes = ["a", "b"]
        [[seat]]
        id = "s"
        role = "r"
        knows = ["k"]
        [[slot]]
        id = "q"
        seat = "s"
        question = "?"
        truth = "commitment(c)"
    "#;

    #[test]
    fn a_sound_file_has_no_problems() {
        assert_eq!(codes(BASE), Vec::<&str>::new());
    }

    #[test]
    fn each_problem_has_its_code() {
        assert_eq!(codes("[test]\nname = 1"), vec!["HT-S1"]);
        assert_eq!(
            codes(&BASE.replace("ticks = 3", "ticks = 0")),
            vec!["HT-S7"]
        );
        assert_eq!(
            codes(&format!("{BASE}\n[[character]]\nid = \"s\"\noutcomes = []")),
            vec!["HT-S2"]
        );
        assert_eq!(
            codes(&BASE.replace("knows = [\"k\"]", "knows = [\"z\"]")),
            vec!["HT-S3"]
        );
        assert_eq!(
            codes(&BASE.replace(
                "outcomes = [\"a\", \"b\"]",
                "outcomes = [\"a\"]\ninvoked = [\"k\"]"
            )),
            vec!["HT-S4"]
        );
        assert_eq!(
            codes(&BASE.replace("commitment(c)", "committed(a) >= 3")),
            vec!["HT-S5"]
        );
        assert_eq!(
            codes(&format!(
                "{BASE}\n[[norm]]\nid = \"n\"\nkind = \"polite\"\nseat = \"s\""
            )),
            vec!["HT-S6"]
        );
        assert_eq!(
            codes(&format!(
                "{BASE}\n[[instrument]]\nid = \"i\"\ncommand = [\"x\"]\ngives = [\"v\"]\n\
                 [[slot]]\nid = \"q2\"\nseat = \"s\"\nquestion = \"?\"\ntruth = \"tool(i, w)\""
            )),
            vec!["HT-S8"]
        );
    }
}
