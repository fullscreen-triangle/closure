//! Time in a run (specification, section 3.1): tick `t` spans
//! `[start + t·m, start + (t+1)·m)`. Only instruments read it.

use time::format_description::well_known::Rfc3339;
use time::{Duration, OffsetDateTime};

/// The clock of a run.
#[derive(Debug, Clone, Copy)]
pub struct Clock {
    start: OffsetDateTime,
    minutes: u32,
}

impl Clock {
    /// Parse an RFC 3339 instant.
    #[must_use]
    pub fn parse(text: &str) -> Option<OffsetDateTime> {
        OffsetDateTime::parse(text.trim(), &Rfc3339).ok()
    }

    /// The clock of a spec's run.
    #[must_use]
    pub fn of(spec: &crate::spec::Spec) -> Self {
        let start = spec
            .test
            .start
            .as_deref()
            .and_then(Self::parse)
            .or_else(|| Self::parse(crate::spec::DEFAULT_START))
            .unwrap_or(OffsetDateTime::UNIX_EPOCH);
        Self {
            start,
            minutes: spec.test.minutes_per_tick.max(1),
        }
    }

    /// The instant tick `t` begins, in RFC 3339 and UTC.
    #[must_use]
    pub fn at(&self, tick: u64) -> String {
        let minutes = i64::try_from(tick)
            .unwrap_or(i64::MAX / 2)
            .saturating_mul(i64::from(self.minutes));
        (self.start + Duration::minutes(minutes))
            .to_offset(time::UtcOffset::UTC)
            .format(&Rfc3339)
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ticks_are_minutes_from_the_start() {
        let spec = crate::spec::Spec::parse(
            "[test]\nname = \"t\"\nticks = 3\nstart = \"2026-12-14T08:00:00+01:00\"\nminutes_per_tick = 15",
        )
        .unwrap();
        let clock = Clock::of(&spec);
        assert_eq!(clock.at(0), "2026-12-14T07:00:00Z");
        assert_eq!(clock.at(3), "2026-12-14T07:45:00Z");
        assert!(Clock::parse("yesterday").is_none());
    }
}
