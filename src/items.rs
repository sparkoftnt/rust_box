use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ItemCat {
    Sword,
    Axe,
    Hammer,
    Spear,
    Bow,
    Helmet,
    Armor,
    Boots,
    Amulet,
    Ring,
    Special,
    Food,
    Material,
    Resource,
    Book,
}

pub const ALL_CATS: [ItemCat; 15] = [
    ItemCat::Sword,
    ItemCat::Axe,
    ItemCat::Hammer,
    ItemCat::Spear,
    ItemCat::Bow,
    ItemCat::Helmet,
    ItemCat::Armor,
    ItemCat::Boots,
    ItemCat::Amulet,
    ItemCat::Ring,
    ItemCat::Special,
    ItemCat::Food,
    ItemCat::Material,
    ItemCat::Resource,
    ItemCat::Book,
];

impl ItemCat {
    pub fn label(self) -> &'static str {
        match self {
            ItemCat::Sword => "SWORDS",
            ItemCat::Axe => "AXES",
            ItemCat::Hammer => "HAMMERS",
            ItemCat::Spear => "SPEARS",
            ItemCat::Bow => "BOWS",
            ItemCat::Helmet => "HELMETS",
            ItemCat::Armor => "ARMOR",
            ItemCat::Boots => "BOOTS",
            ItemCat::Amulet => "AMULETS",
            ItemCat::Ring => "RINGS",
            ItemCat::Special => "SPECIAL",
            ItemCat::Food => "FOOD",
            ItemCat::Material => "MATERIALS",
            ItemCat::Resource => "RESOURCES",
            ItemCat::Book => "BOOKS",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Item {
    pub name: String,
    pub cat: ItemCat,
    pub tier: &'static str,
    pub damage: f32,
    pub range_bonus: f32,
    pub armor: f32,
    pub food: f32,
}

impl Item {
    /// Weapons, armor, helmets, boots, and jewelry that a creature can carry.
    pub fn is_gear(&self) -> bool {
        matches!(
            self.cat,
            ItemCat::Sword
                | ItemCat::Axe
                | ItemCat::Hammer
                | ItemCat::Spear
                | ItemCat::Bow
                | ItemCat::Helmet
                | ItemCat::Armor
                | ItemCat::Boots
                | ItemCat::Amulet
                | ItemCat::Ring
                | ItemCat::Special
        )
    }

    pub fn is_weapon(&self) -> bool {
        matches!(
            self.cat,
            ItemCat::Sword
                | ItemCat::Axe
                | ItemCat::Hammer
                | ItemCat::Spear
                | ItemCat::Bow
                | ItemCat::Special
        )
    }

    pub fn value(&self) -> f32 {
        if self.food > 0.0 {
            self.food
        } else {
            self.damage * 10.0 + self.armor * 10.0
        }
    }

    pub fn desc(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        if self.cat == ItemCat::Special {
            parts.push(String::from("SPECIAL WEAPON"));
        } else if !self.tier.is_empty() {
            parts.push(format!("{} TIER", self.tier));
        }
        if self.damage > 0.0 {
            parts.push(format!("DAMAGE +{:.0}", self.damage));
        }
        if self.range_bonus > 0.0 {
            parts.push(format!("RANGE +{:.0}", self.range_bonus));
        }
        if self.armor > 0.0 {
            parts.push(format!("ARMOR +{:.0}", self.armor));
        }
        if self.food > 0.0 {
            parts.push(format!("FOOD +{:.0}", self.food));
        }
        if self.cat == ItemCat::Book {
            parts.push(String::from("CITY KNOWLEDGE"));
        }
        if self.cat == ItemCat::Material || self.cat == ItemCat::Resource {
            parts.push(String::from("CRAFTING RESOURCE"));
        }
        parts.join(" - ")
    }
}

struct Builder {
    v: Vec<Item>,
}

impl Builder {
    fn push(&mut self, name: &str, cat: ItemCat, tier: &'static str, damage: f32, range_bonus: f32, armor: f32, food: f32) {
        self.v.push(Item {
            name: name.to_string(),
            cat,
            tier,
            damage,
            range_bonus,
            armor,
            food,
        });
    }
    fn gear_tiers(&mut self, cat: ItemCat, noun: &str, tiers: &[(&'static str, f32, f32)], dmg_per: f32, armor_per: f32) {
        for &(tier, damage, range) in tiers {
            let name = format!("{} {}", tier, noun);
            self.push(&name, cat, tier, damage * dmg_per, range, damage * armor_per, 0.0);
        }
    }
}

fn tier_list() -> Vec<(&'static str, f32, f32)> {
    vec![
        ("WOOD", 1.0, 0.0),
        ("STONE", 2.0, 0.0),
        ("COPPER", 3.0, 0.0),
        ("BRONZE", 4.0, 0.0),
        ("SILVER", 5.0, 0.0),
        ("IRON", 6.0, 0.0),
        ("STEEL", 7.0, 0.0),
        ("MYTHRIL", 8.0, 1.0),
        ("ADAMANTINE", 10.0, 1.0),
    ]
}

fn bow_tiers() -> Vec<(&'static str, f32, f32)> {
    vec![
        ("WOOD", 1.0, 1.0),
        ("COPPER", 3.0, 2.0),
        ("BRONZE", 4.0, 3.0),
        ("SILVER", 5.0, 4.0),
        ("IRON", 6.0, 5.0),
        ("STEEL", 7.0, 6.0),
        ("MYTHRIL", 8.0, 7.0),
        ("ADAMANTINE", 10.0, 8.0),
    ]
}

fn armor_tiers() -> Vec<(&'static str, f32, f32)> {
    vec![
        ("LEATHER", 1.0, 0.0),
        ("COPPER", 2.0, 0.0),
        ("BRONZE", 3.0, 0.0),
        ("SILVER", 4.0, 0.0),
        ("IRON", 5.0, 0.0),
        ("STEEL", 6.0, 0.0),
        ("MYTHRIL", 7.0, 0.0),
        ("ADAMANTINE", 8.0, 0.0),
    ]
}

fn jewelry_tiers() -> Vec<(&'static str, f32, f32)> {
    vec![
        ("BONE", 1.0, 0.0),
        ("COPPER", 2.0, 0.0),
        ("BRONZE", 3.0, 0.0),
        ("SILVER", 4.0, 0.0),
        ("IRON", 5.0, 0.0),
        ("STEEL", 6.0, 0.0),
        ("MYTHRIL", 7.0, 0.0),
        ("ADAMANTINE", 8.0, 0.0),
    ]
}

fn build() -> Vec<Item> {
    let mut b = Builder { v: Vec::with_capacity(160) };
    let melee = tier_list();
    b.gear_tiers(ItemCat::Sword, "SWORD", &melee, 1.0, 0.0);
    b.gear_tiers(ItemCat::Axe, "AXE", &melee, 1.0, 0.0);
    b.gear_tiers(ItemCat::Hammer, "HAMMER", &melee, 1.1, 0.0);
    b.gear_tiers(ItemCat::Spear, "SPEAR", &melee, 0.9, 0.0);
    b.gear_tiers(ItemCat::Bow, "BOW", &bow_tiers(), 0.9, 0.0);
    for &(tier, val, _) in armor_tiers().iter() {
        b.push(&format!("{} HELMET", tier), ItemCat::Helmet, tier, 0.0, 0.0, val * 0.6, 0.0);
    }
    for &(tier, val, _) in armor_tiers().iter() {
        b.push(&format!("{} ARMOR", tier), ItemCat::Armor, tier, 0.0, 0.0, val, 0.0);
    }
    for &(tier, val, _) in armor_tiers().iter() {
        b.push(&format!("{} BOOTS", tier), ItemCat::Boots, tier, 0.0, 0.0, val * 0.5, 0.0);
    }
    for &(tier, val, _) in jewelry_tiers().iter() {
        b.push(&format!("{} AMULET", tier), ItemCat::Amulet, tier, 0.0, 0.0, val * 0.4, 0.0);
    }
    for &(tier, val, _) in jewelry_tiers().iter() {
        b.push(&format!("{} RING", tier), ItemCat::Ring, tier, 0.0, 0.0, val * 0.4, 0.0);
    }
    // Special weapons (11).
    for &(name, damage, range) in [
        ("STICK STAFF", 3.0, 0.0),
        ("FLAME SWORD", 8.0, 0.0),
        ("FLAME HAMMER", 8.0, 0.0),
        ("ICE HAMMER", 8.0, 0.0),
        ("PLAGUE DOCTOR STAFF", 6.0, 2.0),
        ("WHITE STAFF", 6.0, 3.0),
        ("DRUID STAFF", 5.0, 3.0),
        ("EVIL STAFF", 6.0, 3.0),
        ("NECROMANCER STAFF", 6.0, 3.0),
        ("ALIEN BLASTER", 8.0, 4.0),
        ("SHOTGUN", 9.0, 3.0),
    ]
    .iter()
    {
        b.push(name, ItemCat::Special, "", damage, range, 0.0, 0.0);
    }
    // Foods: 7 special civ foods + 20 normal foods = 27.
    for &(name, food) in [
        ("PIE", 70.0),
        ("CIDER", 55.0),
        ("JAM", 80.0),
        ("SUSHI", 70.0),
        ("ALE", 45.0),
        ("BURGER", 75.0),
        ("TEA", 40.0),
        ("BANANA", 50.0),
        ("CANDY", 30.0),
        ("CELESTIAL AVOCADO", 90.0),
        ("COCONUT", 55.0),
        ("CRYSTAL SALT", 25.0),
        ("DESERT BERRY", 35.0),
        ("EVIL BEET", 35.0),
        ("LEMON", 25.0),
        ("PEPPER", 20.0),
        ("PINE CONE", 20.0),
        ("SNOW CUCUMBER", 40.0),
        ("MUSHROOM", 30.0),
        ("HERB", 15.0),
        ("FISH", 50.0),
        ("MEAT", 65.0),
        ("HONEY", 45.0),
        ("BERRY", 25.0),
        ("WORM", 15.0),
        ("BREAD", 60.0),
        ("WHEAT", 40.0),
    ]
    .iter()
    {
        b.push(name, ItemCat::Food, "", 0.0, 0.0, 0.0, food);
    }
    // Material foods (8).
    for &(name, val) in [
        ("WOOD", 2.0),
        ("BONE", 2.0),
        ("GEMS", 4.0),
        ("STONE", 2.0),
        ("COMMON METAL", 4.0),
        ("SILVER", 5.0),
        ("MYTHRIL", 7.0),
        ("ADAMANTINE", 9.0),
    ]
    .iter()
    {
        b.push(name, ItemCat::Material, "", 0.0, 0.0, 0.0, val);
    }
    // Non-food resources.
    for &(name, val) in [
        ("FERTILIZER", 2.0),
        ("LEATHER", 2.0),
        ("DRAGON SCALES", 8.0),
        ("GOLD", 6.0),
        ("MONEY", 3.0),
    ]
    .iter()
    {
        b.push(name, ItemCat::Resource, "", 0.0, 0.0, 0.0, val);
    }
    // Books (12).
    for &name in [
        "FAMILY TALES",
        "ROMANCE",
        "FRIENDSHIP",
        "ROYAL SECRETS",
        "FABLE",
        "WAR MANUAL",
        "ECONOMICS",
        "GOVERNANCE",
        "DIPLOMACY",
        "MATHEMATICS",
        "BIOLOGY",
        "HISTORY",
    ]
    .iter()
    {
        b.push(name, ItemCat::Book, "", 0.0, 0.0, 0.0, 5.0);
    }
    // New biome and weather content: special weapons, foods and resources.
    for &(name, damage) in [("CANDY CANE", 7.0), ("LEMON BLADE", 9.0)].iter() {
        b.push(name, ItemCat::Special, "", damage, 0.0, 0.0, 0.0);
    }
    for &(name, food) in [
        ("MAPLE SYRUP", 70.0),
        ("LEMONADE", 45.0),
        ("GARLIC BREAD", 65.0),
        ("CANDY APPLE", 50.0),
        ("MUSHROOM STEW", 80.0),
        ("FROST BERRY", 40.0),
        ("STAR FRUIT", 95.0),
    ]
    .iter()
    {
        b.push(name, ItemCat::Food, "", 0.0, 0.0, 0.0, food);
    }
    for &(name, val) in [
        ("CRYSTAL SHARD", 6.0),
        ("SINGULARITY DUST", 12.0),
        ("WASTELAND SCRAP", 3.0),
    ]
    .iter()
    {
        b.push(name, ItemCat::Resource, "", 0.0, 0.0, 0.0, val);
    }
    b.v
}

pub fn items() -> &'static [Item] {
    static ITEMS: OnceLock<Vec<Item>> = OnceLock::new();
    ITEMS.get_or_init(build)
}

pub fn items_in_cat(cat: usize) -> Vec<usize> {
    let c = ALL_CATS[cat.min(ALL_CATS.len() - 1)];
    items()
        .iter()
        .enumerate()
        .filter(|(_, it)| it.cat == c)
        .map(|(i, _)| i)
        .collect()
}
