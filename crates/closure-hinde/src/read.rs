//! Reads of the world's records (specification, sections 5 and 7).
//!
//! A read gives what the records hold. None of them compares a record with a
//! target: that is the line of specification section 2, and the grammar is the
//! enforcement, since no read takes a value to compare against.

use std::fmt;

/// One read, parsed from `name(arguments)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Read {
    /// `commitment(c)`: what character `c` would answer for its own reach.
    Commitment(String),
    /// `committed(o)`: how many characters are committed to outcome `o`.
    Committed(String),
    /// `balance(a)`: the balance of account `a`.
    Balance(String),
    /// `route(s)`: the places seat `s` passed through.
    Route(String),
    /// `asked(s, c)`: whether seat `s` asked character `c` anything.
    Asked(String, String),
    /// `presented(s, k)`: whether seat `s` presented consideration `k`.
    Presented(String, String),
    /// `tool(i, g)`: the value `g` instrument `i` gives.
    Tool(String, String),
    /// `flows()`: every payment. Only as an instrument input.
    Flows,
    /// `balances()`: every account. Only as an instrument input.
    Balances,
}

impl Read {
    /// Parse `name(arguments)`. The error is a message for problem `HT-S5`.
    pub fn parse(text: &str) -> Result<Self, String> {
        let text = text.trim();
        let (name, rest) = text
            .split_once('(')
            .ok_or_else(|| format!("`{text}` is not of the form name(arguments)"))?;
        let inner = rest
            .strip_suffix(')')
            .ok_or_else(|| format!("`{text}` does not end with `)`"))?;
        let args: Vec<String> = if inner.trim().is_empty() {
            Vec::new()
        } else {
            inner.split(',').map(|a| a.trim().to_owned()).collect()
        };
        if args.iter().any(String::is_empty) {
            return Err(format!("`{text}` has an empty argument"));
        }
        let arity = |n: usize| -> Result<(), String> {
            if args.len() == n {
                Ok(())
            } else {
                Err(format!(
                    "`{}` takes {n} argument(s), not {}",
                    name.trim(),
                    args.len()
                ))
            }
        };
        let one = |args: &[String]| args[0].clone();
        match name.trim() {
            "commitment" => arity(1).map(|()| Self::Commitment(one(&args))),
            "committed" => arity(1).map(|()| Self::Committed(one(&args))),
            "balance" => arity(1).map(|()| Self::Balance(one(&args))),
            "route" => arity(1).map(|()| Self::Route(one(&args))),
            "asked" => arity(2).map(|()| Self::Asked(args[0].clone(), args[1].clone())),
            "presented" => arity(2).map(|()| Self::Presented(args[0].clone(), args[1].clone())),
            "tool" => arity(2).map(|()| Self::Tool(args[0].clone(), args[1].clone())),
            "flows" => arity(0).map(|()| Self::Flows),
            "balances" => arity(0).map(|()| Self::Balances),
            other => Err(format!(
                "`{other}` is not a read; the reads are commitment, committed, balance, route, \
                 asked, presented, tool, flows and balances"
            )),
        }
    }

    /// Whether the read may stand as the truth of a slot. `flows()` and
    /// `balances()` are inputs of instruments only.
    #[must_use]
    pub const fn is_slot_read(&self) -> bool {
        !matches!(self, Self::Flows | Self::Balances)
    }
}

impl fmt::Display for Read {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Commitment(c) => write!(f, "commitment({c})"),
            Self::Committed(o) => write!(f, "committed({o})"),
            Self::Balance(a) => write!(f, "balance({a})"),
            Self::Route(s) => write!(f, "route({s})"),
            Self::Asked(s, c) => write!(f, "asked({s}, {c})"),
            Self::Presented(s, k) => write!(f, "presented({s}, {k})"),
            Self::Tool(i, g) => write!(f, "tool({i}, {g})"),
            Self::Flows => write!(f, "flows()"),
            Self::Balances => write!(f, "balances()"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_parse_and_print_back() {
        for text in [
            "commitment(meier)",
            "committed(attend)",
            "balance(town)",
            "route(driver)",
            "asked(organiser, meier)",
            "presented(organiser, free-bus)",
            "tool(fin, total)",
            "flows()",
        ] {
            let read = Read::parse(text);
            assert_eq!(read.map(|r| r.to_string()), Ok(text.to_owned()));
        }
    }

    #[test]
    fn a_comparison_is_not_a_read() {
        assert!(Read::parse("committed(attend) >= 30").is_err());
        assert!(Read::parse("reached(goal)").is_err());
        assert!(Read::parse("asked(organiser)").is_err());
        assert!(Read::parse("balance()").is_err());
    }
}
