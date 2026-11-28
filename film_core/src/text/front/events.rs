//! The events of the language's v3 (step 5).

use language::ast::Name;

use super::live::Val;
use super::*;

/// The number counting how many times an event happened.
pub(super) fn count_var(id: u32) -> String {
    format!("_ev{id}_count")
}

impl Lower<'_> {
    /// `let seen = guard sees agent`: an event kept by a name. False if the
    /// value is none.
    pub(super) fn assign_event(&mut self, _var: &str, _value: &Expr, _number: usize) -> bool {
        false
    }

    /// What is read on an event kept (`seen.happened`, `blast.at`).
    pub(super) fn event_property(&mut self, _id: u32, field: &Name) -> Option<Val> {
        self.not_played(field.span, "an event's value", 5);
        None
    }
}
