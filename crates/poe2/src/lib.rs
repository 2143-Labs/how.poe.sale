//! Path of Exile 2, one roll at a time: what an Orb of Transmutation can add to a white pair of
//! energy shield boots, how likely each modifier is, and how likely that orb and an Orb of
//! Augmentation are to make the item a [`Goal`] describes.
//!
//! Which modifiers can roll comes from the game's files. Their weights are players' estimates, so
//! a chance here is exact arithmetic over estimated numbers.

use std::collections::BTreeMap;

use poe1::api::Mass;
use poe1::currency::Fraction;
use serde::{Deserialize, Serialize};

/// Written by `data/gen.py`.
const BOOTS: &str = include_str!("../data/boots_int.json");

#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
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

/// The magic item wanted: what its one prefix and its one suffix may be. A position takes any of
/// its groups, and one with no groups takes anything.
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Goal {
    pub prefix: Vec<Group>,
    pub suffix: Vec<Group>,
}

/// Modifiers that are as good as each other.
pub type Group = Vec<Want>;

/// One kind of modifier, at the tier that needs `min_level` or a better one.
#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Want {
    pub label: String,
    pub min_level: u32,
}

/// How often a goal is met.
#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct GoalView {
    /// After the Orb of Transmutation: its one modifier is in one of the groups.
    pub transmutation: StepView,
    /// After an Orb of Augmentation too: both positions are as wanted.
    pub augmentation: StepView,
}

#[derive(Serialize, Debug)]
pub struct StepView {
    pub chance: Mass,
    /// Likeliest first. No item is in two rows, so they add up to `chance`.
    pub rows: Vec<RowView>,
}

/// One combination, each group by its place in the goal. `None` is a position no group fills.
#[derive(Serialize, Debug)]
pub struct RowView {
    pub prefix: Option<usize>,
    pub suffix: Option<usize>,
    pub chance: Mass,
}

/// One position's groups as weights.
struct Position {
    /// Everything the side can roll.
    side: u64,
    groups: Vec<u64>,
}

impl Position {
    /// What the position accepts: its groups, or the whole side when it has none.
    fn accepted(&self) -> Vec<(Option<usize>, u64)> {
        if self.groups.is_empty() {
            return vec![(None, self.side)];
        }
        let groups = self.groups.iter().enumerate();
        groups.map(|(at, &weight)| (Some(at), weight)).collect()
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
    pub fn transmute(&self, item_level: u32) -> Result<RollView, String> {
        let open = self.open(item_level)?;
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

    /// How often a white item meets the goal after an Orb of Transmutation, and after an Orb of
    /// Augmentation as well.
    ///
    /// The second orb fills the side the first left empty, so the item ends with one draw from each
    /// side. `data/gen.py` checks that no family is on both sides, so neither draw changes the
    /// other's pool: the two are independent whichever side came first, and their chances multiply.
    pub fn goal(&self, item_level: u32, goal: &Goal) -> Result<GoalView, String> {
        let open = self.open(item_level)?;
        let prefix = self.position(&open, Side::Prefix, &goal.prefix)?;
        let suffix = self.position(&open, Side::Suffix, &goal.suffix)?;

        let prefixes = prefix.groups.iter().enumerate();
        let suffixes = suffix.groups.iter().enumerate();
        let either = prefixes
            .map(|(at, &weight)| (Some(at), None, weight))
            .chain(suffixes.map(|(at, &weight)| (None, Some(at), weight)))
            .collect();
        let mut both = Vec::new();
        for (p, p_weight) in prefix.accepted() {
            for (s, s_weight) in suffix.accepted() {
                both.push((p, s, p_weight * s_weight));
            }
        }
        Ok(GoalView {
            transmutation: step(either, weight(&open))?,
            augmentation: step(both, prefix.side * suffix.side)?,
        })
    }

    /// The modifiers an item of this level can roll.
    fn open(&self, item_level: u32) -> Result<Vec<&Mod>, String> {
        if !(1..=100).contains(&item_level) {
            return Err("Item level must be a whole number from 1 to 100.".into());
        }
        Ok(self.mods.iter().filter(|m| m.level <= item_level).collect())
    }

    /// Weighs a position's groups. A modifier that fits two groups counts in the first, so the
    /// groups never share one.
    fn position(&self, open: &[&Mod], side: Side, groups: &[Group]) -> Result<Position, String> {
        for want in groups.iter().flatten() {
            let known = |m: &Mod| m.side == side && m.label == want.label;
            if !self.mods.iter().any(known) {
                return Err(format!("{:?} is not a {side:?} here", want.label));
            }
        }
        let mut position = Position {
            side: 0,
            groups: vec![0; groups.len()],
        };
        for m in open.iter().filter(|m| m.side == side) {
            position.side += m.weight;
            let fits = |w: &Want| w.label == m.label && w.min_level <= m.level;
            if let Some(at) = groups.iter().position(|group| group.iter().any(fits)) {
                position.groups[at] += m.weight;
            }
        }
        Ok(position)
    }
}

fn step(
    mut rows: Vec<(Option<usize>, Option<usize>, u64)>,
    total: u64,
) -> Result<StepView, String> {
    rows.sort_by_key(|&(_, _, weight)| std::cmp::Reverse(weight));
    Ok(StepView {
        chance: chance(rows.iter().map(|&(_, _, weight)| weight).sum(), total)?,
        rows: rows
            .into_iter()
            .map(|(prefix, suffix, weight)| {
                Ok(RowView {
                    prefix,
                    suffix,
                    chance: chance(weight, total)?,
                })
            })
            .collect::<Result<_, String>>()?,
    })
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
