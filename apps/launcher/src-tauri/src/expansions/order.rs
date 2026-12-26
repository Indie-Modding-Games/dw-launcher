use std::collections::{BTreeMap, BTreeSet};

/// The installed expansions each one needs.
pub type Needs = BTreeMap<String, Vec<String>>;
/// A pack that came as part of another one: part → main.
pub type Parts = BTreeMap<String, String>;

fn needs_of<'a>(needs: &'a Needs, id: &str) -> &'a [String] {
    needs.get(id).map_or(&[], Vec::as_slice)
}

/// `ids` with everything they need, each one after what it needs and otherwise in the order given.
pub fn arranged(ids: &[String], needs: &Needs) -> Vec<String> {
    fn place(id: &str, needs: &Needs, open: &mut BTreeSet<String>, placed: &mut Vec<String>) {
        if !open.insert(id.to_string()) {
            return;
        }
        for need in needs_of(needs, id) {
            place(need, needs, open, placed);
        }
        placed.push(id.to_string());
    }
    let (mut open, mut placed) = (BTreeSet::new(), Vec::new());
    for id in ids {
        place(id, needs, &mut open, &mut placed);
    }
    placed
}

/// What leaves `ids` with `id`: what needs it, and the parts of those that nothing else needs.
pub fn leaving(id: &str, ids: &[String], needs: &Needs, parts: &Parts) -> BTreeSet<String> {
    let mut off = BTreeSet::from([id.to_string()]);
    loop {
        let kept: Vec<&String> = ids.iter().filter(|other| !off.contains(*other)).collect();
        let needed = |part: &String| kept.iter().any(|other| *other != part && needs_of(needs, other).contains(part));
        let next = kept.iter().find(|other| {
            needs_of(needs, other).iter().any(|need| off.contains(need)) || parts.get(**other).is_some_and(|main| off.contains(main)) && !needed(other)
        });
        let Some(next) = next.map(|id| id.to_string()) else { return off };
        off.insert(next);
    }
}

/// Moves `id` `step` places among the ones the player sees: a part goes with its main one.
pub fn moved(ids: &[String], id: &str, step: isize, needs: &Needs, parts: &Parts) -> Vec<String> {
    let (hidden, mut seen): (Vec<String>, Vec<String>) = ids.iter().cloned().partition(|id| parts.contains_key(id));
    if let Some(at) = seen.iter().position(|other| other == id) {
        let to = at.saturating_add_signed(step).min(seen.len() - 1);
        let moved = seen.remove(at);
        seen.insert(to, moved);
    }
    arranged(&[seen, hidden].concat(), needs)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(text: &str) -> Vec<String> {
        text.split_whitespace().map(str::to_string).collect()
    }

    fn needs() -> Needs {
        [("maps", "places"), ("night", "maps"), ("loop", "loop")].into_iter().map(|(id, need)| (id.to_string(), ids(need))).collect()
    }

    fn parts() -> Parts {
        BTreeMap::from([("places".to_string(), "maps".to_string())])
    }

    #[test]
    fn each_one_goes_after_what_it_needs() {
        assert_eq!(arranged(&ids("a maps b"), &needs()), ids("a places maps b"));
        assert_eq!(arranged(&ids("night places"), &needs()), ids("places maps night"));
        assert_eq!(arranged(&ids("loop"), &needs()), ids("loop"));
    }

    #[test]
    fn turning_one_off_takes_what_needs_it_and_its_parts() {
        let off = |id: &str, on: &str, parts: &Parts| leaving(id, &ids(on), &needs(), parts).into_iter().collect::<Vec<_>>();
        assert_eq!(off("places", "a places maps night", &Parts::new()), ids("maps night places"));
        assert_eq!(off("maps", "a places maps", &parts()), ids("maps places"));
        assert_eq!(off("maps", "a places maps", &Parts::new()), ids("maps"));
        let mut shared = needs();
        shared.insert("a".into(), ids("places"));
        assert_eq!(leaving("maps", &ids("a places maps"), &shared, &parts()).into_iter().collect::<Vec<_>>(), ids("maps"));
    }

    #[test]
    fn a_move_counts_only_what_the_player_sees() {
        assert_eq!(moved(&ids("a places maps b"), "b", -1, &needs(), &parts()), ids("a b places maps"));
        assert_eq!(moved(&ids("a places maps"), "a", 1, &needs(), &parts()), ids("places maps a"));
        assert_eq!(moved(&ids("places maps"), "maps", -1, &needs(), &Parts::new()), ids("places maps"), "never before what it needs");
    }
}
