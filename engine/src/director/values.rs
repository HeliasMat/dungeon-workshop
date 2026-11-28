//! A value read as the line plays (`get`), and two compared (`same`): the
//! words of the line resolved to what they name now (someone by his code
//! or by a number holding him, a number by its name, a list kept before).

use super::*;
use crate::script::query::{Given, Of, keep, keep_one, list_query};

impl Director {
    /// Someone a word names: his code, or a number of the scene holding
    /// him (`let h = pikachu.holds`).
    pub(super) fn who_of(&self, word: &str) -> Option<Who> {
        match self.vars.get(word) {
            Some(number) => Who::from_number(*number as i64),
            None => Who::parse(word),
        }
    }

    /// What a `get` reads on.
    fn of(&self, word: &str) -> Option<Of> {
        Some(match word {
            "camera" => Of::Camera,
            "place" => Of::Place,
            "vector" | "point" => Of::Vector,
            list if self.vars.contains_key(&format!("{list}_count")) => Of::List(list.to_string()),
            someone => Of::Who(self.who_of(someone)?),
        })
    }

    /// A word a property is given: a number (written, or by its name), or
    /// someone (`direction_to b`; `who` asked).
    fn given(&self, word: &str, who: bool) -> Option<Given> {
        if who && let Some(someone) = self.who_of(word) {
            return Some(Given::Who(someone));
        }
        Some(Given::Number(match word.parse::<f64>() {
            Ok(number) => number,
            Err(_) => *self.vars.get(word)?,
        }))
    }

    /// `get var of prop args…`: the value read now, kept (see `script::query`).
    pub(super) fn get(&mut self, stage: &Stage, var: &str, of: &str, prop: &str, args: &[String]) {
        let Some(of) = self.of(of) else {
            // (No one: kept as no one.)
            if prop == "itself" {
                self.vars.insert(var.to_string(), crate::script::query::NOBODY);
            }
            return;
        };
        // (Someone given: `direction_to b`, alone.)
        let who = prop == "direction_to" && args.len() == 1;
        let Some(given) = args.iter().map(|arg| self.given(arg, who)).collect::<Option<Vec<Given>>>() else { return };
        if let Of::List(list) = &of {
            if let Some(kept) = list_query(list, prop, &given, &self.vars, &self.texts) {
                keep_one(var, &kept, &mut self.vars, &mut self.texts);
            }
            return;
        }
        if let Some(read) = stage.query(&of, prop, &given) {
            keep(var, &read, &mut self.vars, &mut self.texts);
        }
    }

    /// What a word of `same` stands for, to be compared: words kept by
    /// that name, someone's number, a number, the word itself.
    pub(super) fn key_of(&self, word: &str) -> String {
        if let Some(text) = self.texts.get(word) {
            return text.clone();
        }
        if let Some(number) = self.vars.get(word) {
            return number_text(*number);
        }
        match Who::parse(word).filter(|_| word.parse::<f64>().is_err()) {
            Some(who) => number_text(who.number() as f64),
            None => word.to_string(),
        }
    }
}
