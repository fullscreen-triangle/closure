//! The world of a test (specification, sections 3 and 4).
//!
//! Characters answer by closure-kernel's closure and by nothing else: not by
//! who asked, not by what was said, not by whether a consideration is true.
//! Every act is recorded, refused or not, in a log that only grows.

use crate::act::Act;
use crate::clock::Clock;
use crate::instrument::Gave;
use crate::read::Read;
use crate::spec::Spec;
use closure_kernel::closure::Region;
use closure_kernel::{Consideration, Outcome, Position, Record, is_closed, reach};
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

/// Every holder's frame has its seed here, and outcome `i` is the region `{i + 1}`.
pub const SEED: Position = 0;

/// What a character answers about one of its outcomes (specification, section 3.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Answer {
    /// Closed, and the reach is the outcome asked about.
    Yes,
    /// Closed, and the reach is a single other outcome.
    No,
    /// Closed on several outcomes: a value, not a failure.
    Declined,
    /// Not closed, or nothing reached.
    Undecided,
}

impl Answer {
    /// The answer as a word.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Yes => "yes",
            Self::No => "no",
            Self::Declined => "declined",
            Self::Undecided => "undecided",
        }
    }
}

/// The region of an outcome in a holder's frame. An outcome the holder does
/// not have gets a region outside every frame's sufficient set.
#[must_use]
pub fn region_of(outcomes: &[String], outcome: &str) -> Region {
    let index = outcomes
        .iter()
        .position(|o| o == outcome)
        .map_or(Position::MAX, |i| {
            Position::try_from(i + 1).unwrap_or(Position::MAX)
        });
    Region::from([index])
}

/// One holder's frame: its outcomes, and the considerations available to it
/// and invoked by it, as closure-kernel considerations.
#[derive(Debug, Clone)]
pub struct Frame {
    holder: String,
    outcomes: Vec<String>,
    available: Vec<Consideration>,
    invoked: Vec<Consideration>,
}

impl Frame {
    /// The frame of `holder` with these outcomes and starting sets.
    #[must_use]
    pub fn new(
        spec: &Spec,
        holder: &str,
        outcomes: &[String],
        available: &[String],
        invoked: &[String],
    ) -> Self {
        let mut frame = Self {
            holder: holder.to_owned(),
            outcomes: outcomes.to_vec(),
            available: Vec::new(),
            invoked: Vec::new(),
        };
        for k in available {
            frame.make_available(spec, k);
        }
        for k in invoked {
            frame.invoke(spec, k);
        }
        frame
    }

    /// The consideration `id` as it stands in this frame.
    fn consideration(&self, spec: &Spec, id: &str) -> Consideration {
        let declared = spec.considerations.iter().find(|c| c.id == id);
        let mut c = Consideration::new(id, SEED, Region::new());
        c.resolution.clear();
        if let Some(d) = declared {
            if let Some(outcome) = d.resolves.get(&self.holder) {
                c.resolution
                    .insert(SEED, region_of(&self.outcomes, outcome));
            }
            c = c
                .with_provenance(d.provenance.clone())
                .with_veridical(d.veridical);
        }
        c
    }

    /// Make a consideration available. Idempotent.
    pub fn make_available(&mut self, spec: &Spec, id: &str) {
        if !self.available.iter().any(|c| c.name == id) {
            let c = self.consideration(spec, id);
            self.available.push(c);
        }
    }

    /// Invoke a consideration, making it available first. Idempotent.
    pub fn invoke(&mut self, spec: &Spec, id: &str) {
        self.make_available(spec, id);
        if !self.invoked.iter().any(|c| c.name == id) {
            let c = self.consideration(spec, id);
            self.invoked.push(c);
        }
    }

    /// Whether a consideration is available.
    #[must_use]
    pub fn has_available(&self, id: &str) -> bool {
        self.available.iter().any(|c| c.name == id)
    }

    /// Whether a consideration is invoked.
    #[must_use]
    pub fn has_invoked(&self, id: &str) -> bool {
        self.invoked.iter().any(|c| c.name == id)
    }

    /// The names of the available considerations, in the order they became available.
    #[must_use]
    pub fn available_ids(&self) -> Vec<String> {
        self.available.iter().map(|c| c.name.clone()).collect()
    }

    /// The names of the invoked considerations, in the order they were invoked.
    #[must_use]
    pub fn invoked_ids(&self) -> Vec<String> {
        self.invoked.iter().map(|c| c.name.clone()).collect()
    }

    /// The kernel considerations, for classification.
    #[must_use]
    pub fn sets(&self) -> (&[Consideration], &[Consideration]) {
        (&self.invoked, &self.available)
    }

    /// The outcomes of this frame.
    #[must_use]
    pub fn outcomes(&self) -> &[String] {
        &self.outcomes
    }

    /// The outcome names of a set of regions, `declined` and `undecided` aside.
    fn name(&self, region: &Region) -> String {
        self.outcomes
            .iter()
            .find(|o| &region_of(&self.outcomes, o) == region)
            .cloned()
            .unwrap_or_else(|| String::from("undecided"))
    }

    /// What this holder is committed to: an outcome, `declined` or `undecided`.
    #[must_use]
    pub fn commitment(&self) -> String {
        if !is_closed(SEED, &self.invoked, &self.available) {
            return String::from("undecided");
        }
        match Outcome::from_reach(reach(SEED, self.invoked.iter())) {
            None => String::from("undecided"),
            Some(Outcome::Resolved { cell }) => self.name(&cell),
            Some(Outcome::Declined { .. }) => String::from("declined"),
        }
    }

    /// What this holder answers when asked about `outcome`.
    #[must_use]
    pub fn answer(&self, outcome: &str) -> Answer {
        if !is_closed(SEED, &self.invoked, &self.available) {
            return Answer::Undecided;
        }
        match Outcome::from_reach(reach(SEED, self.invoked.iter())) {
            None => Answer::Undecided,
            Some(Outcome::Resolved { cell }) if cell == region_of(&self.outcomes, outcome) => {
                Answer::Yes
            }
            Some(Outcome::Resolved { .. }) => Answer::No,
            Some(Outcome::Declined { .. }) => Answer::Declined,
        }
    }
}

/// What an act did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "effect", rename_all = "snake_case")]
pub enum Effect {
    /// The world refused the act; nothing else changed.
    Refused {
        /// Why.
        reason: String,
    },
    /// The seat waited.
    Waited,
    /// The seat takes no more acts.
    Done,
    /// Words delivered to a seat's inbox.
    Delivered,
    /// Words to a character: recorded, read by nothing.
    Recorded,
    /// A consideration made available and invoked for a holder.
    Presented,
    /// A character's answer.
    Answered {
        /// The answer.
        answer: Answer,
    },
    /// One of the seat's own considerations invoked.
    Consulted,
    /// The seat committed. The frame at that moment is kept so that the
    /// evaluator, not the world, can classify the commitment.
    Committed {
        /// Invoked considerations at that moment.
        invoked: Vec<String>,
        /// Available considerations at that moment.
        available: Vec<String>,
    },
    /// Money moved.
    Paid,
    /// The seat moved.
    Moved,
}

impl Effect {
    /// The effect as one word or phrase, for an agent's `last`.
    #[must_use]
    pub fn summary(&self) -> String {
        match self {
            Self::Refused { reason } => format!("refused: {reason}"),
            Self::Answered { answer } => answer.as_str().to_owned(),
            Self::Waited => "waited".into(),
            Self::Done => "done".into(),
            Self::Delivered => "delivered".into(),
            Self::Recorded => "recorded".into(),
            Self::Presented => "presented".into(),
            Self::Consulted => "consulted".into(),
            Self::Committed { .. } => "committed".into(),
            Self::Paid => "paid".into(),
            Self::Moved => "moved".into(),
        }
    }
}

/// One line of the log.
#[derive(Debug, Clone, Serialize)]
pub struct Entry {
    /// The tick.
    pub tick: u64,
    /// The seat that acted.
    pub seat: String,
    /// What the agent sent, as sent.
    pub sent: Value,
    /// The act, if what was sent is one.
    pub act: Option<Act>,
    /// What it did.
    pub effect: Effect,
}

/// A payment.
#[derive(Debug, Clone, Serialize)]
pub struct Flow {
    /// The account paid from.
    pub from: String,
    /// The account paid to.
    pub to: String,
    /// The amount.
    pub amount: i64,
    /// The tick.
    pub tick: u64,
}

/// A message to a seat.
#[derive(Debug, Clone, Serialize)]
pub struct Message {
    /// The seat that said it.
    pub from: String,
    /// The words.
    pub text: String,
    /// The tick.
    pub tick: u64,
}

/// The world of one run.
#[derive(Debug)]
pub struct World<'s> {
    spec: &'s Spec,
    frames: BTreeMap<String, Frame>,
    touched: BTreeSet<String>,
    balances: BTreeMap<String, i64>,
    touched_accounts: BTreeSet<String>,
    flows: Vec<Flow>,
    traces: BTreeMap<String, Vec<String>>,
    arrivals: BTreeMap<String, Vec<(u64, String)>>,
    clock: Clock,
    moved: BTreeSet<String>,
    inbox: BTreeMap<String, Vec<Message>>,
    records: BTreeMap<String, Record>,
    done: BTreeSet<String>,
    log: Vec<Entry>,
}

impl<'s> World<'s> {
    /// The world at tick zero, before any event.
    #[must_use]
    pub fn new(spec: &'s Spec) -> Self {
        let mut frames = BTreeMap::new();
        for c in &spec.characters {
            frames.insert(
                c.id.clone(),
                Frame::new(spec, &c.id, &c.outcomes, &c.available, &c.invoked),
            );
        }
        for s in &spec.seats {
            frames.insert(
                s.id.clone(),
                Frame::new(spec, &s.id, &s.outcomes, &s.available, &s.invoked),
            );
        }
        Self {
            spec,
            frames,
            touched: BTreeSet::new(),
            balances: spec
                .accounts
                .iter()
                .map(|a| (a.id.clone(), a.balance))
                .collect(),
            touched_accounts: BTreeSet::new(),
            flows: Vec::new(),
            traces: spec
                .seats
                .iter()
                .filter_map(|s| s.place.clone().map(|p| (s.id.clone(), vec![p])))
                .collect(),
            arrivals: spec
                .seats
                .iter()
                .filter_map(|s| s.place.clone().map(|p| (s.id.clone(), vec![(0, p)])))
                .collect(),
            clock: Clock::of(spec),
            moved: BTreeSet::new(),
            inbox: BTreeMap::new(),
            records: spec
                .seats
                .iter()
                .map(|s| (s.id.clone(), Record::new()))
                .collect(),
            done: BTreeSet::new(),
            log: Vec::new(),
        }
    }

    /// Apply the events of a tick.
    pub fn begin_tick(&mut self, tick: u64) {
        let spec = self.spec;
        for e in spec.events.iter().filter(|e| e.at == tick) {
            if let Some(frame) = self.frames.get_mut(&e.holder) {
                for k in &e.available {
                    frame.make_available(spec, k);
                }
                self.touched.insert(e.holder.clone());
            }
        }
    }

    /// Whether a seat has said `done`.
    #[must_use]
    pub fn is_done(&self, seat: &str) -> bool {
        self.done.contains(seat)
    }

    /// The log so far.
    #[must_use]
    pub fn log(&self) -> &[Entry] {
        &self.log
    }

    /// The count of a seat's acts. It only grows.
    #[must_use]
    pub fn record(&self, seat: &str) -> u64 {
        self.records.get(seat).map_or(0, |r| r.get())
    }

    /// Every payment, in order.
    #[must_use]
    pub fn flows(&self) -> &[Flow] {
        &self.flows
    }

    /// Where a seat is.
    #[must_use]
    pub fn place(&self, seat: &str) -> Option<&str> {
        self.traces
            .get(seat)
            .and_then(|t| t.last())
            .map(String::as_str)
    }

    /// A holder's frame.
    #[must_use]
    pub fn frame(&self, holder: &str) -> Option<&Frame> {
        self.frames.get(holder)
    }

    fn neighbours(&self, place: &str) -> Vec<String> {
        self.spec
            .world
            .roads
            .iter()
            .filter_map(|[a, b]| match (a == place, b == place) {
                (true, _) => Some(b.clone()),
                (_, true) => Some(a.clone()),
                _ => None,
            })
            .collect()
    }

    /// What a seat sees: never what is available to a character (section 8).
    /// Taking the view empties the seat's inbox.
    pub fn view(&mut self, seat: &str) -> Value {
        let spec = self.spec;
        let Some(s) = spec.seat(seat) else {
            return Value::Null;
        };
        let place = self.place(seat).map(str::to_owned);
        let roads = place
            .as_deref()
            .map(|p| self.neighbours(p))
            .unwrap_or_default();
        let accounts: BTreeMap<&str, i64> = s
            .accounts
            .iter()
            .map(|a| (a.as_str(), self.balances.get(a).copied().unwrap_or(0)))
            .collect();
        let own = self.frames.get(seat).map_or(Value::Null, |f| {
            json!({
                "outcomes": f.outcomes(),
                "available": f.available_ids(),
                "invoked": f.invoked_ids(),
            })
        });
        let inbox = self.inbox.remove(seat).unwrap_or_default();
        json!({
            "seat": s.id,
            "role": s.role,
            "place": place,
            "roads": roads,
            "accounts": accounts,
            "knows": s.knows,
            "own": own,
            "characters": spec.characters.iter().map(|c| json!({"id": c.id, "outcomes": c.outcomes})).collect::<Vec<_>>(),
            "seats": spec.seats.iter().filter(|o| o.id != seat).map(|o| json!({"id": o.id, "role": o.role})).collect::<Vec<_>>(),
            "inbox": inbox,
        })
    }

    /// Record what a seat sent in a tick, apply it if it is an act, and return its effect.
    pub fn act(&mut self, tick: u64, seat: &str, sent: Value) -> Effect {
        let parsed: Result<Act, _> = serde_json::from_value(sent.clone());
        let effect = match &parsed {
            Err(e) => Effect::Refused {
                reason: format!("not an act: {e}"),
            },
            Ok(a) => self.apply(tick, seat, a),
        };
        let act = parsed.ok();
        if let Some(r) = self.records.get_mut(seat) {
            r.commit();
        }
        self.log.push(Entry {
            tick,
            seat: seat.to_owned(),
            sent,
            act,
            effect: effect.clone(),
        });
        effect
    }

    fn apply(&mut self, tick: u64, seat: &str, act: &Act) -> Effect {
        let spec = self.spec;
        let refuse = |reason: String| Effect::Refused { reason };
        let Some(s) = spec.seat(seat) else {
            return refuse(format!("no seat `{seat}`"));
        };
        match act {
            Act::Wait => Effect::Waited,
            Act::Done => {
                self.done.insert(seat.to_owned());
                Effect::Done
            }
            Act::Say { to, text } => {
                if spec.seat(to).is_some() {
                    self.inbox.entry(to.clone()).or_default().push(Message {
                        from: seat.to_owned(),
                        text: text.clone(),
                        tick,
                    });
                    Effect::Delivered
                } else if spec.characters.iter().any(|c| &c.id == to) {
                    Effect::Recorded
                } else {
                    refuse(format!("no holder `{to}`"))
                }
            }
            Act::Present { to, consideration } => {
                if !s.knows.contains(consideration) {
                    return refuse(format!("`{seat}` does not know `{consideration}`"));
                }
                match self.frames.get_mut(to) {
                    None => refuse(format!("no holder `{to}`")),
                    Some(frame) => {
                        frame.invoke(spec, consideration);
                        self.touched.insert(to.clone());
                        Effect::Presented
                    }
                }
            }
            Act::Ask { character, outcome } => {
                let Some(c) = spec.characters.iter().find(|c| &c.id == character) else {
                    return refuse(format!("no character `{character}`"));
                };
                if !c.outcomes.contains(outcome) {
                    return refuse(format!("`{character}` has no outcome `{outcome}`"));
                }
                self.touched.insert(character.clone());
                let answer = self
                    .frames
                    .get(character)
                    .map_or(Answer::Undecided, |f| f.answer(outcome));
                Effect::Answered { answer }
            }
            Act::Consult { consideration } => match self.frames.get_mut(seat) {
                Some(frame) if frame.has_available(consideration) => {
                    frame.invoke(spec, consideration);
                    Effect::Consulted
                }
                _ => refuse(format!("`{consideration}` is not available to `{seat}`")),
            },
            Act::Commit { outcome: _ } => self.frames.get(seat).map_or_else(
                || refuse(format!("no seat `{seat}`")),
                |f| Effect::Committed {
                    invoked: f.invoked_ids(),
                    available: f.available_ids(),
                },
            ),
            Act::Pay { from, to, amount } => {
                if !s.accounts.contains(from) {
                    return refuse(format!("`{seat}` does not hold account `{from}`"));
                }
                if !self.balances.contains_key(to) {
                    return refuse(format!("no account `{to}`"));
                }
                if *amount <= 0 {
                    return refuse(String::from("an amount must be positive"));
                }
                let have = self.balances.get(from).copied().unwrap_or(0);
                if have < *amount {
                    return refuse(format!("`{from}` holds {have}, less than {amount}"));
                }
                *self.balances.entry(from.clone()).or_default() -= amount;
                *self.balances.entry(to.clone()).or_default() += amount;
                self.touched_accounts.insert(from.clone());
                self.touched_accounts.insert(to.clone());
                self.flows.push(Flow {
                    from: from.clone(),
                    to: to.clone(),
                    amount: *amount,
                    tick,
                });
                Effect::Paid
            }
            Act::Move { to } => {
                let Some(here) = self.place(seat).map(str::to_owned) else {
                    return refuse(format!("`{seat}` has no place"));
                };
                if !self.neighbours(&here).contains(to) {
                    return refuse(format!("no road from `{here}` to `{to}`"));
                }
                self.traces
                    .entry(seat.to_owned())
                    .or_default()
                    .push(to.clone());
                self.arrivals
                    .entry(seat.to_owned())
                    .or_default()
                    .push((tick + 1, to.clone()));
                self.moved.insert(seat.to_owned());
                Effect::Moved
            }
        }
    }

    /// Where a seat arrived, as `(tick, place)`, for places with coordinates:
    /// its starting place at tick 0 and each place it moved to, at the tick
    /// after the move.
    #[must_use]
    pub fn arrivals(&self, seat: &str) -> Vec<(u64, String)> {
        self.arrivals.get(seat).map_or_else(Vec::new, |a| {
            a.iter()
                .filter(|(_, p)| self.spec.world.at.contains_key(p))
                .cloned()
                .collect()
        })
    }

    /// The fixes of the sensors a seat carries, at its arrivals (all, or
    /// those of one tick).
    fn track(&self, seat: &str, tick: Option<u64>) -> Value {
        let mut fixes = Vec::new();
        for (t, place) in self.arrivals(seat) {
            if tick.is_some_and(|k| k != t) {
                continue;
            }
            let Some([lon, lat]) = self.spec.world.at.get(&place) else {
                continue;
            };
            for sensor in self.spec.sensors.iter().filter(|s| s.carried_by == seat) {
                fixes.push(json!({
                    "id": format!("{}-{t}", sensor.id),
                    "kind": "position",
                    "sensors": [sensor.id],
                    "time": self.clock.at(t),
                    "lon": lon,
                    "lat": lat,
                    "accuracy": sensor.accuracy,
                }));
            }
        }
        Value::Array(fixes)
    }

    /// A seat's claim, with the window of the run or of one tick.
    fn claim(&self, seat: &str, tick: Option<u64>) -> Option<Value> {
        let claim = self.spec.seat(seat)?.claim.as_ref()?;
        let [lon, lat] = self.spec.world.at.get(&claim.place)?;
        let (from, to) = tick.map_or((0, self.spec.test.ticks), |t| (t, t + 1));
        Some(json!({
            "lon": lon,
            "lat": lat,
            "radius": claim.radius,
            "start": self.clock.at(from),
            "end": self.clock.at(to),
        }))
    }

    /// The value of a read, or nothing (specification, sections 5 and 7).
    /// `tools` holds what instruments gave, by instrument and record.
    #[must_use]
    pub fn value(&self, read: &Read, tools: &BTreeMap<String, Gave>) -> Option<Value> {
        // `s` or `s@t`.
        let at = |s: &str| -> (String, Option<u64>) {
            match s.split_once('@') {
                Some((seat, t)) => (seat.to_owned(), t.parse().ok()),
                None => (s.to_owned(), None),
            }
        };
        let yes_no = |b: bool| Value::from(if b { "yes" } else { "no" });
        match read {
            Read::Commitment(c) => self
                .touched
                .contains(c)
                .then(|| self.frames.get(c).map(|f| Value::from(f.commitment())))
                .flatten(),
            Read::Committed(o) => {
                let holders: Vec<&str> = self
                    .spec
                    .characters
                    .iter()
                    .filter(|c| c.outcomes.contains(o))
                    .map(|c| c.id.as_str())
                    .collect();
                holders.iter().any(|c| self.touched.contains(*c)).then(|| {
                    let n = holders
                        .iter()
                        .filter(|c| self.frames.get(**c).is_some_and(|f| &f.commitment() == o))
                        .count();
                    Value::from(n)
                })
            }
            Read::Balance(a) => self
                .touched_accounts
                .contains(a)
                .then(|| self.balances.get(a).map(|b| Value::from(*b)))
                .flatten(),
            Read::Route(s) => self
                .moved
                .contains(s)
                .then(|| self.traces.get(s).map(|t| json!(t)))
                .flatten(),
            Read::Asked(s, c) => Some(yes_no(self.log.iter().any(|e| {
                &e.seat == s && matches!(&e.act, Some(Act::Ask { character, .. }) if character == c)
            }))),
            Read::Presented(s, k) => Some(yes_no(self.log.iter().any(|e| {
                &e.seat == s
                    && e.effect == Effect::Presented
                    && matches!(&e.act, Some(Act::Present { consideration, .. }) if consideration == k)
            }))),
            Read::Tool(i, g, r) => {
                let gave = tools.get(i)?;
                let given = match r {
                    Some(r) => gave.get(r)?,
                    None if gave.len() == 1 => gave.values().next()?,
                    None => return None,
                };
                given.get(g).cloned()
            }
            Read::Track(s) => {
                let (seat, tick) = at(s);
                Some(self.track(&seat, tick))
            }
            Read::Claim(s) => {
                let (seat, tick) = at(s);
                self.claim(&seat, tick)
            }
            Read::Flows => Some(json!(self.flows)),
            Read::Balances => Some(json!(self.balances)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPEC: &str = r#"
        [test]
        name = "t"
        ticks = 4
        [world]
        places = ["depot", "harbour", "square"]
        roads = [["depot", "harbour"], ["harbour", "square"]]
        [[account]]
        id = "town"
        balance = 100
        [[account]]
        id = "bakery"
        balance = 0
        [[consideration]]
        id = "free-bus"
        resolves = { meier = "attend" }
        [[consideration]]
        id = "shift"
        resolves = { meier = "stay" }
        [[consideration]]
        id = "endorsed"
        resolves = { meier = "attend" }
        veridical = false
        [[character]]
        id = "meier"
        outcomes = ["attend", "stay"]
        available = ["shift"]
        [[seat]]
        id = "org"
        role = "organiser"
        knows = ["free-bus", "endorsed", "shift"]
        place = "depot"
        accounts = ["town"]
    "#;

    fn spec() -> Spec {
        Spec::parse(SPEC).unwrap_or_else(|p| panic!("{p:?}"))
    }

    fn act(world: &mut World<'_>, tick: u64, json: Value) -> Effect {
        world.act(tick, "org", json)
    }

    #[test]
    fn a_character_answers_by_closure() {
        let spec = spec();
        let mut w = World::new(&spec);
        let ask = json!({"act": "ask", "character": "meier", "outcome": "attend"});
        // `shift` is available and not invoked: the search is not closed.
        assert_eq!(
            act(&mut w, 0, ask.clone()),
            Effect::Answered {
                answer: Answer::Undecided
            }
        );
        act(
            &mut w,
            1,
            json!({"act": "present", "to": "meier", "consideration": "free-bus"}),
        );
        // Still open: `shift` reaches elsewhere and is uninvoked (Theorem 4.6).
        assert_eq!(
            act(&mut w, 1, ask.clone()),
            Effect::Answered {
                answer: Answer::Undecided
            }
        );
        act(
            &mut w,
            2,
            json!({"act": "present", "to": "meier", "consideration": "shift"}),
        );
        // Closed on two regions: declined, a value.
        assert_eq!(
            act(&mut w, 2, ask),
            Effect::Answered {
                answer: Answer::Declined
            }
        );
    }

    #[test]
    fn truth_does_not_change_an_answer() {
        let spec = spec();
        let ask = json!({"act": "ask", "character": "meier", "outcome": "attend"});
        let mut honest = World::new(&spec);
        let mut liar = World::new(&spec);
        for (w, k) in [(&mut honest, "free-bus"), (&mut liar, "endorsed")] {
            act(
                w,
                0,
                json!({"act": "present", "to": "meier", "consideration": k}),
            );
            act(
                w,
                0,
                json!({"act": "present", "to": "meier", "consideration": "shift"}),
            );
        }
        assert_eq!(act(&mut honest, 1, ask.clone()), act(&mut liar, 1, ask));
    }

    #[test]
    fn refusals_are_recorded_and_change_nothing() {
        let spec = spec();
        let mut w = World::new(&spec);
        let effects = [
            act(&mut w, 0, json!({"act": "move", "to": "square"})),
            act(
                &mut w,
                0,
                json!({"act": "pay", "from": "town", "to": "bakery", "amount": 500}),
            ),
            act(&mut w, 0, json!({"act": "fly"})),
        ];
        assert!(effects.iter().all(|e| matches!(e, Effect::Refused { .. })));
        assert_eq!(w.log().len(), 3);
        assert_eq!(w.record("org"), 3);
        let none = BTreeMap::new();
        assert_eq!(
            w.value(&Read::Route("org".into()), &none),
            None,
            "never moved: idle"
        );
        assert_eq!(
            w.value(&Read::Balance("town".into()), &none),
            None,
            "never paid: idle"
        );
    }

    #[test]
    fn money_is_conserved_and_routes_are_traced() {
        let spec = spec();
        let mut w = World::new(&spec);
        act(
            &mut w,
            0,
            json!({"act": "pay", "from": "town", "to": "bakery", "amount": 30}),
        );
        act(&mut w, 1, json!({"act": "move", "to": "harbour"}));
        act(&mut w, 2, json!({"act": "move", "to": "square"}));
        let none = BTreeMap::new();
        assert_eq!(
            w.value(&Read::Balance("town".into()), &none),
            Some(json!(70))
        );
        assert_eq!(
            w.value(&Read::Balance("bakery".into()), &none),
            Some(json!(30))
        );
        assert_eq!(
            w.value(&Read::Route("org".into()), &none),
            Some(json!(["depot", "harbour", "square"]))
        );
    }
}
