mod logic;
use logic::ReboundingToadsAndFrogs;

use cgt::short::partizan::{
    canonical_form::CanonicalForm, games::toads_and_frogs::ToadsAndFrogs,
    partizan_game::PartizanGame, transposition_table::ParallelTranspositionTable,
};
use std::{str::FromStr, time::Instant};

fn outcome(g: &CanonicalForm) -> &'static str {
    let zero = CanonicalForm::new_integer(0);
    let ge = CanonicalForm::leq(&zero, g);
    let le = CanonicalForm::leq(g, &zero);
    match (ge, le) {
        (true, true) => "P",
        (true, false) => "L",
        (false, true) => "R",
        (false, false) => "N",
    }
}

fn main() {
    let args: Vec<usize> = std::env::args()
        .skip(1)
        .map(|s| s.parse().unwrap())
        .collect();
    let (a, c, kmax) = (args[0], args[1], args[2]);
    let tt_std = ParallelTranspositionTable::new();
    let tt_reb = ParallelTranspositionTable::new();
    // width of the "row" column = length of the longest row we will print
    let w = (a + kmax + c).max(3);
    println!(
        "{:<w$}  {:<14} {:<7}  {:<14} {:<7}  {:>5}",
        "row", "standard", "outcome", "rebounding", "outcome", "ms"
    );
    for k in 0..=kmax {
        let s = format!("{}{}{}", "T".repeat(a), ".".repeat(k), "F".repeat(c));
        let t0 = Instant::now();
        let std = ToadsAndFrogs::from_str(&s).unwrap().canonical_form(&tt_std);
        let reb = ReboundingToadsAndFrogs::from_str(&s)
            .unwrap()
            .canonical_form(&tt_reb);
        let ms = t0.elapsed().as_millis();
        println!(
            // {:<14} = pad to 14 characters, left-aligned; .to_string() first so padding works
            "{:<w$}  {:<14} {:<7}  {:<14} {:<7}  {:>5}",
            s,
            std.to_string(),
            outcome(&std),
            reb.to_string(),
            outcome(&reb),
            ms
        );
    }
}
