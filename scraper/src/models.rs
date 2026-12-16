use std::collections::BTreeMap;

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

// ── Text normalization ───────────────────────────────────────────────────────

/// The apostrophe the game uses (U+2019 RIGHT SINGLE QUOTATION MARK).
pub const APOSTROPHE: char = '\u{2019}';

/// Rewrite every apostrophe-like character to `APOSTROPHE`.
///
/// Sources — and even a single source — disagree on which apostrophe they use:
/// Limitless emits ASCII `'` in the `card-text-name` span of "Team Rocket's Arbok"
/// but U+2019 in the evolves-from link to "Team Rocket’s Ekans". Names are joined
/// across sources (evolves_from → card name, card name → PokeAPI species, RaenonX
/// pack name → Limitless pack label), so they must be canonicalized before being
/// compared or used as lookup keys. Prose gets the same treatment so that a card
/// named inside another card's effect text matches the card's own name.
pub fn canonicalize_apostrophes(text: &str) -> String {
    text.chars().map(canonical_apostrophe).collect()
}

/// Character-level form of [`canonicalize_apostrophes`], for callers already
/// walking a string character by character.
pub fn canonical_apostrophe(c: char) -> char {
    match c {
        '\'' | '`' | '\u{00B4}' | '\u{02BC}' | '\u{2018}' | '\u{2032}' => APOSTROPHE,
        other => other,
    }
}

// ── Set metadata ──────────────────────────────────────────────────────────────

/// Availability window for a set — null for promo sets.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Availability {
    /// YYYY-MM-DD date the set became available
    pub start: String,
    /// YYYY-MM-DD date the set stopped being available, if known
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub end: Option<String>,
}

/// One entry in data/sets.json
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetSummary {
    pub code: String,
    pub name: String,
    pub series: String,
    /// Null for promo sets, which have no fixed availability window
    pub availability: Option<Availability>,
    pub is_promo: bool,
    pub card_count: Option<u32>,
    /// Subtitle of each pack in this set (e.g. "Charizard", "Mewtwo")
    #[serde(default)]
    pub packs: Vec<String>,
}

// ── Abstract cards and card versions ─────────────────────────────────────────

/// Abstract card file — data/cards/{ID:05}.json
///
/// An abstract card represents the game content shared by all art/rarity
/// variants of the same card (same name and mechanics). Version-specific
/// data (rarity, illustrator, packs) lives in CardVersion.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AbstractCard {
    pub id: u32,
    pub name: String,
    /// "pokemon" or "trainer"
    pub card_type: String,
    /// National Pokédex number (null for trainers and unknown Pokémon)
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub natdex_number: Option<u32>,

    // Pokemon fields (null for trainers)
    /// One entry for most Pokémon; dual-type Pokémon (e.g. "Water/Darkness" on
    /// Limitless) list both. Empty for trainers.
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub element: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stage: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hp: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retreat_cost: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weakness: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flavor: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_ex: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_mega: Option<bool>,
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub variants: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ability: Option<Ability>,
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub attacks: Vec<Attack>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub evolves_from: Option<String>,

    // Trainer fields (null for pokemon)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trainer_kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trainer_effect: Option<String>,

    /// All known versions of this abstract card
    pub versions: Vec<VersionRef>,
}

/// Reference to one specific card version
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct VersionRef {
    pub set: String,
    pub number: i32,
}

/// Card version file — data/card_versions/{SET}/{NUM}.json, named by [`number_key`]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CardVersion {
    pub set: String,
    /// Collector number as RaenonX lists it. Unnumbered special cards (e.g. in SP1)
    /// carry negative numbers.
    pub number: i32,
    /// 0-based position of this version within its set, in [`number_order`].
    pub index: u32,
    /// References the abstract card by its sequential ID
    pub card_id: u32,
    pub rarity: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub illustrator: Option<String>,
    /// True when this version is from a promo set (P-A, P-B, …) and carries a promo stamp
    #[serde(default)]
    pub is_promo: bool,
    /// True when this version has a foil/mirror finish (mirrorType "normalMirror" in RaenonX)
    #[serde(default)]
    pub is_foil: bool,
    /// True when an identical version (same rarity, illustrator, promo status, foil status) was released earlier
    #[serde(default)]
    pub is_reprint: bool,
    /// True when this version can be offered in a trade. False for IM/UR cards and all promo versions.
    #[serde(default = "default_tradable")]
    pub is_tradable: bool,
    /// Pack subtitles this version can be obtained from
    pub packs: Vec<String>,
    /// How this version is obtained (e.g. "Pack", "Shop", "Mission")
    pub source: String,
    /// Other versions with the same rarity, illustrator, and promo status (same physical card)
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub duplicates: Vec<VersionRef>,
}

fn default_tradable() -> bool {
    true
}

/// Sort key that puts a set's card numbers in index order: negative numbers
/// first in reverse (-1, -2, -3, …), then the positive numbers ascending.
pub fn number_order(number: i32) -> (bool, u32) {
    (number >= 0, number.unsigned_abs())
}

/// Zero-padded card number for file names and pull-rate keys: "007", "-001".
///
/// Padding the magnitude rather than the signed value keeps negatives the same
/// width as positives, and makes the keys sort lexically in [`number_order`].
pub fn number_key(number: i32) -> String {
    if number < 0 {
        format!("-{:03}", number.unsigned_abs())
    } else {
        format!("{number:03}")
    }
}

// ── Card content from Limitless scraping ─────────────────────────────────────

/// Game content scraped from a Limitless card page.
/// Not serialized to disk directly — used to build AbstractCard.
#[derive(Debug, Clone)]
pub struct LimitlessCardData {
    pub name: String,
    pub card_type: String,

    pub element: Vec<String>,
    pub stage: Option<String>,
    pub hp: Option<u32>,
    pub retreat_cost: Option<u32>,
    pub weakness: Option<String>,
    pub flavor: Option<String>,
    pub is_ex: bool,
    pub is_mega: bool,
    pub ability: Option<Ability>,
    pub attacks: Vec<Attack>,
    pub evolves_from: Option<String>,

    pub trainer_kind: Option<String>,
    pub trainer_effect: Option<String>,

    /// Version-specific (moves to CardVersion)
    pub illustrator: Option<String>,
    /// Card source label scraped from Limitless (e.g. "Pack", "Mission"). None if absent.
    pub card_source: Option<String>,
}

// ── Shared card sub-types ─────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Attack {
    pub name: String,
    pub cost: Vec<String>,
    pub damage: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub damage_suffix: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effect: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ability {
    pub name: String,
    pub effect: String,
}

// ── Reference data ────────────────────────────────────────────────────────────

/// data/base_pokemon.json — one entry per national dex number
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BasePokemon {
    pub name: String,
    pub natdex_number: u32,
}

/// One entry in data/elements.json
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ElementInfo {
    /// Single-letter energy symbol (e.g. "G" for Grass, "R" for Fire).
    /// Null for Dragon, which has no dedicated energy type in PTCGP.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub symbol: Option<String>,
    pub name: String,
}

/// data/rarities.json
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RarityInfo {
    pub code: String,
    pub name: String,
    pub group: String,
    pub group_symbol_count: u8,
    pub craft_cost: Option<u32>,
    /// Shinedust for a duplicate pull. 0 when RaenonX gives none (e.g. AN, which
    /// is untradable and presumably yields no dust).
    pub dupe_dust: u32,
}

/// One entry in data/card_sources.json
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CardSource {
    pub code: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// One entry in data/pack_variant_names.json
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackVariantName {
    pub code: String,
    pub name: String,
}

// ── RaenonX global-master parsed data ────────────────────────────────────────

/// One entry from global-master cardEntryMap, with all fields we care about.
#[derive(Debug, Clone)]
pub struct CardEntry {
    pub card_id: String,
    pub card_type: String,
    /// Rarity code from RaenonX (e.g. "C", "AR", "UR"). Empty for promos without code.
    pub rarity: String,
    /// True when mirrorType == "normalMirror" (foil/mirror finish variant)
    pub is_foil: bool,
    /// True when this card can be offered in a trade (isTradable from RaenonX)
    pub is_tradable: bool,
    /// All (expansion_id, card_number) pairs for this entry (may span multiple sets)
    pub collection_nums: Vec<(String, i32)>,
    /// All variant card IDs that share the same abstract card (play.cardIds)
    pub card_ids_group: Vec<String>,
    /// Pack IDs this card can be obtained from (source.pack)
    pub source_packs: Vec<String>,
    /// Card source derived from RaenonX promotion/source fields
    pub card_source: Option<String>,
}

// ── Pull rate data ────────────────────────────────────────────────────────────

/// Pull rate as a fraction, preserving the source representation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rate {
    #[serde(with = "rust_decimal::serde::arbitrary_precision")]
    pub numerator: Decimal,
    #[serde(with = "rust_decimal::serde::arbitrary_precision")]
    pub denominator: Decimal,
}

/// data/pull_rates/{SET}/{SUBTITLE}.json
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackPullRates {
    pub set: String,
    pub subtitle: String,
    pub variants: PackVariants,
}

/// Maps variant name (e.g. "normal", "rare", "plus1") to its rates.
/// Only variants that exist for this pack appear as keys.
///
/// These three are BTreeMaps rather than HashMaps so the JSON they serialize into
/// has a stable key order. HashMap iteration is randomized per process, which made
/// every pull rate file differ on every run even when nothing had changed.
pub type PackVariants = BTreeMap<String, PackVariantRates>;

/// Rarity code -> foil/normal sub-rates, for a single slot.
pub type SlotRarityRates = BTreeMap<String, RaritySlotRates>;

/// Card key -> one Rate per slot (null = cannot appear in that slot).
pub type CardRates = BTreeMap<String, Vec<Option<Rate>>>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackVariantRates {
    pub rate: Rate,
    pub slot_count: u32,
    /// Per-slot rarity breakdown: each element maps rarity code -> foil/normal sub-rates
    pub rarity_rates_by_slot: Vec<SlotRarityRates>,
    /// Per-card pull rates: card key -> one Rate per slot (null = cannot appear)
    pub card_rates: CardRates,
}

/// Rarity pull rate split by foil vs non-foil finish.
///
/// For most rarities in most sets only `normal` is present. A rarity where all
/// cards have a foil finish (e.g. C and U in A4b) carries only `foil`. A rarity
/// with a mix of foil and non-foil cards (e.g. R in A4b) carries both.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RaritySlotRates {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub normal: Option<Rate>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub foil: Option<Rate>,
}


#[cfg(test)]
mod tests {
    use super::{number_key, number_order};

    #[test]
    fn negative_numbers_come_first_in_reverse() {
        let mut nums = vec![2, -3, 1, -1, 27, -2];
        nums.sort_by_key(|&n| number_order(n));
        assert_eq!(nums, vec![-1, -2, -3, 1, 2, 27]);
    }

    #[test]
    fn keys_sort_lexically_in_number_order() {
        let nums = [-1, -2, -3, 1, 2, 27];
        let keys: Vec<String> = nums.iter().map(|&n| number_key(n)).collect();
        assert_eq!(keys, ["-001", "-002", "-003", "001", "002", "027"]);
        let mut sorted = keys.clone();
        sorted.sort();
        assert_eq!(sorted, keys);
    }
}
