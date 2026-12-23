//! The energy shield boots' pool, checked against numbers worked out from the source data.

use poe1::api::Mass;
use poe1::currency::Fraction;
use poe2::{ModView, Pool, RollView, SideView};

fn roll(item_level: u32) -> RollView {
    Pool::boots().unwrap().transmute(item_level).unwrap()
}

fn kind<'a>(side: &'a SideView, label: &str) -> &'a ModView {
    side.mods.iter().find(|m| m.label == label).unwrap()
}

fn tiers(side: &SideView) -> usize {
    side.mods.iter().map(|m| m.tiers.len()).sum()
}

fn fraction(mass: &Mass) -> Fraction {
    let (num, den) = mass.exact.split_once('/').unwrap();
    Fraction::new(num.parse().unwrap(), den.parse().unwrap()).unwrap()
}

fn sum<'a>(masses: impl IntoIterator<Item = &'a Mass>) -> Fraction {
    masses.into_iter().fold(Fraction::ZERO, |sum, mass| {
        sum.checked_add(fraction(mass)).unwrap()
    })
}

#[test]
fn the_whole_pool_at_82() {
    let view = roll(82);
    assert_eq!(view.outcomes, 125);
    assert_eq!((tiers(&view.prefixes), tiers(&view.suffixes)), (44, 81));
    assert_eq!(
        (view.prefixes.mods.len(), view.suffixes.mods.len()),
        (6, 13)
    );
    assert_eq!(view.prefixes.chance.exact, "880/2191");
    assert_eq!(view.prefixes.chance.percent, "40.164309");
    assert_eq!(view.suffixes.chance.exact, "1311/2191");
}

#[test]
fn known_chances_at_82() {
    let view = roll(82);
    let life = kind(&view.prefixes, "+# to maximum Life");
    assert_eq!(life.chance.exact, "180/2191");
    let speed = kind(&view.prefixes, "#% increased Movement Speed");
    assert_eq!(speed.chance.exact, "120/2191");
    assert_eq!(speed.tiers[0].text, "35% increased Movement Speed");
    assert_eq!(speed.tiers[0].level, 82);
    assert_eq!(speed.tiers[0].chance.exact, "20/2191");
    let stun = kind(&view.suffixes, "+# to Stun Threshold");
    assert_eq!(stun.chance.exact, "176/2191");
    let chaos = kind(&view.suffixes, "+#% to Chaos Resistance");
    assert_eq!(chaos.chance.exact, "30/2191");
}

#[test]
fn the_item_level_gates_the_pool() {
    let outcomes = [1, 20, 81, 82, 100].map(|level| roll(level).outcomes);
    assert_eq!(outcomes, [10, 35, 121, 125, 125]);
    let speed = &roll(81).prefixes;
    assert_eq!(
        kind(speed, "#% increased Movement Speed").tiers[0].level,
        65
    );
    let stun = &roll(1).suffixes;
    assert_eq!(kind(stun, "+# to Stun Threshold").chance.exact, "4/49");
}

#[test]
fn every_chance_adds_to_one() {
    let pool = Pool::boots().unwrap();
    for level in 1..=100 {
        let view = pool.transmute(level).unwrap();
        let kinds = || view.prefixes.mods.iter().chain(&view.suffixes.mods);
        for kind in kinds() {
            assert_eq!(
                fraction(&kind.chance),
                sum(kind.tiers.iter().map(|t| &t.chance)),
                "{} at {level}",
                kind.label
            );
        }
        let all = sum(kinds().flat_map(|k| &k.tiers).map(|t| &t.chance));
        assert!(all.is_one(), "level {level}: {all}");
    }
}

#[test]
fn bad_levels_are_refused() {
    let pool = Pool::boots().unwrap();
    for level in [0, 101] {
        assert_eq!(
            pool.transmute(level).unwrap_err(),
            "Item level must be a whole number from 1 to 100."
        );
    }
}

#[test]
fn a_placeholder_weight_is_refused() {
    let json = |weight: &str| {
        format!(
            r##"{{"patch": "p", "weightsUrl": "u", "weightsFetched": "d", "mods": [
                {{"side": "prefix", "name": "Hale", "level": 1, {weight}
                  "label": "+# to maximum Life", "text": "+5 to maximum Life"}}]}}"##
        )
    };
    assert!(Pool::from_json(&json(r#""weight": 2,"#)).is_ok());
    let placeholder = Pool::from_json(&json(r#""weight": 1,"#)).unwrap_err();
    assert!(placeholder.contains("is a placeholder"), "{placeholder}");
    let missing = Pool::from_json(&json("")).unwrap_err();
    assert!(missing.contains("weight"), "{missing}");
}

#[test]
fn no_markup_reaches_the_page() {
    let view = roll(100);
    for kind in view.prefixes.mods.iter().chain(&view.suffixes.mods) {
        let texts = kind.tiers.iter().map(|t| &t.text);
        for text in texts.chain([&kind.label]) {
            assert!(!text.contains(['[', ']', '|']), "{text}");
        }
    }
}
