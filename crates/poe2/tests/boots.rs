//! The energy shield boots' pool, checked against numbers worked out from the source data.

use poe1::api::Mass;
use poe1::currency::Fraction;
use poe2::{Block, GoalRequest, GoalView, Kind, Line, ModView, Pool, RollView, SideView, Strength};

const SPEED: &str = "#% increased Movement Speed";
const LIFE: &str = "+# to maximum Life";
const FIRE: &str = "+#% to Fire Resistance";
const COLD: &str = "+#% to Cold Resistance";
const LIGHTNING: &str = "+#% to Lightning Resistance";
const CHAOS: &str = "+#% to Chaos Resistance";
const STUN: &str = "+# to Stun Threshold";
const REGENERATION: &str = "# Life Regeneration per second";

fn roll_with(item_level: u32, strength: Strength) -> RollView {
    let pool = Pool::boots().unwrap();
    pool.transmute(item_level, strength).unwrap()
}

fn roll(item_level: u32) -> RollView {
    roll_with(item_level, Strength::Normal)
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
    let life = kind(&view.prefixes, LIFE);
    assert_eq!(life.chance.exact, "180/2191");
    let speed = kind(&view.prefixes, SPEED);
    assert_eq!(speed.chance.exact, "120/2191");
    assert_eq!(speed.tiers[0].text, "35% increased Movement Speed");
    assert_eq!(speed.tiers[0].level, 82);
    assert_eq!(speed.tiers[0].chance.exact, "20/2191");
    let stun = kind(&view.suffixes, STUN);
    assert_eq!(stun.chance.exact, "176/2191");
    let chaos = kind(&view.suffixes, CHAOS);
    assert_eq!(chaos.chance.exact, "30/2191");
}

#[test]
fn the_item_level_gates_the_pool() {
    let outcomes = [1, 20, 81, 82, 100].map(|level| roll(level).outcomes);
    assert_eq!(outcomes, [10, 35, 121, 125, 125]);
    let speed = &roll(81).prefixes;
    assert_eq!(kind(speed, SPEED).tiers[0].level, 65);
    let stun = &roll(1).suffixes;
    assert_eq!(kind(stun, STUN).chance.exact, "4/49");
}

#[test]
fn every_chance_adds_to_one() {
    let pool = Pool::boots().unwrap();
    for (strength, from) in [
        (Strength::Normal, 1),
        (Strength::Greater, 44),
        (Strength::Perfect, 70),
    ] {
        for level in from..=100 {
            let view = pool.transmute(level, strength).unwrap();
            let kinds = || view.prefixes.mods.iter().chain(&view.suffixes.mods);
            for kind in kinds() {
                assert_eq!(
                    fraction(&kind.chance),
                    sum(kind.tiers.iter().map(|t| &t.chance)),
                    "{} at {level}, {strength:?}",
                    kind.label
                );
            }
            let all = sum(kinds().flat_map(|k| &k.tiers).map(|t| &t.chance));
            assert!(all.is_one(), "level {level}, {strength:?}: {all}");
        }
    }
}

#[test]
fn bad_levels_are_refused() {
    let pool = Pool::boots().unwrap();
    for level in [0, 101] {
        assert_eq!(
            pool.transmute(level, Strength::Normal).unwrap_err(),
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
                  "label": "+# to maximum Life", "text": "+5 to maximum Life", "rolls": []}}]}}"##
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

/// Item level, orb, outcomes, prefix chance, movement speed's chance and tier levels.
type OrbCase = (
    u32,
    Strength,
    usize,
    &'static str,
    &'static str,
    &'static [u32],
);

#[test]
fn stronger_orbs_drop_the_low_tiers() {
    let cases: [OrbCase; 5] = [
        (82, Strength::Greater, 58, "18/49", "3/49", &[82, 65, 46]),
        (82, Strength::Perfect, 23, "20/67", "10/201", &[82]),
        // No speed tier from level 70 up can roll below item level 82, so the best one does.
        (81, Strength::Perfect, 20, "20/57", "10/171", &[65]),
        (70, Strength::Perfect, 19, "60/163", "10/163", &[65]),
        (44, Strength::Greater, 18, "20/51", "10/153", &[33]),
    ];
    for (level, strength, outcomes, prefixes, chance, tiers) in cases {
        let view = roll_with(level, strength);
        assert_eq!(view.outcomes, outcomes, "{strength:?} at {level}");
        assert_eq!(view.prefixes.chance.exact, prefixes);
        let speed = kind(&view.prefixes, SPEED);
        assert_eq!(speed.chance.exact, chance);
        let levels: Vec<u32> = speed.tiers.iter().map(|t| t.level).collect();
        assert_eq!(levels, tiers);
    }
}

#[test]
fn an_item_under_the_minimum_level_cannot_take_the_orb() {
    let pool = Pool::boots().unwrap();
    assert_eq!(
        pool.transmute(69, Strength::Perfect).unwrap_err(),
        "A Perfect Orb of Transmutation needs an item level of at least 70."
    );
    assert_eq!(
        pool.transmute(43, Strength::Greater).unwrap_err(),
        "A Greater Orb of Transmutation needs an item level of at least 44."
    );
    let request = GoalRequest {
        item_level: 69,
        transmutation: Strength::Normal,
        augmentation: Strength::Perfect,
        blocks: vec![],
    };
    assert_eq!(
        pool.goal(&request).unwrap_err(),
        "A Perfect Orb of Augmentation needs an item level of at least 70."
    );
}

#[test]
fn every_stat_with_its_range() {
    let stats = Pool::boots().unwrap().stats();
    assert_eq!(stats.len(), 18);
    for (stat, min, max) in [
        (LIFE, 10.0, 159.0),
        (CHAOS, 4.0, 27.0),
        // The hybrid prefix has the lowest value and the suffix the highest.
        (STUN, 6.0, 352.0),
        (REGENERATION, 1.0, 23.0),
    ] {
        let view = stats.iter().find(|s| s.stat == stat).unwrap();
        assert_eq!((view.min, view.max), (min, max), "{stat}");
    }
}

/// Lines that each need a value.
fn block(kind: Kind, min: f64, lines: &[(&str, Option<f64>)]) -> Block {
    let line = |&(stat, min): &(&str, Option<f64>)| Line {
        stat: stat.to_string(),
        min,
        weight: 1.0,
    };
    Block {
        kind,
        min,
        lines: lines.iter().map(line).collect(),
    }
}

/// Lines that each have a weight.
fn total(min: f64, lines: &[(&str, f64)]) -> Block {
    let line = |&(stat, weight): &(&str, f64)| Line {
        stat: stat.to_string(),
        min: None,
        weight,
    };
    Block {
        kind: Kind::Sum,
        min,
        lines: lines.iter().map(line).collect(),
    }
}

/// Life or speed, with a resistance of 35 or more.
fn example() -> Vec<Block> {
    let high = Some(35.0);
    vec![
        block(Kind::Count, 1.0, &[(LIFE, None), (SPEED, None)]),
        block(
            Kind::Count,
            1.0,
            &[(FIRE, high), (COLD, high), (LIGHTNING, high), (CHAOS, high)],
        ),
    ]
}

/// The goal at item level 82.
fn meet(transmutation: Strength, augmentation: Strength, blocks: Vec<Block>) -> GoalView {
    let request = GoalRequest {
        item_level: 82,
        transmutation,
        augmentation,
        blocks,
    };
    Pool::boots().unwrap().goal(&request).unwrap()
}

fn plain(blocks: Vec<Block>) -> GoalView {
    meet(Strength::Normal, Strength::Normal, blocks)
}

fn close(got: f64, (num, den): (u32, u32)) {
    let want = f64::from(num) / f64::from(den);
    assert!((got - want).abs() < 1e-12, "{got} against {num}/{den}");
}

type Share = (u32, u32);

fn check(view: &GoalView, after_one: Share, alive: Share, hit: Share, rows: usize) {
    close(view.hit_after_one, after_one);
    close(view.alive_after_one, alive);
    close(view.hit, hit);
    assert_eq!(view.rows.len(), rows);
}

const NEVER: Share = (0, 1);

#[test]
fn life_or_speed_with_a_high_resistance() {
    let view = plain(example());
    check(&view, NEVER, (432, 2191), (15, 437), 6);
    let rows: f64 = view.rows.iter().map(|row| row.chance).sum();
    assert!((rows - view.hit).abs() < 1e-12);
    // Chaos stops at 27, so only the three elements are left.
    assert!(view.rows.iter().all(|row| row.suffix != CHAOS));

    let perfect = meet(Strength::Perfect, Strength::Perfect, example());
    check(&perfect, NEVER, (80, 201), (20, 141), 6);
    let mixed = meet(Strength::Perfect, Strength::Normal, example());
    check(&mixed, NEVER, (80, 201), (108005, 966207), 6);
}

#[test]
fn a_sum_weighs_the_values() {
    let view = plain(vec![total(90.0, &[(SPEED, 2.0), (FIRE, 1.0)])]);
    check(&view, NEVER, (164, 2191), (16, 4807), 1);
    // 30 speed is already 60, with any suffix.
    let view = plain(vec![total(60.0, &[(SPEED, 2.0), (LIFE, 0.25)])]);
    check(&view, (40, 2191), (193, 313), (1, 22), 13);
}

#[test]
fn and_or_and_count() {
    let speed = (SPEED, Some(30.0));
    let view = plain(vec![block(Kind::And, 0.0, &[speed, (FIRE, Some(31.0))])]);
    check(&view, NEVER, (100, 2191), (10, 4807), 1);
    let view = plain(vec![block(Kind::Or, 0.0, &[(REGENERATION, Some(20.0))])]);
    check(&view, (724, 129269), (52644, 129269), (724, 77349), 6);
    let lines = [
        speed,
        (LIFE, Some(100.0)),
        (FIRE, Some(35.0)),
        (COLD, Some(35.0)),
    ];
    let view = plain(vec![block(Kind::Count, 2.0, &lines)]);
    check(&view, NEVER, (188, 2191), (10, 1311), 4);
}

/// No single modifier gives 400, but the hybrid prefix and the suffix together can.
#[test]
fn a_stat_adds_up_over_both_modifiers() {
    let view = plain(vec![block(Kind::And, 0.0, &[(STUN, Some(400.0))])]);
    check(&view, NEVER, (97096, 2570043), (3428, 5638611), 1);
}

#[test]
fn a_value_above_every_tier_never_hits() {
    let view = plain(vec![block(Kind::Or, 0.0, &[(CHAOS, Some(35.0))])]);
    check(&view, NEVER, NEVER, NEVER, 0);
}

#[test]
fn no_blocks_take_anything() {
    close(plain(vec![]).hit, (1, 1));
}

#[test]
fn a_block_the_engine_cannot_read_is_refused() {
    let pool = Pool::boots().unwrap();
    let refusal = |lines: &[(&str, Option<f64>)]| {
        let request = GoalRequest {
            item_level: 82,
            transmutation: Strength::Normal,
            augmentation: Strength::Normal,
            blocks: vec![block(Kind::And, 0.0, lines)],
        };
        pool.goal(&request).unwrap_err()
    };
    assert_eq!(refusal(&[]), "A block needs at least one line.");
    let unknown = refusal(&[("+# to Spirit", None)]);
    assert!(unknown.contains("is not a stat"), "{unknown}");
}
