//! Creature traits from WorldBox. Every trait changes the simulation.

use crate::world::Weather;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TraitCat {
    Body,
    Mind,
    Spirit,
    Acquired,
    Fun,
    Misc,
    Special,
}

impl TraitCat {
    pub fn label(self) -> &'static str {
        match self {
            TraitCat::Body => "BODY",
            TraitCat::Mind => "MIND",
            TraitCat::Spirit => "SPIRIT",
            TraitCat::Acquired => "ACQUIRED",
            TraitCat::Fun => "FUN",
            TraitCat::Misc => "MISC",
            TraitCat::Special => "SPECIAL",
        }
    }

    pub fn color(self) -> u32 {
        match self {
            TraitCat::Body => 0x8FD88A,
            TraitCat::Mind => 0x74C8F0,
            TraitCat::Spirit => 0xB687F5,
            TraitCat::Acquired => 0xF2C14E,
            TraitCat::Fun => 0xE67EB5,
            TraitCat::Misc => 0x5AD8C8,
            TraitCat::Special => 0xF08A5A,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct TraitInfo {
    pub name: &'static str,
    pub cat: TraitCat,
    /// +1 good, -1 bad, 0 neutral.
    pub sign: i8,
    /// Can roll on a new creature or be inherited.
    pub random: bool,
    pub desc: &'static str,
}

macro_rules! define_traits {
    ($( $variant:ident => $name:expr, $cat:ident, $sign:expr, $random:expr, $desc:expr );* $(;)?) => {
        #[repr(u8)]
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum TraitKind { $($variant),* }

        pub const ALL_TRAITS: &[TraitKind] = &[$(TraitKind::$variant),*];

        pub static TRAITS: &[TraitInfo] = &[
            $(TraitInfo {
                name: $name,
                cat: TraitCat::$cat,
                sign: $sign,
                random: $random,
                desc: $desc,
            }),*
        ];
    };
}

define_traits! {
    // Body
    AcidBlood => "ACID BLOOD", Body, 0, true, "POISON BURST ON DEATH. IMMUNE TO POISON.";
    AcidProof => "ACID PROOF", Body, 1, true, "IMMUNE TO POISON.";
    AcidTouch => "ACID TOUCH", Body, 1, true, "HITS CAN POISON THE TARGET.";
    Agile => "AGILE", Body, 1, true, "SPEED +20%, ATTACK RATE +20%, SIZE -10%.";
    Attractive => "ATTRACTIVE", Body, 1, true, "CRIT +10%. BREEDS 40% FASTER.";
    BubbleDefense => "BUBBLE DEFENSE", Body, 1, true, "10% CHANCE TO BLOCK A HIT.";
    EagleEyed => "EAGLE EYED", Body, 1, true, "REACH +1.5 CELLS, CRIT +15%.";
    Fast => "FAST", Body, 1, true, "SPEED +15%, ATTACK RATE +10%.";
    Fat => "FAT", Body, -1, true, "HEALTH +10%, SIZE +20%, SPEED -8%.";
    Fertile => "FERTILE", Body, 1, true, "BREEDS 50% FASTER, LIFESPAN +2.";
    FireBlood => "FIRE BLOOD", Body, 1, true, "FIRE BURST ON DEATH. IMMUNE TO FIRE.";
    FireProof => "FIRE PROOF", Body, 1, true, "CANNOT BURN.";
    FreezeProof => "FREEZE PROOF", Body, 1, true, "CANNOT BE FROZEN OR STUNNED.";
    Giant => "GIANT", Body, 1, true, "HEALTH +50%, DAMAGE +25%, SIZE +50%.";
    Gluttonous => "GLUTTONOUS", Body, 0, true, "HEALS 0.2 HEALTH PER SECOND.";
    Immune => "IMMUNE", Body, 1, true, "IMMUNE TO PLAGUE AND POISON.";
    Infertile => "INFERTILE", Body, -1, true, "CANNOT BREED.";
    LongLiver => "LONG LIVER", Body, 1, true, "LIFESPAN +30.";
    Lustful => "LUSTFUL", Body, 1, true, "BREEDS 20% FASTER, LIFESPAN +2.";
    PoisonImmunity => "POISON IMMUNITY", Body, 1, true, "CANNOT BE POISONED.";
    Poisonous => "POISONOUS", Body, 0, true, "POISON BURST ON DEATH.";
    Regeneration => "REGENERATION", Body, 1, true, "HEALS 0.5 HEALTH PER SECOND.";
    ShortSighted => "SHORT SIGHTED", Body, -1, true, "REACH -1.5 CELLS, CRIT -5%.";
    Slow => "SLOW", Body, -1, true, "SPEED -15%, ATTACK RATE -10%.";
    Strong => "STRONG", Body, 1, true, "DAMAGE +3, HEALTH +10%, LIFESPAN +3.";
    Thorns => "THORNS", Body, 1, true, "HURTS MELEE ATTACKERS BACK.";
    Tiny => "TINY", Body, -1, true, "SIZE -20%, HEALTH -25%, SPEED +15%.";
    Tough => "TOUGH", Body, 1, true, "ARMOR +2, LIFESPAN +4.";
    Ugly => "UGLY", Body, -1, true, "BREEDS 40% SLOWER.";
    Venomous => "VENOMOUS", Body, 1, true, "30% CHANCE TO POISON ON HIT.";
    Weak => "WEAK", Body, -1, true, "DAMAGE -2.";
    Weightless => "WEIGHTLESS", Body, 1, true, "SPEED +10%. MOVES WITH EASE.";
    BoostedVitality => "BOOSTED VITALITY", Body, 1, true, "HEALTH +50%.";
    Clumsy => "CLUMSY", Body, -1, true, "LIFESPAN -50%, CRIT -10%. STUMBLES OFTEN.";
    Hotheaded => "HOTHEADED", Body, 0, true, "DAMAGE +1, CRIT +5%, SPEED +5%.";

    // Mind
    Ambitious => "AMBITIOUS", Mind, 1, true, "DAMAGE +1. BREEDS 10% FASTER.";
    Content => "CONTENT", Mind, 1, true, "LIFESPAN +2. BREEDS 10% FASTER.";
    Deceitful => "DECEITFUL", Mind, 0, true, "CRIT +10%.";
    Evil => "EVIL", Mind, -1, true, "DAMAGE +3, SPEED +10%.";
    Genius => "GENIUS", Mind, 1, true, "REACH +0.5 CELLS, CRIT +10%, LIFESPAN +5.";
    Greedy => "GREEDY", Mind, -1, true, "GETS 50% MORE FROM FOOD AND GIFTS.";
    Honest => "HONEST", Mind, 1, true, "LIFESPAN +3.";
    Madness => "MADNESS", Mind, -1, true, "DAMAGE +2, SPEED +10%. ATTACKS ANYONE.";
    Miner => "MINER", Mind, 1, true, "ARMOR +1.";
    Paranoid => "PARANOID", Mind, 0, true, "ARMOR +1, CRIT +10%.";
    Peaceful => "PEACEFUL", Mind, 0, true, "NEVER ATTACKS.";
    Psychopath => "PSYCHOPATH", Mind, -1, true, "CRIT +15%. CANNOT BE STUNNED.";
    StrongMinded => "STRONG MINDED", Mind, 1, true, "CANNOT BE STUNNED.";
    Stupid => "STUPID", Mind, -1, true, "REACH -0.5 CELLS, CRIT -10%.";
    VoiceInMyHead => "VOICE IN HEAD", Mind, -1, true, "DAMAGE +1, LIFESPAN -3.";

    // Spirit
    Bloodlust => "BLOODLUST", Spirit, -1, true, "DAMAGE +2, CRIT +10%. ATTACKS ANYONE.";
    BurningFeet => "BURNING FEET", Spirit, 0, true, "IGNITES THE GROUND. IMMUNE TO FIRE.";
    ColdAura => "COLD AURA", Spirit, 0, true, "FREEZES NEARBY CREATURES.";
    FleshEater => "FLESH EATER", Spirit, 0, true, "HEALS 2 HEALTH ON EACH HIT.";
    HealingAura => "HEALING AURA", Spirit, 1, true, "HEALS NEARBY CREATURES AND CURES PLAGUE.";
    Immortal => "IMMORTAL", Spirit, 1, false, "NEVER DIES OF OLD AGE. IMMUNE TO PLAGUE.";
    Lucky => "LUCKY", Spirit, 1, true, "CRIT +30%, LIFESPAN +7. BREEDS 50% FASTER.";
    Moonchild => "MOONCHILD", Spirit, 1, true, "DAMAGE +2, ARMOR +1, LIFESPAN +2.";
    Nightchild => "NIGHTCHILD", Spirit, 1, true, "DAMAGE +1, CRIT +15%, SPEED +10%.";
    Pacifist => "PACIFIST", Spirit, 0, true, "NEVER ATTACKS.";
    Savage => "SAVAGE", Spirit, 1, true, "HEALS 4 HEALTH AFTER A KILL.";
    Unlucky => "UNLUCKY", Spirit, -1, true, "LIFESPAN -13, CRIT -30%. STUMBLES OFTEN.";
    Sunblessed => "SUNBLESSED", Spirit, 1, true, "HEALS IN DAYLIGHT.";
    Heliophobia => "HELIOPHOBIA", Spirit, -1, true, "SUNLIGHT BURNS IT.";

    // Acquired
    Blessed => "BLESSED", Acquired, 1, true, "HEALTH, DAMAGE AND SPEED +25%. IMMUNE TO PLAGUE.";
    Crippled => "CRIPPLED", Acquired, -1, true, "SPEED -40%, DAMAGE -1, LIFESPAN -5.";
    Cursed => "CURSED", Acquired, -1, true, "HEALTH AND DAMAGE -25%, SPEED -15%.";
    Dragonslayer => "DRAGONSLAYER", Acquired, 1, true, "DAMAGE +2, CRIT +15%.";
    OneEyed => "ONE EYED", Acquired, -1, true, "REACH -0.5 CELLS, CRIT -15%.";
    GoldenTooth => "GOLDEN TOOTH", Acquired, 1, true, "LIFESPAN +2. BREEDS 10% FASTER.";
    Infected => "INFECTED", Acquired, -1, false, "SPREADS PLAGUE ON HIT. SPEED +5%.";
    Kingslayer => "KINGSLAYER", Acquired, 0, true, "DAMAGE +2, CRIT +10%.";
    Mageslayer => "MAGESLAYER", Acquired, 1, true, "REACH +0.5 CELLS, CRIT +10%.";
    MushSpores => "MUSH SPORES", Acquired, -1, false, "SPREADS PLAGUE ON HIT.";
    Plague => "PLAGUE", Acquired, -1, false, "CARRIER. SPREADS PLAGUE ON HIT.";
    SkinBurns => "SKIN BURNS", Acquired, -1, false, "SPEED -15%, LIFESPAN -5. BURNS MORE.";
    TumorInfection => "TUMOR INFECTION", Acquired, -1, false, "SPEED -10%. SPREADS PLAGUE ON HIT.";
    Veteran => "VETERAN", Acquired, 1, true, "DAMAGE +2, ARMOR +2, HEALTH +25%.";
    Wise => "WISE", Acquired, 1, true, "REACH +0.5 CELLS, CRIT +10%, LIFESPAN +5.";
    DeflectProjectiles => "DEFLECT PROJECTILES", Acquired, 1, true, "20% CHANCE TO BLOCK A HIT.";
    BattleReflexes => "BATTLE REFLEXES", Acquired, 1, true, "ATTACK RATE +25%.";
    ArcaneReflexes => "ARCANE REFLEXES", Acquired, 1, true, "REACH +0.5 CELLS, CRIT +10%.";
    HeartOfWizard => "HEART OF WIZARD", Acquired, 1, true, "REACH +1 CELL, CRIT +10%.";

    // Fun
    Bomberman => "BOMBERMAN", Fun, 0, true, "HITS CAN IGNITE THE TARGET.";
    DeathBomb => "DEATH BOMB", Fun, 0, false, "EXPLODES ON DEATH.";
    MarkOfDeath => "MARK OF DEATH", Fun, -1, false, "MAY DIE SUDDENLY.";
    DeathNuke => "DEATH NUKE", Fun, 0, false, "BIG EXPLOSION ON DEATH.";
    Energized => "ENERGIZED", Fun, 1, true, "SPEED +20%, LIFESPAN +7. LIGHTNING ON DEATH.";
    MegaHeartbeat => "MEGA HEARTBEAT", Fun, 0, false, "STUNS NEARBY CREATURES.";
    Pyromaniac => "PYROMANIAC", Fun, -1, true, "IGNITES THE GROUND AROUND IT.";
    SuperHealth => "SUPER HEALTH", Fun, 1, true, "HEALTH +100%, LIFESPAN +60.";
    Whirlwind => "WHIRLWIND", Fun, 0, false, "KNOCKS BACK AND STUNS NEARBY CREATURES.";

    // Misc
    FlowerPrints => "FLOWER PRINTS", Misc, 1, true, "GROWS FOREST WHERE IT WALKS.";
    LightLamp => "LIGHT LAMP", Misc, 1, true, "GLOWS IN THE DARK. REACH +0.5 CELLS.";
    Shiny => "SHINY", Misc, 1, true, "SPARKLES. CRIT +10%.";

    // Special
    MiracleBorn => "MIRACLE BORN", Special, 1, false, "LIFESPAN +20. BREEDS 20% FASTER.";
    Rat => "RAT", Special, -1, false, "SPREADS PLAGUE ON HIT.";
    RatKing => "RAT KING", Special, 0, false, "SUMMONS RATS AROUND IT.";
    Zombie => "ZOMBIE", Special, -1, false, "50% CHANCE TO SPREAD PLAGUE ON HIT.";
    StormBorn => "STORM BORN", Spirit, 1, true, "HEALS IN RAIN AND STORMS.";
    FrostWalker => "FROST WALKER", Body, 1, true, "CANNOT BE FROZEN. AT HOME IN SNOW.";
    FungiFriend => "FUNGI FRIEND", Fun, 0, true, "HEALS ON MUSHROOM GROUND.";
    CrystalSkin => "CRYSTAL SKIN", Body, 1, true, "ARMOR +2. SHIMMERS LIKE CRYSTAL.";
    OreSeeker => "ORE SEEKER", Mind, 1, true, "CITY MINES 25% MORE GOLD.";
    RebelHeart => "REBEL HEART", Mind, -1, true, "SLOWLY LOWERS CITY LOYALTY.";
    Diplomat => "DIPLOMAT", Mind, 1, true, "IMPROVES OPINION AND CULTURE.";
    DesertBorn => "DESERT BORN", Body, 1, true, "HEALS ON SAND IN CLEAR WEATHER.";
}

pub const TRAIT_COUNT: usize = 107;
pub const TRAIT_BITS: u128 = (1u128 << TRAIT_COUNT) - 1;

impl TraitKind {
    pub fn info(self) -> &'static TraitInfo {
        &TRAITS[self as usize]
    }

    pub fn name(self) -> &'static str {
        self.info().name
    }

    pub fn from_index(i: usize) -> Option<TraitKind> {
        ALL_TRAITS.get(i).copied()
    }
}

/// A set of traits on one creature. Bit i is TraitKind with index i.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraitMask(u128);

impl TraitMask {
    pub const EMPTY: TraitMask = TraitMask(0);

    pub fn bits(self) -> u128 {
        self.0
    }

    pub fn from_bits(bits: u128) -> TraitMask {
        TraitMask(bits & TRAIT_BITS)
    }

    pub fn has(self, kind: TraitKind) -> bool {
        self.0 & (1u128 << kind as u8) != 0
    }

    pub fn insert(&mut self, kind: TraitKind) -> bool {
        let bit = 1u128 << kind as u8;
        let had = self.0 & bit != 0;
        self.0 |= bit;
        !had
    }

    pub fn remove(&mut self, kind: TraitKind) -> bool {
        let bit = 1u128 << kind as u8;
        let had = self.0 & bit != 0;
        self.0 &= !bit;
        had
    }

    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    pub fn len(self) -> u32 {
        self.0.count_ones()
    }

    pub fn iter(self) -> TraitIter {
        TraitIter(self.0)
    }

    pub fn conflicts(self, kind: TraitKind) -> bool {
        self.iter().any(|e| opposes(e, kind))
    }

    /// Total health multiplier from traits.
    pub fn hp_mul(self) -> f32 {
        let mut m = 1.0f32;
        for k in self.iter() {
            match k {
                TraitKind::Fat | TraitKind::Strong => m *= 1.10,
                TraitKind::Giant | TraitKind::BoostedVitality => m *= 1.50,
                TraitKind::Tiny => m *= 0.75,
                TraitKind::Blessed => m *= 1.25,
                TraitKind::Cursed => m *= 0.75,
                TraitKind::Veteran => m *= 1.25,
                TraitKind::SuperHealth => m *= 2.0,
                _ => {}
            }
        }
        m
    }

    pub fn damage_add(self) -> f32 {
        let mut a = 0.0f32;
        for k in self.iter() {
            match k {
                TraitKind::Strong => a += 3.0,
                TraitKind::Weak => a -= 2.0,
                TraitKind::Ambitious
                | TraitKind::VoiceInMyHead
                | TraitKind::Nightchild
                | TraitKind::Hotheaded => a += 1.0,
                TraitKind::Evil => a += 3.0,
                TraitKind::Madness | TraitKind::Bloodlust => a += 2.0,
                TraitKind::Moonchild | TraitKind::Dragonslayer | TraitKind::Kingslayer
                | TraitKind::Veteran => a += 2.0,
                TraitKind::Crippled => a -= 1.0,
                _ => {}
            }
        }
        a
    }

    pub fn damage_mul(self) -> f32 {
        let mut m = 1.0f32;
        for k in self.iter() {
            match k {
                TraitKind::Giant => m *= 1.25,
                TraitKind::Blessed => m *= 1.25,
                TraitKind::Cursed => m *= 0.75,
                _ => {}
            }
        }
        m
    }

    pub fn armor_add(self) -> f32 {
        let mut a = 0.0f32;
        for k in self.iter() {
            match k {
                TraitKind::Tough | TraitKind::Veteran | TraitKind::CrystalSkin => a += 2.0,
                TraitKind::Miner | TraitKind::Paranoid | TraitKind::Moonchild => a += 1.0,
                _ => {}
            }
        }
        a
    }

    pub fn speed_mul(self) -> f32 {
        let mut m = 1.0f32;
        for k in self.iter() {
            match k {
                TraitKind::Agile | TraitKind::Energized => m *= 1.20,
                TraitKind::Fast | TraitKind::Tiny => m *= 1.15,
                TraitKind::Weightless | TraitKind::Evil | TraitKind::Madness
                | TraitKind::Nightchild => m *= 1.10,
                TraitKind::Infected | TraitKind::Hotheaded => m *= 1.05,
                TraitKind::Fat => m *= 0.92,
                TraitKind::Slow => m *= 0.85,
                TraitKind::Cursed | TraitKind::SkinBurns => m *= 0.85,
                TraitKind::TumorInfection => m *= 0.90,
                TraitKind::Blessed => m *= 1.25,
                TraitKind::Crippled => m *= 0.60,
                _ => {}
            }
        }
        m
    }

    /// Multiplier for attack cooldowns. Lower is faster.
    pub fn cooldown_mul(self) -> f32 {
        let mut m = 1.0f32;
        for k in self.iter() {
            match k {
                TraitKind::Agile => m *= 0.80,
                TraitKind::Fast => m *= 0.90,
                TraitKind::Slow => m *= 1.10,
                TraitKind::BattleReflexes => m *= 0.75,
                _ => {}
            }
        }
        m
    }

    pub fn crit_add(self) -> f32 {
        let mut c = 0.0f32;
        for k in self.iter() {
            match k {
                TraitKind::Attractive
                | TraitKind::Deceitful
                | TraitKind::Genius
                | TraitKind::Paranoid
                | TraitKind::Blessed
                | TraitKind::Kingslayer
                | TraitKind::Mageslayer
                | TraitKind::Wise
                | TraitKind::Shiny
                | TraitKind::Bloodlust
                | TraitKind::ArcaneReflexes
                | TraitKind::HeartOfWizard => c += 0.10,
                TraitKind::EagleEyed
                | TraitKind::Dragonslayer
                | TraitKind::Nightchild
                | TraitKind::Psychopath => c += 0.15,
                TraitKind::Lucky => c += 0.30,
                TraitKind::Unlucky => c -= 0.30,
                TraitKind::OneEyed => c -= 0.15,
                TraitKind::ShortSighted => c -= 0.05,
                TraitKind::Clumsy | TraitKind::Stupid => c -= 0.10,
                TraitKind::Hotheaded => c += 0.05,
                _ => {}
            }
        }
        c
    }

    pub fn crit_chance(self) -> f32 {
        self.crit_add().clamp(0.0, 0.9)
    }

    /// Extra attack reach in cells (scaled from WorldBox range stat).
    pub fn reach_add(self) -> f32 {
        let mut r = 0.0f32;
        for k in self.iter() {
            match k {
                TraitKind::EagleEyed => r += 1.5,
                TraitKind::ShortSighted => r -= 1.5,
                TraitKind::Genius
                | TraitKind::Mageslayer
                | TraitKind::Wise
                | TraitKind::LightLamp
                | TraitKind::ArcaneReflexes => r += 0.5,
                TraitKind::HeartOfWizard => r += 1.0,
                TraitKind::Stupid | TraitKind::OneEyed => r -= 0.5,
                _ => {}
            }
        }
        r
    }

    pub fn lifespan_add(self) -> f32 {
        let mut a = 0.0f32;
        for k in self.iter() {
            match k {
                TraitKind::LongLiver => a += 30.0,
                TraitKind::SuperHealth => a += 60.0,
                TraitKind::MiracleBorn => a += 20.0,
                TraitKind::Unlucky => a -= 13.0,
                TraitKind::Cursed => a -= 8.0,
                TraitKind::Lucky | TraitKind::Energized => a += 7.0,
                TraitKind::Genius | TraitKind::Wise | TraitKind::Blessed => a += 5.0,
                TraitKind::Crippled | TraitKind::SkinBurns => a -= 5.0,
                TraitKind::Strong | TraitKind::Honest => a += 3.0,
                TraitKind::VoiceInMyHead => a -= 3.0,
                TraitKind::Tough => a += 4.0,
                TraitKind::Fertile
                | TraitKind::Lustful
                | TraitKind::Content
                | TraitKind::Moonchild
                | TraitKind::GoldenTooth => a += 2.0,
                _ => {}
            }
        }
        a
    }

    pub fn lifespan_mul(self) -> f32 {
        if self.has(TraitKind::Clumsy) {
            0.5
        } else {
            1.0
        }
    }

    /// Breeding speed multiplier. 0 means cannot breed.
    pub fn fertility_mul(self) -> f32 {
        if self.has(TraitKind::Infertile) {
            return 0.0;
        }
        let mut m = 1.0f32;
        for k in self.iter() {
            match k {
                TraitKind::Attractive => m *= 1.40,
                TraitKind::Ugly => m *= 0.60,
                TraitKind::Fertile => m *= 1.50,
                TraitKind::Lustful => m *= 1.20,
                TraitKind::Ambitious
                | TraitKind::Content
                | TraitKind::GoldenTooth => m *= 1.10,
                TraitKind::Lucky => m *= 1.50,
                TraitKind::Unlucky => m *= 0.80,
                TraitKind::MiracleBorn => m *= 1.20,
                _ => {}
            }
        }
        m
    }

    pub fn immune_fire(self) -> bool {
        self.has(TraitKind::FireProof)
            || self.has(TraitKind::FireBlood)
            || self.has(TraitKind::BurningFeet)
    }

    pub fn immune_poison(self) -> bool {
        self.has(TraitKind::AcidProof)
            || self.has(TraitKind::AcidBlood)
            || self.has(TraitKind::PoisonImmunity)
            || self.has(TraitKind::Immune)
    }

    pub fn immune_plague(self) -> bool {
        self.has(TraitKind::Immune)
            || self.has(TraitKind::Immortal)
            || self.has(TraitKind::Blessed)
    }

    pub fn immune_stun(self) -> bool {
        self.has(TraitKind::FreezeProof)
            || self.has(TraitKind::FrostWalker)
            || self.has(TraitKind::StrongMinded)
            || self.has(TraitKind::Psychopath)
    }

    pub fn weather_heal(self, weather: Weather, on_sand: bool) -> f32 {
        let mut h = 0.0f32;
        if self.has(TraitKind::StormBorn)
            && matches!(weather, Weather::Rain | Weather::Storm)
        {
            h += 0.4;
        }
        if self.has(TraitKind::DesertBorn) && weather == Weather::Clear && on_sand {
            h += 0.4;
        }
        h
    }

    /// Peaceful and Pacifist creatures never attack.
    pub fn can_attack(self) -> bool {
        !self.has(TraitKind::Peaceful) && !self.has(TraitKind::Pacifist)
    }

    /// Madness and Bloodlust make a creature attack anyone nearby.
    pub fn attacks_any(self) -> bool {
        self.has(TraitKind::Madness) || self.has(TraitKind::Bloodlust)
    }

    /// Chance to take no damage from one hit.
    pub fn block_chance(self) -> f32 {
        let mut c = 0.0f32;
        if self.has(TraitKind::BubbleDefense) {
            c += 0.10;
        }
        if self.has(TraitKind::DeflectProjectiles) {
            c += 0.20;
        }
        c.min(0.6)
    }

    pub fn poison_on_hit(self) -> f32 {
        let mut c = 0.0f32;
        if self.has(TraitKind::Venomous) {
            c += 0.30;
        }
        if self.has(TraitKind::AcidTouch) {
            c += 0.25;
        }
        c
    }

    pub fn ignite_on_hit(self) -> f32 {
        if self.has(TraitKind::Bomberman) {
            0.20
        } else {
            0.0
        }
    }

    /// Chance to spread the plague on a hit.
    pub fn infect_chance(self) -> f32 {
        let mut c = 0.0f32;
        if self.has(TraitKind::Zombie) {
            c = c.max(0.50);
        }
        if self.has(TraitKind::Infected)
            || self.has(TraitKind::Plague)
            || self.has(TraitKind::Rat)
            || self.has(TraitKind::MushSpores)
        {
            c = c.max(0.25);
        }
        if self.has(TraitKind::TumorInfection) {
            c = c.max(0.10);
        }
        c
    }

    pub fn heals_on_hit(self) -> f32 {
        if self.has(TraitKind::FleshEater) {
            2.0
        } else {
            0.0
        }
    }

    pub fn thorns(self) -> bool {
        self.has(TraitKind::Thorns)
    }

    /// Treated as a plague carrier while the trait is on the creature.
    pub fn carrier(self) -> bool {
        self.has(TraitKind::Plague) || self.has(TraitKind::Infected)
    }

    pub fn aura_cold(self) -> bool {
        self.has(TraitKind::ColdAura)
    }

    pub fn aura_healing(self) -> bool {
        self.has(TraitKind::HealingAura)
    }

    pub fn heartbeat(self) -> bool {
        self.has(TraitKind::MegaHeartbeat)
    }

    pub fn whirlwind(self) -> bool {
        self.has(TraitKind::Whirlwind)
    }

    pub fn rat_king(self) -> bool {
        self.has(TraitKind::RatKing)
    }
}

pub struct TraitIter(u128);

impl Iterator for TraitIter {
    type Item = TraitKind;

    fn next(&mut self) -> Option<TraitKind> {
        if self.0 == 0 {
            return None;
        }
        let idx = self.0.trailing_zeros() as usize;
        self.0 &= self.0 - 1;
        TraitKind::from_index(idx)
    }
}

const OPPOSITES: &[(TraitKind, TraitKind)] = &[
    (TraitKind::Fast, TraitKind::Slow),
    (TraitKind::Agile, TraitKind::Slow),
    (TraitKind::Agile, TraitKind::Fat),
    (TraitKind::Fast, TraitKind::Fat),
    (TraitKind::Giant, TraitKind::Tiny),
    (TraitKind::Strong, TraitKind::Weak),
    (TraitKind::Fertile, TraitKind::Infertile),
    (TraitKind::Attractive, TraitKind::Ugly),
    (TraitKind::Blessed, TraitKind::Cursed),
    (TraitKind::Lucky, TraitKind::Unlucky),
    (TraitKind::LongLiver, TraitKind::Clumsy),
    (TraitKind::Pacifist, TraitKind::Bloodlust),
    (TraitKind::Peaceful, TraitKind::Bloodlust),
    (TraitKind::Genius, TraitKind::Stupid),
    (TraitKind::Wise, TraitKind::Stupid),
    (TraitKind::StrongMinded, TraitKind::Madness),
    (TraitKind::EagleEyed, TraitKind::ShortSighted),
];

/// True when the two traits exclude each other.
pub fn opposes(a: TraitKind, b: TraitKind) -> bool {
    OPPOSITES
        .iter()
        .any(|&(x, y)| (x == a && y == b) || (x == b && y == a))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trait_table_is_consistent() {
        assert_eq!(ALL_TRAITS.len(), TRAIT_COUNT);
        assert_eq!(TRAITS.len(), TRAIT_COUNT);
        for (i, k) in ALL_TRAITS.iter().enumerate() {
            assert_eq!(*k as usize, i);
            let info = k.info();
            assert!(!info.name.is_empty());
            assert!(!info.desc.is_empty());
            assert!(info.desc.len() <= 64, "{} desc too long", info.name);
            for other in ALL_TRAITS.iter().skip(i + 1) {
                assert_ne!(info.name, other.name(), "duplicate trait name");
            }
        }
        assert_eq!(TraitKind::from_index(TRAIT_COUNT), None);
        let random = ALL_TRAITS.iter().filter(|k| k.info().random).count();
        assert!(random > 70, "random pool small: {random}");
    }
}
