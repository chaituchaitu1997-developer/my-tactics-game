//! Item catalogue: weapons, staves and consumables (all original names).

use serde::{Deserialize, Serialize};

use super::unit::{Element, Slay, Weapon, WeaponKind};

pub const MAX_ITEMS: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ItemId {
    IronSword,
    SteelSword,
    SilverSword,
    KeenSword,
    Oathblade,
    IronLance,
    SteelLance,
    SilverLance,
    Javelin,
    IronAxe,
    SteelAxe,
    SilverAxe,
    HandAxe,
    Cleaver,
    ShortBow,
    SteelBow,
    Longbow,
    Ember,
    Blaze,
    Inferno,
    Spark,
    Thunderbolt,
    Stormcall,
    Gloom,
    Umbra,
    Mend,
    Renew,
    Vulnerary,
    Elixir,
    MasterSeal,
    DoorKey,
    ChestKey,
    // Slayer weapons (shop): triple might against one kind of foe.
    Armorslayer,
    Hammer,
    Horseslayer,
    WingSpear,
    Gale,
    Lumen,
    WyvernBow,
    // Stat boosters (shop): one use, a permanent stat gain.
    SeraphRobe,
    PowerRing,
    SecretBook,
    Speedwing,
    GoddessIcon,
    Dragonshield,
    Talisman,
    // Legendary heroes' own weapons: never break, can't be sold or given away.
    Gauntlets,
    DragonHeart,
    Ballista,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ItemKind {
    /// Weapons and staves (staves have kind `Staff`; their might is the heal bonus).
    Weapon(Weapon),
    /// Restores HP (99 = full).
    Heal(i32),
    /// Promotes a unit of level 10 or higher.
    Seal,
    Key(KeyKind),
    /// Permanently raises one stat (index into `Stats::to_array`: 0 HP, 1 Str/Mag,
    /// 2 Skl, 3 Spd, 4 Lck, 5 Def, 6 Res) by this much, up to its cap.
    Boost(usize, i32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyKind {
    Door,
    Chest,
}

/// Forge levels a weapon can take; each adds +1 Mt, +5 Hit, +3 Crit.
pub const MAX_FORGE: u8 = 5;

#[derive(Clone, Debug)]
pub struct ItemInfo {
    pub name: &'static str,
    pub uses: i32,
    pub price: i32,
    pub kind: ItemKind,
}

const fn w(name: &'static str, kind: WeaponKind, might: i32, hit: i32, crit: i32, min_range: i32, max_range: i32) -> Weapon {
    Weapon { name, kind, element: Element::None, might, hit, crit, min_range, max_range, slay: Slay::None }
}

/// A slayer weapon: `w` with triple might against `slay`.
const fn slayer(mut wp: Weapon, slay: Slay) -> Weapon {
    wp.slay = slay;
    wp
}

/// A tome of the given element (range 1-2).
const fn t(name: &'static str, element: Element, might: i32, hit: i32, crit: i32) -> Weapon {
    Weapon { name, kind: WeaponKind::Magic, element, might, hit, crit, min_range: 1, max_range: 2, slay: Slay::None }
}

impl ItemId {
    pub fn info(self) -> ItemInfo {
        use ItemId::*;
        use WeaponKind::*;
        let (name, uses, price, kind) = match self {
            IronSword => ("Iron Sword", 25, 460, ItemKind::Weapon(w("Iron Sword", Sword, 5, 90, 0, 1, 1))),
            SteelSword => ("Steel Sword", 20, 600, ItemKind::Weapon(w("Steel Sword", Sword, 8, 75, 0, 1, 1))),
            SilverSword => ("Silver Sword", 15, 1500, ItemKind::Weapon(w("Silver Sword", Sword, 13, 80, 0, 1, 1))),
            KeenSword => ("Keen Sword", 15, 1300, ItemKind::Weapon(w("Keen Sword", Sword, 4, 80, 25, 1, 1))),
            Oathblade => ("Oathblade", 30, 0, ItemKind::Weapon(w("Oathblade", Sword, 6, 95, 10, 1, 1))),
            IronLance => ("Iron Lance", 25, 360, ItemKind::Weapon(w("Iron Lance", Lance, 7, 80, 0, 1, 1))),
            SteelLance => ("Steel Lance", 20, 480, ItemKind::Weapon(w("Steel Lance", Lance, 10, 70, 0, 1, 1))),
            SilverLance => ("Silver Lance", 15, 1200, ItemKind::Weapon(w("Silver Lance", Lance, 14, 75, 0, 1, 1))),
            Javelin => ("Javelin", 15, 400, ItemKind::Weapon(w("Javelin", Lance, 6, 65, 0, 1, 2))),
            IronAxe => ("Iron Axe", 25, 270, ItemKind::Weapon(w("Iron Axe", Axe, 8, 75, 0, 1, 1))),
            SteelAxe => ("Steel Axe", 20, 360, ItemKind::Weapon(w("Steel Axe", Axe, 11, 65, 0, 1, 1))),
            SilverAxe => ("Silver Axe", 15, 1000, ItemKind::Weapon(w("Silver Axe", Axe, 15, 70, 0, 1, 1))),
            HandAxe => ("Hand Axe", 15, 300, ItemKind::Weapon(w("Hand Axe", Axe, 7, 60, 0, 1, 2))),
            Cleaver => ("Cleaver", 20, 0, ItemKind::Weapon(w("Cleaver", Axe, 11, 75, 10, 1, 1))),
            ShortBow => ("Short Bow", 25, 400, ItemKind::Weapon(w("Short Bow", Bow, 6, 85, 0, 2, 2))),
            SteelBow => ("Steel Bow", 20, 560, ItemKind::Weapon(w("Steel Bow", Bow, 9, 75, 0, 2, 2))),
            Longbow => ("Longbow", 15, 900, ItemKind::Weapon(w("Longbow", Bow, 7, 65, 0, 2, 3))),
            Ember => ("Ember", 15, 500, ItemKind::Weapon(t("Ember", Element::Fire, 5, 90, 0))),
            Blaze => ("Blaze", 15, 800, ItemKind::Weapon(t("Blaze", Element::Fire, 8, 80, 5))),
            Inferno => ("Inferno", 12, 1800, ItemKind::Weapon(t("Inferno", Element::Fire, 13, 70, 10))),
            Spark => ("Spark", 15, 500, ItemKind::Weapon(t("Spark", Element::Thunder, 4, 80, 15))),
            Thunderbolt => ("Thunderbolt", 15, 850, ItemKind::Weapon(t("Thunderbolt", Element::Thunder, 7, 70, 25))),
            Stormcall => ("Stormcall", 12, 1800, ItemKind::Weapon(t("Stormcall", Element::Thunder, 11, 65, 35))),
            Gloom => ("Gloom", 15, 0, ItemKind::Weapon(t("Gloom", Element::Dark, 6, 80, 5))),
            Umbra => ("Umbra", 12, 0, ItemKind::Weapon(t("Umbra", Element::Dark, 14, 85, 10))),
            Mend => ("Mend Staff", 15, 600, ItemKind::Weapon(w("Mend Staff", Staff, 10, 100, 0, 1, 1))),
            Renew => ("Renew Staff", 15, 1200, ItemKind::Weapon(w("Renew Staff", Staff, 20, 100, 0, 1, 1))),
            Vulnerary => ("Vulnerary", 3, 300, ItemKind::Heal(10)),
            Elixir => ("Elixir", 1, 900, ItemKind::Heal(99)),
            MasterSeal => ("Master Seal", 1, 2500, ItemKind::Seal),
            DoorKey => ("Door Key", 1, 300, ItemKind::Key(KeyKind::Door)),
            ChestKey => ("Chest Key", 1, 400, ItemKind::Key(KeyKind::Chest)),
            Armorslayer => ("Armorslayer", 18, 1200, ItemKind::Weapon(slayer(w("Armorslayer", Sword, 8, 80, 0, 1, 1), Slay::Armour))),
            Hammer => ("Hammer", 18, 1000, ItemKind::Weapon(slayer(w("Hammer", Axe, 10, 55, 0, 1, 1), Slay::Armour))),
            Horseslayer => ("Horseslayer", 16, 1300, ItemKind::Weapon(slayer(w("Horseslayer", Lance, 7, 70, 0, 1, 1), Slay::Horse))),
            WingSpear => ("Wing Spear", 15, 1800, ItemKind::Weapon(slayer(w("Wing Spear", Lance, 9, 75, 0, 1, 1), Slay::HorseWing))),
            Gale => ("Gale", 15, 1200, ItemKind::Weapon(slayer(t("Gale", Element::Wind, 6, 85, 10), Slay::Wing))),
            Lumen => ("Lumen", 15, 1400, ItemKind::Weapon(slayer(t("Lumen", Element::Light, 6, 85, 5), Slay::Dark))),
            WyvernBow => ("Wyvern Bow", 15, 1600, ItemKind::Weapon(slayer(w("Wyvern Bow", Bow, 8, 70, 0, 2, 2), Slay::Wing))),
            SeraphRobe => ("Seraph Robe", 1, 2500, ItemKind::Boost(0, 5)),
            PowerRing => ("Power Ring", 1, 3500, ItemKind::Boost(1, 2)),
            SecretBook => ("Secret Book", 1, 3000, ItemKind::Boost(2, 2)),
            Speedwing => ("Speedwing", 1, 3500, ItemKind::Boost(3, 2)),
            GoddessIcon => ("Goddess Icon", 1, 2500, ItemKind::Boost(4, 2)),
            Dragonshield => ("Dragonshield", 1, 3000, ItemKind::Boost(5, 2)),
            Talisman => ("Talisman", 1, 3000, ItemKind::Boost(6, 2)),
            Gauntlets => ("Gauntlets", 99, 0, ItemKind::Weapon(w("Gauntlets", Fist, 4, 90, 10, 1, 1))),
            DragonHeart => ("Dragon Heart", 99, 0, ItemKind::Weapon(w("Dragon Heart", Dragon, 6, 85, 0, 1, 1))),
            Ballista => ("Ballista", 99, 0, ItemKind::Weapon(w("Ballista", Siege, 9, 75, 0, 3, 6))),
        };
        ItemInfo { name, uses, price, kind }
    }

    pub fn name(self) -> &'static str {
        self.info().name
    }

    pub fn weapon(self) -> Option<Weapon> {
        match self.info().kind {
            ItemKind::Weapon(w) => Some(w),
            _ => None,
        }
    }

    pub fn description(self) -> String {
        match self.info().kind {
            ItemKind::Weapon(w) if w.kind == WeaponKind::Staff => format!("Heals Mag+{} HP. Rng {}", w.might, w.range_label()),
            ItemKind::Weapon(w) => {
                let kind = if w.element != Element::None { format!("{} tome", w.element.name()) } else { w.kind.name().to_string() };
                let rank = super::unit::RANK_NAMES[rank_needed(self)];
                let slay = match (w.slay, w.kind) {
                    (Slay::None, _) => String::new(),
                    (Slay::Wing, WeaponKind::Bow) => " x4 vs fliers.".to_string(),
                    (s, _) => format!(" x3 vs {}.", s.label()),
                };
                if self.unbreakable() {
                    let extra = match w.kind {
                        WeaponKind::Dragon => " Dragon form: breath Mt 9, Rng 1-2.",
                        WeaponKind::Siege => " x2 vs armour. Never shoots twice.",
                        _ => "",
                    };
                    return format!("{} Mt {} Hit {} Crt {} Rng {}. Never breaks; +1 Mt every 4 levels.{}", kind, w.might, w.hit, w.crit, w.range_label(), extra);
                }
                format!("{} (Rank {}) Mt {} Hit {} Crt {} Rng {}{}", kind, rank, w.might, w.hit, w.crit, w.range_label(), slay)
            }
            ItemKind::Heal(99) => "Fully restores HP.".into(),
            ItemKind::Heal(n) => format!("Restores {} HP.", n),
            ItemKind::Seal => "Promotes a unit of Lv 10+.".into(),
            ItemKind::Key(KeyKind::Door) => "Opens one locked door.".into(),
            ItemKind::Key(KeyKind::Chest) => "Opens one treasure chest.".into(),
            ItemKind::Boost(stat, n) => {
                let names = ["max HP", "Str/Mag", "Skill", "Speed", "Luck", "Defence", "Resistance"];
                format!("Permanently raises {} by {}.", names[stat.min(6)], n)
            }
        }
    }
}

/// Korrath's attack while in dragon form (replaces the Dragon Heart's claws).
pub const DRAGON_BREATH: Weapon = w("Dragon Breath", WeaponKind::Dragon, 9, 80, 0, 1, 2);

impl ItemId {
    /// Legendary weapons: no wear, and they stay with their hero.
    pub fn unbreakable(self) -> bool {
        matches!(self, ItemId::Gauntlets | ItemId::DragonHeart | ItemId::Ballista)
    }
}

/// Weapon rank a player unit needs (0 = E, 2 = C): the silver tier and the strongest tomes,
/// bows and staves need rank C.
pub fn rank_needed(id: ItemId) -> usize {
    use ItemId::*;
    match id {
        SilverSword | SilverLance | SilverAxe | Longbow | KeenSword | Inferno | Stormcall | Renew | WingSpear | Lumen | WyvernBow => 2,
        Armorslayer | Hammer | Horseslayer | Gale => 1,
        _ => 0,
    }
}

/// What the shop charges. Master Seals cost far more to buy than they sell for,
/// so seals found in villages can't be turned into a fortune.
pub fn shop_price(id: ItemId) -> i32 {
    match id {
        ItemId::MasterSeal => 10_000,
        _ => id.info().price,
    }
}

/// What an item sells for: half the shop price, scaled by the uses it has left.
/// Story weapons (price 0, e.g. the Oathblade) can't be sold.
pub fn sell_price(it: &Item) -> i32 {
    let info = it.id.info();
    if info.price == 0 {
        return 0;
    }
    (shop_price(it.id) / 2 * it.uses / info.uses.max(1)).max(1)
}

/// Armory stock, unlocked in tiers as the story goes on (`chapter` is 0-based:
/// the camp before chapter `chapter + 1`). Master Seals are sold once Chapter 15 is cleared.
/// What the shop sells at the camp of `chapter`. The Test build follows the story stock
/// in Chapters 1-4, then sells everything (the last chapter's stock, Master Seals
/// included) from the Chapter 5 camp on.
pub fn shop_for(chapter: usize) -> Vec<ItemId> {
    let full = cfg!(feature = "test-build") && chapter >= TEST_FULL_SHOP_FROM;
    shop_stock(if full { usize::MAX } else { chapter })
}

/// Test build: the camp (0-based chapter) from which the shop sells everything.
pub const TEST_FULL_SHOP_FROM: usize = 4;

/// The story's shop stock for the camp of `chapter` (grows in tiers, never shrinks).
pub fn shop_stock(chapter: usize) -> Vec<ItemId> {
    use ItemId::*;
    let mut v = vec![Vulnerary, IronSword, IronLance, Javelin, IronAxe, HandAxe, ShortBow, Ember, Mend];
    if chapter >= 2 {
        v.extend([Elixir, SteelSword, SteelLance, SteelAxe, SteelBow, Blaze, Spark, DoorKey, ChestKey]);
    }
    if chapter >= 3 {
        v.extend([Armorslayer, Hammer]);
    }
    if chapter >= 5 {
        v.extend([SeraphRobe, GoddessIcon]);
    }
    if chapter >= 8 {
        v.extend([PowerRing, SecretBook, Speedwing, Dragonshield, Talisman]);
    }
    if chapter >= 7 {
        v.extend([SilverSword, SilverLance, SilverAxe, Longbow, Thunderbolt, Renew, Horseslayer]);
    }
    if chapter >= 9 {
        v.push(Gale);
    }
    if chapter >= 11 {
        v.extend([WingSpear, WyvernBow]);
    }
    if chapter >= 15 {
        v.push(Lumen);
    }
    if chapter >= 13 {
        v.extend([KeenSword, Inferno, Stormcall]);
    }
    if chapter >= 15 {
        v.push(MasterSeal);
    }
    v
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    pub id: ItemId,
    pub uses: i32,
    /// Forge level (weapons only).
    #[serde(default)]
    pub forge: u8,
}

impl Item {
    pub fn new(id: ItemId) -> Item {
        Item { id, uses: id.info().uses, forge: 0 }
    }

    pub fn name(&self) -> String {
        if self.forge > 0 {
            format!("{}+{}", self.id.name(), self.forge)
        } else {
            self.id.name().to_string()
        }
    }

    pub fn label(&self) -> String {
        if self.id.unbreakable() {
            return format!("{} (never breaks)", self.name());
        }
        format!("{} {}/{}", self.name(), self.uses, self.id.info().uses)
    }

    /// Weapon stats including forge bonuses.
    pub fn weapon(&self) -> Option<Weapon> {
        let mut w = self.id.weapon()?;
        if w.can_attack() {
            let f = self.forge as i32;
            w.might += f;
            w.hit += 5 * f;
            w.crit += 3 * f;
        }
        Some(w)
    }

    pub fn can_forge(&self) -> bool {
        self.forge < MAX_FORGE && self.id.weapon().is_some_and(|w| w.can_attack())
    }

    /// Gold cost of the next forge level.
    pub fn forge_cost(&self) -> i32 {
        let base = self.id.info().price.max(600);
        base / 2 + 250 * (self.forge as i32 + 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_schools_of_tomes() {
        use crate::logic::unit::Element;
        let shop = shop_for(13);
        for el in [Element::Fire, Element::Thunder] {
            let n = shop.iter().filter(|i| i.weapon().is_some_and(|w| w.element == el)).count();
            assert_eq!(n, 3, "{:?}: three tiers on sale", el);
        }
        assert!(!shop_stock(14).contains(&ItemId::MasterSeal) && shop_stock(15).contains(&ItemId::MasterSeal));
        // The Test build follows the story stock up to Chapter 4, then sells everything.
        assert_eq!(shop_for(3), shop_stock(3));
        assert_eq!(shop_for(TEST_FULL_SHOP_FROM) == shop_stock(usize::MAX), cfg!(feature = "test-build"));
        assert_eq!(shop_price(ItemId::MasterSeal), 10_000);
        assert_eq!(sell_price(&Item::new(ItemId::MasterSeal)), 5_000);
        assert_eq!(sell_price(&Item::new(ItemId::IronSword)), 230);
        assert_eq!(sell_price(&Item::new(ItemId::Oathblade)), 0);
        assert_eq!(shop_price(ItemId::IronSword), ItemId::IronSword.info().price);
        assert!(ItemId::Spark.description().starts_with("Thunder tome (Rank E)"));
        assert!(ItemId::Javelin.description().starts_with("Lance (Rank E)"));
        let thunder = ItemId::Stormcall.weapon().unwrap();
        let fire = ItemId::Inferno.weapon().unwrap();
        assert!(thunder.crit > fire.crit && fire.hit > thunder.hit);
    }
}
