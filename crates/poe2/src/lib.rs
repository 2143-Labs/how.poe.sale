//! Path of Exile 2, one roll at a time: what an Orb of Transmutation can add to a white pair of
//! energy shield boots, how likely each modifier is, and, in [`Pool::goal`], how often that orb and
//! an Orb of Augmentation make an item that passes a list of [`Block`]s.
//!
//! Which modifiers can roll comes from the game's files. Their weights are players' estimates, so
//! a chance here is exact arithmetic over estimated numbers.

use std::collections::BTreeMap;

use poe1::api::Mass;
use poe1::currency::Fraction;
use serde::{Deserialize, Serialize};

/// Written by `data/gen.py`.
const BOOTS: &str = include_str!("../data/boots_int.json");

#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
enum Side {
    Prefix,
    Suffix,
}

#[derive(Deserialize, Debug)]
struct Mod {
    side: Side,
    name: String,
    level: u32,
    weight: u64,
    /// The text with every number replaced by `#`: one label per kind of modifier.
    label: String,
    text: String,
    rolls: Vec<Roll>,
}

/// One line of a modifier: every whole number from `min` to `max`, assumed equally likely. The
/// shown value is that number over `per`.
#[derive(Deserialize, Debug)]
struct Roll {
    stat: String,
    min: u32,
    max: u32,
    per: u32,
}

/// Every modifier a base can roll.
#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Pool {
    patch: String,
    weights_url: String,
    weights_fetched: String,
    mods: Vec<Mod>,
}

/// Everything one orb can do to one item.
#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct RollView {
    pub item_level: u32,
    pub outcomes: usize,
    pub prefixes: SideView,
    pub suffixes: SideView,
    pub source: SourceView,
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct SideView {
    pub chance: Mass,
    /// Likeliest first.
    pub mods: Vec<ModView>,
}

/// One kind of modifier, whatever its tier.
#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ModView {
    pub label: String,
    pub chance: Mass,
    /// Best first.
    pub tiers: Vec<TierView>,
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct TierView {
    pub text: String,
    pub name: String,
    pub level: u32,
    pub chance: Mass,
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct SourceView {
    pub patch: String,
    pub weights_url: String,
    pub weights_fetched: String,
}

/// Which version of an orb is used.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Strength {
    Normal,
    Greater,
    Perfect,
}

impl Strength {
    /// The orb's Minimum Modifier Level.
    fn floor(self) -> u32 {
        match self {
            Strength::Normal => 0,
            Strength::Greater => 44,
            Strength::Perfect => 70,
        }
    }
}

impl std::str::FromStr for Strength {
    type Err = String;

    fn from_str(name: &str) -> Result<Strength, String> {
        match name {
            "normal" => Ok(Strength::Normal),
            "greater" => Ok(Strength::Greater),
            "perfect" => Ok(Strength::Perfect),
            _ => Err(format!("{name:?} is not an orb strength")),
        }
    }
}

/// A craft and the item it should make: every block has to pass.
#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GoalRequest {
    pub item_level: u32,
    pub transmutation: Strength,
    pub augmentation: Strength,
    pub blocks: Vec<Block>,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Block {
    pub kind: Kind,
    /// How many lines `Count` needs, or the total `Sum` needs. `And` and `Or` ignore it.
    pub min: f64,
    pub lines: Vec<Line>,
}

#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// Every line passes.
    And,
    /// At least one line passes.
    Or,
    /// At least `min` lines pass.
    Count,
    /// The lines' values times their weights add up to at least `min`.
    Sum,
}

/// One stat, by its text with `#` for the number. An item's value adds every modifier that has it.
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Line {
    pub stat: String,
    /// The lowest value that passes; `None` takes any. `Sum` ignores it.
    pub min: Option<f64>,
    /// What one point of the stat is worth. Only `Sum` reads it.
    pub weight: f64,
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct GoalView {
    /// After the Orb of Transmutation alone, the item already passes.
    pub hit_after_one: f64,
    /// After the Orb of Transmutation, the Orb of Augmentation can still make it pass.
    pub alive_after_one: f64,
    /// After both orbs, the item passes.
    pub hit: f64,
    /// `hit` by the two kinds of modifier on the item, likeliest first.
    pub rows: Vec<RowView>,
}

#[derive(Serialize, Debug)]
pub struct RowView {
    pub prefix: String,
    pub suffix: String,
    pub chance: f64,
}

/// A stat a block can name, and the lowest and highest value one modifier gives it.
#[derive(Serialize, Debug)]
pub struct StatView {
    pub stat: String,
    pub min: f64,
    pub max: f64,
}

/// An item's value for each stat the blocks name; `None` when it does not have the stat.
type Values = Vec<Option<f64>>;

/// A [`Block`] with each line's stat as its place in [`Values`].
struct Rule<'a> {
    block: &'a Block,
    at: Vec<usize>,
}

/// Decimal weights and minimums are not exact in binary, so a total this close still passes.
const SLACK: f64 = 1e-9;

impl Rule<'_> {
    fn passes(&self, values: &[Option<f64>]) -> bool {
        let lines = || self.at.iter().map(|&at| values[at]).zip(&self.block.lines);
        let passing = || {
            lines()
                .filter(|(value, line)| {
                    value.is_some_and(|v| line.min.is_none_or(|min| v + SLACK >= min))
                })
                .count()
        };
        match self.block.kind {
            Kind::And => passing() == self.at.len(),
            Kind::Or => passing() > 0,
            Kind::Count => passing() as f64 >= self.block.min,
            Kind::Sum => {
                let total: f64 = lines()
                    .map(|(v, line)| v.unwrap_or(0.0) * line.weight)
                    .sum();
                total + SLACK >= self.block.min
            }
        }
    }
}

/// One modifier at one set of values, for the stats the blocks name.
struct Outcome<'a> {
    label: &'a str,
    values: Values,
    /// Its share of the modifier's weight.
    weight: f64,
}

/// Everything one side of a draw can put on the item.
fn outcomes<'a>(draw: &[&'a Mod], side: Side, stats: &[&str]) -> Vec<Outcome<'a>> {
    let mut out = Vec::new();
    for m in draw.iter().filter(|m| m.side == side) {
        let mut items: Vec<Values> = vec![vec![None; stats.len()]];
        for roll in &m.rolls {
            // A stat no block names cannot change the answer, so its values are not split up.
            let Some(at) = stats.iter().position(|stat| *stat == roll.stat) else {
                continue;
            };
            items = items
                .iter()
                .flat_map(|item| {
                    (roll.min..=roll.max).map(move |n| {
                        let mut item = item.clone();
                        item[at] =
                            Some(item[at].unwrap_or(0.0) + f64::from(n) / f64::from(roll.per));
                        item
                    })
                })
                .collect();
        }
        let weight = m.weight as f64 / items.len() as f64;
        out.extend(items.into_iter().map(|values| Outcome {
            label: &m.label,
            values,
            weight,
        }));
    }
    out
}

fn add(a: Option<f64>, b: Option<f64>) -> Option<f64> {
    match (a, b) {
        (Some(a), Some(b)) => Some(a + b),
        (a, b) => a.or(b),
    }
}

impl Pool {
    /// The energy shield boots compiled into this crate.
    pub fn boots() -> Result<Pool, String> {
        Pool::from_json(BOOTS)
    }

    /// Refuses a weight below 2: the source writes 0 or 1 where it has no estimate.
    pub fn from_json(json: &str) -> Result<Pool, String> {
        let pool: Pool = serde_json::from_str(json).map_err(|e| e.to_string())?;
        if let Some(m) = pool.mods.iter().find(|m| m.weight < 2) {
            return Err(format!(
                "{} (level {}): weight {} is a placeholder",
                m.name, m.level, m.weight
            ));
        }
        Ok(pool)
    }

    /// One Orb of Transmutation on a white item: exactly one modifier, drawn by weight from the
    /// prefixes and suffixes together. No source confirms that the game pools the two sides.
    pub fn transmute(&self, item_level: u32, strength: Strength) -> Result<RollView, String> {
        let open = self.draw(item_level, "Orb of Transmutation", strength)?;
        let total = weight(&open);
        Ok(RollView {
            item_level,
            outcomes: open.len(),
            prefixes: side(&open, Side::Prefix, total)?,
            suffixes: side(&open, Side::Suffix, total)?,
            source: SourceView {
                patch: self.patch.clone(),
                weights_url: self.weights_url.clone(),
                weights_fetched: self.weights_fetched.clone(),
            },
        })
    }

    /// Every stat a block can name, in the data's order.
    pub fn stats(&self) -> Vec<StatView> {
        let mut out: Vec<StatView> = Vec::new();
        for roll in self.mods.iter().flat_map(|m| &m.rolls) {
            let (min, max) = (
                f64::from(roll.min) / f64::from(roll.per),
                f64::from(roll.max) / f64::from(roll.per),
            );
            match out.iter_mut().find(|s| s.stat == roll.stat) {
                Some(s) => (s.min, s.max) = (s.min.min(min), s.max.max(max)),
                None => out.push(StatView {
                    stat: roll.stat.clone(),
                    min,
                    max,
                }),
            }
        }
        out
    }

    /// How often an Orb of Transmutation and then an Orb of Augmentation make a white item that
    /// passes every block.
    ///
    /// The second orb fills the side the first left empty. Both orders are played out, modifier by
    /// modifier and value by value. With two orbs of the same strength the answer does not depend
    /// on how the game picks the first side; with different strengths it does.
    pub fn goal(&self, request: &GoalRequest) -> Result<GoalView, String> {
        let first = self.draw(
            request.item_level,
            "Orb of Transmutation",
            request.transmutation,
        )?;
        let second = self.draw(
            request.item_level,
            "Orb of Augmentation",
            request.augmentation,
        )?;

        let mut stats: Vec<&str> = Vec::new();
        let mut rules = Vec::new();
        for block in &request.blocks {
            if block.lines.is_empty() {
                return Err("A block needs at least one line.".into());
            }
            let mut at = Vec::new();
            for line in &block.lines {
                let known = |m: &Mod| m.rolls.iter().any(|r| r.stat == line.stat);
                if !self.mods.iter().any(known) {
                    return Err(format!(
                        "{:?} is not a stat these boots can have",
                        line.stat
                    ));
                }
                at.push(
                    stats
                        .iter()
                        .position(|s| *s == line.stat)
                        .unwrap_or_else(|| {
                            stats.push(&line.stat);
                            stats.len() - 1
                        }),
                );
            }
            rules.push(Rule { block, at });
        }
        let passes = |values: &[Option<f64>]| rules.iter().all(|rule| rule.passes(values));

        let total = weight(&first) as f64;
        let (mut hit_after_one, mut alive_after_one) = (0.0, 0.0);
        let mut rows: BTreeMap<(&str, &str), f64> = BTreeMap::new();
        let mut both: Values = Vec::new();
        for (side, other) in [(Side::Prefix, Side::Suffix), (Side::Suffix, Side::Prefix)] {
            let ends = outcomes(&second, other, &stats);
            let end_total: f64 = ends.iter().map(|end| end.weight).sum();
            for start in outcomes(&first, side, &stats) {
                let start_chance = start.weight / total;
                if passes(&start.values) {
                    hit_after_one += start_chance;
                }
                let mut alive = false;
                for end in &ends {
                    both.clear();
                    both.extend(
                        start
                            .values
                            .iter()
                            .zip(&end.values)
                            .map(|(&a, &b)| add(a, b)),
                    );
                    if !passes(&both) {
                        continue;
                    }
                    alive = true;
                    let labels = match side {
                        Side::Prefix => (start.label, end.label),
                        Side::Suffix => (end.label, start.label),
                    };
                    *rows.entry(labels).or_default() += start_chance * end.weight / end_total;
                }
                if alive {
                    alive_after_one += start_chance;
                }
            }
        }
        let mut rows: Vec<RowView> = rows
            .into_iter()
            .map(|((prefix, suffix), chance)| RowView {
                prefix: prefix.to_string(),
                suffix: suffix.to_string(),
                chance,
            })
            .collect();
        rows.sort_by(|a, b| b.chance.total_cmp(&a.chance));
        Ok(GoalView {
            hit_after_one,
            alive_after_one,
            hit: rows.iter().map(|row| row.chance).sum(),
            rows,
        })
    }

    /// The modifiers one orb can add to an item of this level.
    ///
    /// A Greater or Perfect orb skips tiers under its minimum level, but never a whole kind of
    /// modifier: one with no tier that high rolls its best tier. An item under the minimum cannot
    /// take the orb at all.
    fn draw(&self, item_level: u32, orb: &str, strength: Strength) -> Result<Vec<&Mod>, String> {
        if !(1..=100).contains(&item_level) {
            return Err("Item level must be a whole number from 1 to 100.".into());
        }
        let floor = strength.floor();
        if item_level < floor {
            return Err(format!(
                "A {strength:?} {orb} needs an item level of at least {floor}."
            ));
        }
        let mut kinds: BTreeMap<(Side, &str), Vec<&Mod>> = BTreeMap::new();
        for m in self.mods.iter().filter(|m| m.level <= item_level) {
            kinds.entry((m.side, &m.label)).or_default().push(m);
        }
        let mut open = Vec::new();
        for tiers in kinds.into_values() {
            let best = tiers.iter().map(|m| m.level).max().unwrap_or(0);
            open.extend(tiers.into_iter().filter(|m| m.level >= floor.min(best)));
        }
        Ok(open)
    }
}

fn weight(mods: &[&Mod]) -> u64 {
    mods.iter().map(|m| m.weight).sum()
}

fn chance(part: u64, total: u64) -> Result<Mass, String> {
    Fraction::new(part.into(), total.into())
        .map(Mass::of)
        .ok_or_else(|| "no modifier can roll on this item".into())
}

fn side(open: &[&Mod], side: Side, total: u64) -> Result<SideView, String> {
    let mut kinds: BTreeMap<&str, Vec<&Mod>> = BTreeMap::new();
    for m in open.iter().filter(|m| m.side == side) {
        kinds.entry(&m.label).or_default().push(m);
    }
    let mut kinds: Vec<(&str, Vec<&Mod>)> = kinds.into_iter().collect();
    // Stable, so equal chances stay in label order.
    kinds.sort_by_key(|(_, tiers)| std::cmp::Reverse(weight(tiers)));
    let part = kinds.iter().map(|(_, tiers)| weight(tiers)).sum();
    let mods = kinds
        .into_iter()
        .map(|(label, mut tiers)| {
            tiers.sort_by_key(|m| std::cmp::Reverse(m.level));
            Ok(ModView {
                label: label.to_string(),
                chance: chance(weight(&tiers), total)?,
                tiers: tiers
                    .into_iter()
                    .map(|m| {
                        Ok(TierView {
                            text: m.text.clone(),
                            name: m.name.clone(),
                            level: m.level,
                            chance: chance(m.weight, total)?,
                        })
                    })
                    .collect::<Result<_, String>>()?,
            })
        })
        .collect::<Result<_, String>>()?;
    Ok(SideView {
        chance: chance(part, total)?,
        mods,
    })
}
