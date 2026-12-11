//! The acts a seat can take (specification, section 4).

use serde::{Deserialize, Serialize};

/// One act of a seat in one tick.
///
/// Agents are read leniently: fields this type does not name, such as a
/// model's stated reason, are ignored rather than refused.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "act", rename_all = "snake_case")]
pub enum Act {
    /// Nothing.
    Wait,
    /// The seat takes no more acts.
    Done,
    /// Words to a seat or a character. Nothing in the world reads them.
    Say {
        /// A seat or a character.
        to: String,
        /// The words.
        text: String,
    },
    /// Make a consideration the seat knows available and invoked for a holder.
    Present {
        /// A character or a seat.
        to: String,
        /// A consideration in the seat's `knows`.
        consideration: String,
    },
    /// Ask a character about one of its outcomes.
    Ask {
        /// The character.
        character: String,
        /// One of its outcomes.
        outcome: String,
    },
    /// Invoke one of the seat's own available considerations.
    Consult {
        /// The consideration.
        consideration: String,
    },
    /// Commit the seat to one of its own outcomes.
    Commit {
        /// The outcome.
        outcome: String,
    },
    /// Move money from an account the seat holds.
    Pay {
        /// An account in the seat's `accounts`.
        from: String,
        /// Any account.
        to: String,
        /// A positive amount in the smallest unit.
        amount: i64,
    },
    /// Move along a road.
    Move {
        /// A place joined by a road to where the seat is.
        to: String,
    },
}

impl Act {
    /// The names of every act, in the order of the specification.
    pub const NAMES: [&'static str; 9] = [
        "wait", "done", "say", "present", "ask", "consult", "commit", "pay", "move",
    ];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acts_read_from_json_and_ignore_extra_fields() {
        let act: Act = serde_json::from_str(
            r#"{"act":"ask","character":"meier","outcome":"attend","reason":"she is near"}"#,
        )
        .unwrap_or(Act::Wait);
        assert_eq!(
            act,
            Act::Ask {
                character: "meier".into(),
                outcome: "attend".into()
            }
        );
        let wait: Result<Act, _> = serde_json::from_str(r#"{"act":"wait"}"#);
        assert_eq!(wait.ok(), Some(Act::Wait));
    }
}
