//! The energy shield boots' pool, checked against numbers worked out from the source data.

use poe1::api::Mass;
use poe1::currency::Fraction;
use poe2::{Goal, GoalView, Group, ModView, Pool, RollView, RowView, SideView, StepView, Want};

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

const SPEED: &str = "#% increased Movement Speed";
const LIFE: &str = "+# to maximum Life";
const CHAOS: &str = "+#% to Chaos Resistance";

fn group(wants: &[(&str, u32)]) -> Group {
    let want = |&(label, min_level): &(&str, u32)| Want {
        label: label.to_string(),
        min_level,
    };
    wants.iter().map(want).collect()
}

fn meet(item_level: u32, prefix: Vec<Group>, suffix: Vec<Group>) -> GoalView {
    let goal = Goal { prefix, suffix };
    Pool::boots().unwrap().goal(item_level, &goal).unwrap()
}

/// The level of a kind's second-best tier, so a floor there takes the top two.
fn second(side: &SideView, label: &str) -> u32 {
    kind(side, label).tiers[1].level
}

fn row(step: &StepView, prefix: Option<usize>, suffix: Option<usize>) -> &RowView {
    let found = |r: &&RowView| (r.prefix, r.suffix) == (prefix, suffix);
    step.rows.iter().find(found).unwrap()
}

/// Speed or life, with elemental or chaos resistance: the top two tiers of each.
fn worked_example() -> GoalView {
    let view = roll(82);
    let suffix = |label| (label, second(&view.suffixes, label));
    meet(
        82,
        vec![
            group(&[(SPEED, second(&view.prefixes, SPEED))]),
            group(&[(LIFE, second(&view.prefixes, LIFE))]),
        ],
        vec![
            group(&[
                suffix("+#% to Fire Resistance"),
                suffix("+#% to Cold Resistance"),
                suffix("+#% to Lightning Resistance"),
            ]),
            group(&[suffix(CHAOS)]),
        ],
    )
}

#[test]
fn a_goal_opens_into_its_combinations() {
    let both = worked_example().augmentation;
    assert_eq!(both.rows.len(), 4);
    for prefix in [Some(0), Some(1)] {
        assert_eq!(row(&both, prefix, Some(0)).chance.exact, "20/4807");
        assert_eq!(row(&both, prefix, Some(1)).chance.exact, "5/14421");
    }
    assert_eq!(both.chance.exact, "130/14421");
    assert_eq!(both.chance.percent, "0.901463");
}

#[test]
fn the_rows_add_up_to_the_total() {
    let goal = worked_example();
    for step in [&goal.transmutation, &goal.augmentation] {
        assert_eq!(
            fraction(&step.chance),
            sum(step.rows.iter().map(|r| &r.chance))
        );
    }
    // One modifier: the four groups' weights over the whole pool, with no product.
    assert_eq!(goal.transmutation.rows.len(), 4);
    assert_eq!(goal.transmutation.chance.exact, "30/313");
}

/// The product against both orders of the two orbs, modifier by modifier.
#[test]
fn the_product_matches_playing_both_orbs_out() {
    let view = roll(82);
    let number = |mass: &Mass| {
        let f = fraction(mass);
        f.num() as f64 / f.den() as f64
    };
    let list = |side: &SideView, wanted: &[&str]| -> Vec<(f64, bool)> {
        let tiers = side.mods.iter().flat_map(|kind| {
            let top = |at| at < 2 && wanted.contains(&kind.label.as_str());
            let tiers = kind.tiers.iter().enumerate();
            tiers.map(move |(at, tier)| (number(&tier.chance), top(at)))
        });
        tiers.collect()
    };
    let prefixes = list(&view.prefixes, &[SPEED, LIFE]);
    let suffixes = list(
        &view.suffixes,
        &[
            "+#% to Fire Resistance",
            "+#% to Cold Resistance",
            "+#% to Lightning Resistance",
            CHAOS,
        ],
    );
    let (p_side, s_side) = (number(&view.prefixes.chance), number(&view.suffixes.chance));
    let mut met = 0.0;
    for &(p, p_wanted) in &prefixes {
        for &(s, s_wanted) in &suffixes {
            if p_wanted && s_wanted {
                met += p * (s / s_side) + s * (p / p_side);
            }
        }
    }
    let goal = number(&worked_example().augmentation.chance);
    assert!((met - goal).abs() < 1e-12, "{met} against {goal}");
}

#[test]
fn a_modifier_in_two_groups_counts_once() {
    let any = meet(82, vec![group(&[(SPEED, 1)])], vec![]);
    let split = meet(
        82,
        vec![group(&[(SPEED, 65)]), group(&[(SPEED, 1)])],
        vec![],
    );
    assert_eq!(split.augmentation.chance, any.augmentation.chance);
    // Six tiers of equal weight: two in the first group, the other four in the second.
    assert_eq!(any.augmentation.chance.exact, "3/22");
    let rows = &split.augmentation;
    assert_eq!(row(rows, Some(0), None).chance.exact, "1/22");
    assert_eq!(row(rows, Some(1), None).chance.exact, "1/11");
}

#[test]
fn a_position_without_groups_takes_anything() {
    let nothing = meet(82, vec![], vec![]);
    assert_eq!(nothing.augmentation.chance.exact, "1/1");
    assert!(nothing.transmutation.rows.is_empty());
    let chaos = meet(82, vec![], vec![group(&[(CHAOS, 1)])]);
    assert_eq!(chaos.transmutation.chance.exact, "30/2191");
    assert_eq!(chaos.augmentation.chance.exact, "10/437");
}

#[test]
fn a_tier_above_the_item_level_never_rolls() {
    let goal = meet(81, vec![group(&[(SPEED, 82)])], vec![]);
    assert!(fraction(&goal.transmutation.chance).is_zero());
    assert!(fraction(&goal.augmentation.chance).is_zero());
}

#[test]
fn a_goal_the_boots_cannot_have_is_refused() {
    let pool = Pool::boots().unwrap();
    // Life is a prefix, so it cannot fill the suffix.
    let goal = Goal {
        prefix: vec![],
        suffix: vec![group(&[(LIFE, 1)])],
    };
    let refusal = pool.goal(82, &goal).unwrap_err();
    assert!(refusal.contains("is not a Suffix"), "{refusal}");
    let goal = Goal {
        prefix: vec![],
        suffix: vec![],
    };
    assert!(pool.goal(0, &goal).is_err());
}
