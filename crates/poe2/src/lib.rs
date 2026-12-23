//! Path of Exile 2, one roll at a time: what an Orb of Transmutation can add to a white pair of
//! energy shield boots, and how likely each modifier is.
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
        if !(1..=100).contains(&item_level) {
            return Err("Item level must be a whole number from 1 to 100.".into());
        }
        let open: Vec<&Mod> = self.mods.iter().filter(|m| m.level <= item_level).collect();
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
