use crate::items::{self, ItemCat};
use crate::rng::Rng;
pub use crate::species::*;
use crate::traits::{self, TraitKind, TraitMask};
use std::sync::atomic::{AtomicUsize, Ordering};

static WORLD_W: AtomicUsize = AtomicUsize::new(256);
static WORLD_H: AtomicUsize = AtomicUsize::new(160);

/// Active world width in cells.
pub fn world_w() -> usize {
    WORLD_W.load(Ordering::Relaxed)
}
/// Active world height in cells.
pub fn world_h() -> usize {
    WORLD_H.load(Ordering::Relaxed)
}
/// Active world cell count.
pub fn world_n() -> usize {
    world_w() * world_h()
}
/// Set the size of the active world grid.
pub fn set_world_dims(nw: usize, nh: usize) {
    WORLD_W.store(nw, Ordering::Relaxed);
    WORLD_H.store(nh, Ordering::Relaxed);
}

/// World size is global state. Tests take this lock so that worlds of
/// different sizes never run at the same time.
#[cfg(test)]
pub(crate) static TEST_WORLD_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[cfg(test)]
pub(crate) fn lock_test_world() -> std::sync::MutexGuard<'static, ()> {
    TEST_WORLD_LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WorldSize {
    Tiny,
    Small,
    Standard,
    Large,
    Huge,
    Giant,
    Titanic,
    Iceberg,
}

impl WorldSize {
    pub const ALL: [WorldSize; 8] = [
        WorldSize::Tiny,
        WorldSize::Small,
        WorldSize::Standard,
        WorldSize::Large,
        WorldSize::Huge,
        WorldSize::Giant,
        WorldSize::Titanic,
        WorldSize::Iceberg,
    ];
    pub fn label(self) -> &'static str {
        match self {
            WorldSize::Tiny => "TINY",
            WorldSize::Small => "SMALL",
            WorldSize::Standard => "STANDARD",
            WorldSize::Large => "LARGE",
            WorldSize::Huge => "HUGE",
            WorldSize::Giant => "GIANT",
            WorldSize::Titanic => "TITANIC",
            WorldSize::Iceberg => "ICEBERG",
        }
    }
    pub fn dims(self) -> (usize, usize) {
        match self {
            WorldSize::Tiny => (128, 128),
            WorldSize::Small => (192, 192),
            WorldSize::Standard => (256, 256),
            WorldSize::Large => (320, 320),
            WorldSize::Huge => (384, 384),
            WorldSize::Giant => (448, 448),
            WorldSize::Titanic => (512, 512),
            WorldSize::Iceberg => (576, 576),
        }
    }
    pub fn from_tag(v: u8) -> Option<WorldSize> {
        WorldSize::ALL.get(v as usize).copied()
    }
}

/// WorldBox world generation templates.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WorldTemplate {
    Continent,
    BoxWorld,
    Islands,
    BoringPlains,
    Donut,
    Toast,
    Pancake,
    DormantVolcano,
    Cheese,
    BadApple,
    ChaosPearl,
    ChaosLasagna,
    Anthill,
    Checkerboard,
    Cubicles,
    Empty,
}

impl WorldTemplate {
    pub const ALL: [WorldTemplate; 16] = [
        WorldTemplate::Continent,
        WorldTemplate::BoxWorld,
        WorldTemplate::Islands,
        WorldTemplate::BoringPlains,
        WorldTemplate::Donut,
        WorldTemplate::Toast,
        WorldTemplate::Pancake,
        WorldTemplate::DormantVolcano,
        WorldTemplate::Cheese,
        WorldTemplate::BadApple,
        WorldTemplate::ChaosPearl,
        WorldTemplate::ChaosLasagna,
        WorldTemplate::Anthill,
        WorldTemplate::Checkerboard,
        WorldTemplate::Cubicles,
        WorldTemplate::Empty,
    ];
    pub fn label(self) -> &'static str {
        match self {
            WorldTemplate::Continent => "CONTINENT",
            WorldTemplate::BoxWorld => "BOX WORLD",
            WorldTemplate::Islands => "ISLANDS",
            WorldTemplate::BoringPlains => "BORING PLAINS",
            WorldTemplate::Donut => "DONUT",
            WorldTemplate::Toast => "TOAST",
            WorldTemplate::Pancake => "PANCAKE",
            WorldTemplate::DormantVolcano => "DORMANT VOLCANO",
            WorldTemplate::Cheese => "CHEESE",
            WorldTemplate::BadApple => "BAD APPLE",
            WorldTemplate::ChaosPearl => "CHAOS PEARL",
            WorldTemplate::ChaosLasagna => "CHAOS LASAGNA",
            WorldTemplate::Anthill => "ANTHILL",
            WorldTemplate::Checkerboard => "CHECKERBOARD",
            WorldTemplate::Cubicles => "CUBICLES",
            WorldTemplate::Empty => "EMPTY",
        }
    }
    pub fn from_tag(v: u8) -> Option<WorldTemplate> {
        WorldTemplate::ALL.get(v as usize).copied()
    }
}

pub const SLIDER_COUNT: usize = 17;
pub const SLIDER_NAMES: [&str; SLIDER_COUNT] = [
    "NOISE MAIN",
    "NOISE DETAILS",
    "NOISE BONUS",
    "RANDOM BIOMES",
    "MOUNTAIN EDGES",
    "VEGETATION",
    "RESOURCES",
    "CENTER LAKE",
    "CENTER LAND",
    "ROUND EDGES",
    "SQUARE EDGES",
    "TREE RING",
    "LOW GROUND",
    "HIGH GROUND",
    "REMOVE MOUNTAINS",
    "RANDOM SHAPES",
    "CUBICLE SIZE",
];

/// 17 generation sliders, each 0..100.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct WorldSliders(pub [u8; SLIDER_COUNT]);

impl WorldSliders {
    pub fn default_values() -> Self {
        let mut v = [50u8; SLIDER_COUNT];
        v[3] = 60;
        v[5] = 55;
        v[6] = 60;
        v[16] = 40;
        Self(v)
    }
    pub fn get(&self, i: usize) -> u8 {
        self.0[i]
    }
    pub fn adjust(&mut self, i: usize, delta: i32) {
        if i < SLIDER_COUNT {
            let cur = self.0[i] as i32 + delta;
            self.0[i] = cur.clamp(0, 100) as u8;
        }
    }
    fn f(&self, i: usize) -> f32 {
        self.0[i] as f32 / 100.0
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LandLevel {
    Low,
    Normal,
    High,
}

impl LandLevel {
    pub const ALL: [LandLevel; 3] = [LandLevel::Low, LandLevel::Normal, LandLevel::High];
    pub fn label(self) -> &'static str {
        match self {
            LandLevel::Low => "LOW",
            LandLevel::Normal => "NORMAL",
            LandLevel::High => "HIGH",
        }
    }
    pub fn from_tag(v: u8) -> Option<LandLevel> {
        LandLevel::ALL.get(v as usize).copied()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WorldShape {
    Continents,
    Islands,
}

impl WorldShape {
    pub const ALL: [WorldShape; 2] = [WorldShape::Continents, WorldShape::Islands];
    pub fn label(self) -> &'static str {
        match self {
            WorldShape::Continents => "CONTINENTS",
            WorldShape::Islands => "ISLANDS",
        }
    }
    pub fn from_tag(v: u8) -> Option<WorldShape> {
        WorldShape::ALL.get(v as usize).copied()
    }
}

/// Options for a new world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldOptions {
    pub size: WorldSize,
    pub land: LandLevel,
    pub shape: WorldShape,
    pub template: WorldTemplate,
    pub sliders: WorldSliders,
}

impl Default for WorldOptions {
    fn default() -> Self {
        Self {
            size: WorldSize::Standard,
            land: LandLevel::Normal,
            shape: WorldShape::Continents,
            template: WorldTemplate::Continent,
            sliders: WorldSliders::default_values(),
        }
    }
}
pub const DAY_SECONDS: f32 = 16.0;
pub const SIM_STEP: f32 = 0.1;
pub const NO_CITY: usize = usize::MAX;
const MAX_KINGDOMS: usize = 12;
const MAX_CITIES: usize = 28;
pub(crate) const MAX_CREATURES: usize = 850;
const MIN_CITY_DIST: f32 = 8.0;

pub const KINGDOM_COLORS: [u32; 12] = [
    0xF2C14E, 0x4FD1A1, 0x5AA7F5, 0xE05D5D, 0xB687F5, 0xF08A45, 0x55D0D8, 0xE67EB5, 0x9CCB4A,
    0xF0D35A, 0xBFC8D2, 0x7F8FF4,
];

pub const LOG_INFO: u32 = 0xF4E8D0;
pub const LOG_GOOD: u32 = 0x8FE08F;
pub const LOG_WAR: u32 = 0xFF7A6B;
pub const LOG_GOLD: u32 = 0xF2C14E;
pub const LOG_BAD: u32 = 0xF09A52;

// Sound effect ids queued by the world and played by the app.
pub const SFX_CLICK: u8 = 0;
pub const SFX_POWER: u8 = 1;
pub const SFX_BOOM: u8 = 2;
pub const SFX_THUNDER: u8 = 3;
pub const SFX_WAR: u8 = 5;
pub const SFX_CAPTURE: u8 = 6;
pub const SFX_AGE: u8 = 7;
pub const SFX_SAVE: u8 = 8;
pub const SFX_WEATHER: u8 = 9;
pub const SFX_ARMY: u8 = 10;
pub const SFX_BANDIT: u8 = 11;
pub const SFX_GOOD: u8 = 12;

#[inline]
pub fn idx(x: usize, y: usize) -> usize {
    y * world_w() + x
}

#[inline]
pub fn in_bounds(x: i32, y: i32) -> bool {
    x >= 0 && y >= 0 && (x as usize) < world_w() && (y as usize) < world_h()
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Race {
    Human,
    Elf,
    Dwarf,
    Orc,
    /// An evolved animal people. Carries the evolved creature kind.
    Evolved(CreatureKind),
}

impl Race {
    pub const ALL: [Race; 4] = [Race::Human, Race::Elf, Race::Dwarf, Race::Orc];

    pub fn plural(self) -> String {
        match self {
            Race::Human => String::from("HUMANS"),
            Race::Elf => String::from("ELVES"),
            Race::Dwarf => String::from("DWARVES"),
            Race::Orc => String::from("ORCS"),
            Race::Evolved(k) => format!("{}S", k.name()),
        }
    }

    pub fn kind(self) -> CreatureKind {
        match self {
            Race::Human => CreatureKind::Human,
            Race::Elf => CreatureKind::Elf,
            Race::Dwarf => CreatureKind::Dwarf,
            Race::Orc => CreatureKind::Orc,
            Race::Evolved(k) => k,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ToolCategory {
    Terrain,
    Life,
    Nature,
    Chaos,
    Other,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tool {
    Raise,
    Lower,
    Water,
    Deep,
    Sand,
    Grass,
    Forest,
    Mountain,
    Snow,
    Lava,
    Road,
    Jungle,
    Savanna,
    Swamp,
    Corrupted,
    Enchanted,
    Infernal,
    Crystal,
    Human,
    Elf,
    Dwarf,
    Orc,
    Sheep,
    Wolf,
    Chicken,
    Cow,
    Rabbit,
    Bear,
    Fox,
    Unicorn,
    Fairy,
    Dragon,
    Demon,
    ColdOne,
    Zombie,
    Skeleton,
    Bandit,
    PlagueDoctor,
    WhiteMage,
    EvilMage,
    Necromancer,
    Snowman,
    Ufo,
    Crabzilla,
    Lightning,
    Rain,
    Fire,
    Meteor,
    Plague,
    Bless,
    Earthquake,
    Tornado,
    Volcano,
    AcidRain,
    HeatRay,
    WaterGeyser,
    LavaGeyser,
    RainCloud,
    ThunderCloud,
    HellCloud,
    AcidCloud,
    LavaCloud,
    SnowCloud,
    MagicCloud,
    AshCloud,
    RageCloud,
    Fertilize,
    TNT,
    DelayedTNT,
    Grenade,
    Bomb,
    NapalmBomb,
    AtomicBomb,
    AntimatterBomb,
    TsarBomba,
    Landmine,
    WaterBomb,
    Fireworks,
    Fuse,
    BowlingBall,
    Force,
    Magnet,
    GreyGoo,
    Tumor,
    ZombieInfection,
    Madness,
    Curse,
    DivineLight,
    BloodRain,
    CloneRain,
    Dispel,
    InfinityCoin,
    LivingPlants,
    LivingHouses,
    Peace,
    War,
    Unity,
    Inspire,
    Crown,
    Coffee,
    // --- extra powers (index 100+) ---
    Sickle,
    Bucket,
    Spade,
    Axe,
    Demolish,
    PrintHeart,
    PrintStar,
    PrintSkull,
    PrintHex,
    PrintDiamond,
    PrintYinYang,
    Wall,
    EvilWall,
    Flower,
    Candy,
    Clover,
    Mushroom,
    Permafrost,
    Rocklands,
    Maple,
    Birch,
    Lemon,
    Celestial,
    ArcaneDesert,
    Garlic,
    Paradox,
    SingularitySwamp,
    Wasteland,
    Heat,
    Cold,
    OreStone,
    OreOre,
    OreSilver,
    OreMythril,
    OreAdamant,
    OreGold,
    FruitBush,
    GoldenEgg,
    EtherealHarp,
    AlienMold,
    EvilComputer,
    RobotSanta,
    CrabBomb,
    MushSpores,
    CorruptedBrain,
    GoldenBrain,
    Monolith,
    Conway,
    Shield,
    Sleep,
    SmoothJazz,
    Powerup,
    DustBlack,
    DustWhite,
    DustRed,
    DustGold,
    DustBlue,
    DustPurple,
    RainGamma,
    RainOmega,
    RainDelta,
    RainLoot,
    Sponge,
    LifeEraser,
    // --- 0.51.2 parity powers ---
    AncientWall,
    WoodedWall,
    GreenWall,
    IronWall,
    LightWall,
    PrintSquares,
    PrintIsland,
    PrintAlien,
    PrintCrater,
    PrintLabyrinth,
    PrintSpiral,
    PrintStarFort,
    PrintCode,
    Pickaxe,
    Finger,
    Vortex,
    Paint,
    BorderBrush,
    Acid,
    AcidGeyser,
    CloudOfLife,
    Flick,
    ComputerChip,
    Spite,
    Friendship,
    WhisperOfWar,
    Discord,
    IceTower,
    FlameTower,
    AngleTower,
    Beehive,
    Biomass,
    Cybercore,
    LilPumpkin,
    SuperPumpkin,
}

pub const TOOLS: [Tool; 199] = [
    Tool::Raise, Tool::Lower, Tool::Water, Tool::Deep, Tool::Sand, Tool::Grass,
    Tool::Forest, Tool::Mountain, Tool::Snow, Tool::Lava, Tool::Road, Tool::Jungle,
    Tool::Savanna, Tool::Swamp, Tool::Corrupted, Tool::Enchanted, Tool::Infernal,
    Tool::Crystal,
    Tool::Human, Tool::Elf, Tool::Dwarf, Tool::Orc, Tool::Sheep, Tool::Wolf,
    Tool::Chicken, Tool::Cow, Tool::Rabbit, Tool::Bear, Tool::Fox, Tool::Unicorn,
    Tool::Fairy, Tool::Dragon, Tool::Demon, Tool::ColdOne, Tool::Zombie, Tool::Skeleton,
    Tool::Bandit, Tool::PlagueDoctor, Tool::WhiteMage, Tool::EvilMage, Tool::Necromancer,
    Tool::Snowman, Tool::Ufo, Tool::Crabzilla,
    Tool::Lightning, Tool::Rain, Tool::Fire, Tool::Meteor, Tool::Plague, Tool::Bless,
    Tool::Earthquake, Tool::Tornado, Tool::Volcano, Tool::AcidRain, Tool::HeatRay,
    Tool::WaterGeyser, Tool::LavaGeyser, Tool::RainCloud, Tool::ThunderCloud,
    Tool::HellCloud, Tool::AcidCloud, Tool::LavaCloud, Tool::SnowCloud, Tool::MagicCloud,
    Tool::AshCloud, Tool::RageCloud, Tool::Fertilize,
    Tool::TNT, Tool::DelayedTNT, Tool::Grenade, Tool::Bomb, Tool::NapalmBomb,
    Tool::AtomicBomb, Tool::AntimatterBomb, Tool::TsarBomba, Tool::Landmine,
    Tool::WaterBomb, Tool::Fireworks, Tool::Fuse, Tool::BowlingBall, Tool::Force,
    Tool::Magnet, Tool::GreyGoo, Tool::Tumor, Tool::ZombieInfection, Tool::Madness,
    Tool::Curse, Tool::DivineLight, Tool::BloodRain, Tool::CloneRain, Tool::Dispel,
    Tool::InfinityCoin, Tool::LivingPlants, Tool::LivingHouses,
    Tool::Peace, Tool::War, Tool::Unity, Tool::Inspire, Tool::Crown, Tool::Coffee,
    Tool::Sickle, Tool::Bucket, Tool::Spade, Tool::Axe, Tool::Demolish, Tool::PrintHeart,
    Tool::PrintStar, Tool::PrintSkull, Tool::PrintHex, Tool::PrintDiamond, Tool::PrintYinYang,
    Tool::Wall, Tool::EvilWall, Tool::Flower, Tool::Candy, Tool::Clover, Tool::Mushroom,
    Tool::Permafrost, Tool::Rocklands, Tool::Maple, Tool::Birch, Tool::Lemon, Tool::Celestial,
    Tool::ArcaneDesert, Tool::Garlic, Tool::Paradox, Tool::SingularitySwamp, Tool::Wasteland,
    Tool::Heat, Tool::Cold, Tool::OreStone, Tool::OreOre, Tool::OreSilver, Tool::OreMythril,
    Tool::OreAdamant, Tool::OreGold, Tool::FruitBush, Tool::GoldenEgg, Tool::EtherealHarp,
    Tool::AlienMold, Tool::EvilComputer, Tool::RobotSanta, Tool::CrabBomb, Tool::MushSpores,
    Tool::CorruptedBrain, Tool::GoldenBrain, Tool::Monolith, Tool::Conway, Tool::Shield,
    Tool::Sleep, Tool::SmoothJazz, Tool::Powerup, Tool::DustBlack, Tool::DustWhite, Tool::DustRed,
    Tool::DustGold, Tool::DustBlue, Tool::DustPurple, Tool::RainGamma, Tool::RainOmega,
    Tool::RainDelta, Tool::RainLoot, Tool::Sponge, Tool::LifeEraser,
    Tool::AncientWall, Tool::WoodedWall, Tool::GreenWall, Tool::IronWall, Tool::LightWall,
    Tool::PrintSquares, Tool::PrintIsland, Tool::PrintAlien, Tool::PrintCrater,
    Tool::PrintLabyrinth, Tool::PrintSpiral, Tool::PrintStarFort, Tool::PrintCode,
    Tool::Pickaxe, Tool::Finger, Tool::Vortex, Tool::Paint, Tool::BorderBrush,
    Tool::Acid, Tool::AcidGeyser, Tool::CloudOfLife, Tool::Flick, Tool::ComputerChip,
    Tool::Spite, Tool::Friendship, Tool::WhisperOfWar, Tool::Discord,
    Tool::IceTower, Tool::FlameTower, Tool::AngleTower, Tool::Beehive,
    Tool::Biomass, Tool::Cybercore, Tool::LilPumpkin, Tool::SuperPumpkin,
];

impl Tool {
    pub fn label(self) -> &'static str {
        match self {
            Tool::Raise => "RAISE LAND",
            Tool::Lower => "LOWER LAND",
            Tool::Water => "WATER",
            Tool::Deep => "DEEP SEA",
            Tool::Sand => "SAND",
            Tool::Grass => "GRASS",
            Tool::Forest => "FOREST",
            Tool::Mountain => "MOUNTAIN",
            Tool::Snow => "SNOW",
            Tool::Lava => "LAVA",
            Tool::Road => "ROAD",
            Tool::Jungle => "JUNGLE",
            Tool::Savanna => "SAVANNA",
            Tool::Swamp => "SWAMP",
            Tool::Corrupted => "CORRUPTED",
            Tool::Enchanted => "ENCHANTED",
            Tool::Infernal => "INFERNAL",
            Tool::Crystal => "CRYSTAL",
            Tool::Human => "HUMANS",
            Tool::Elf => "ELVES",
            Tool::Dwarf => "DWARVES",
            Tool::Orc => "ORCS",
            Tool::Sheep => "SHEEP",
            Tool::Wolf => "WOLVES",
            Tool::Chicken => "CHICKENS",
            Tool::Cow => "COWS",
            Tool::Rabbit => "RABBITS",
            Tool::Bear => "BEARS",
            Tool::Fox => "FOXES",
            Tool::Unicorn => "UNICORNS",
            Tool::Fairy => "FAIRIES",
            Tool::Dragon => "DRAGON",
            Tool::Demon => "DEMON",
            Tool::ColdOne => "COLD ONES",
            Tool::Zombie => "ZOMBIE",
            Tool::Skeleton => "SKELETON",
            Tool::Bandit => "BANDITS",
            Tool::PlagueDoctor => "PLAGUE DOC",
            Tool::WhiteMage => "WHITE MAGE",
            Tool::EvilMage => "EVIL MAGE",
            Tool::Necromancer => "NECROMANCER",
            Tool::Snowman => "SNOWMAN",
            Tool::Ufo => "UFO",
            Tool::Crabzilla => "CRABZILLA",
            Tool::Lightning => "LIGHTNING",
            Tool::Rain => "RAIN",
            Tool::Fire => "FIRE",
            Tool::Meteor => "METEOR",
            Tool::Plague => "PLAGUE",
            Tool::Bless => "BLESS",
            Tool::Earthquake => "EARTHQUAKE",
            Tool::Tornado => "TORNADO",
            Tool::Volcano => "VOLCANO",
            Tool::AcidRain => "ACID RAIN",
            Tool::HeatRay => "HEAT RAY",
            Tool::WaterGeyser => "WATER GEYSER",
            Tool::LavaGeyser => "LAVA GEYSER",
            Tool::RainCloud => "RAIN CLOUD",
            Tool::ThunderCloud => "STORM CLOUD",
            Tool::HellCloud => "HELL CLOUD",
            Tool::AcidCloud => "ACID CLOUD",
            Tool::LavaCloud => "LAVA CLOUD",
            Tool::SnowCloud => "SNOW CLOUD",
            Tool::MagicCloud => "MAGIC CLOUD",
            Tool::AshCloud => "ASH CLOUD",
            Tool::RageCloud => "RAGE CLOUD",
            Tool::Fertilize => "FERTILIZE",
            Tool::TNT => "TNT",
            Tool::DelayedTNT => "DELAYED TNT",
            Tool::Grenade => "GRENADE",
            Tool::Bomb => "BOMB",
            Tool::NapalmBomb => "NAPALM BOMB",
            Tool::AtomicBomb => "ATOMIC BOMB",
            Tool::AntimatterBomb => "ANTIMATTER",
            Tool::TsarBomba => "TSAR BOMBA",
            Tool::Landmine => "LANDMINE",
            Tool::WaterBomb => "WATER BOMB",
            Tool::Fireworks => "FIREWORKS",
            Tool::Fuse => "FUSE",
            Tool::BowlingBall => "BOWLING BALL",
            Tool::Force => "FORCE",
            Tool::Magnet => "MAGNET",
            Tool::GreyGoo => "GREY GOO",
            Tool::Tumor => "TUMOR",
            Tool::ZombieInfection => "ZOMBIE VIRUS",
            Tool::Madness => "MADNESS",
            Tool::Curse => "CURSE",
            Tool::DivineLight => "DIVINE LIGHT",
            Tool::BloodRain => "BLOOD RAIN",
            Tool::CloneRain => "CLONE RAIN",
            Tool::Dispel => "DISPEL",
            Tool::InfinityCoin => "INFINITY COIN",
            Tool::LivingPlants => "LIVING PLANTS",
            Tool::LivingHouses => "LIVING HOUSES",
            Tool::Peace => "PEACE",
            Tool::War => "WAR",
            Tool::Unity => "UNITY",
            Tool::Inspire => "INSPIRE",
            Tool::Crown => "CROWN",
            Tool::Coffee => "COFFEE",
            Tool::Sickle => "SICKLE",
            Tool::Bucket => "BUCKET",
            Tool::Spade => "SPADE",
            Tool::Axe => "AXE",
            Tool::Demolish => "DEMOLISH",
            Tool::PrintHeart => "HEART",
            Tool::PrintStar => "STAR",
            Tool::PrintSkull => "SKULL",
            Tool::PrintHex => "HEXAGON",
            Tool::PrintDiamond => "DIAMOND",
            Tool::PrintYinYang => "YIN YANG",
            Tool::Wall => "STONE WALL",
            Tool::EvilWall => "EVIL WALL",
            Tool::Flower => "FLOWER",
            Tool::Candy => "CANDY",
            Tool::Clover => "CLOVER",
            Tool::Mushroom => "MUSHROOM",
            Tool::Permafrost => "PERMAFROST",
            Tool::Rocklands => "ROCKLANDS",
            Tool::Maple => "MAPLE",
            Tool::Birch => "BIRCH",
            Tool::Lemon => "LEMON",
            Tool::Celestial => "CELESTIAL",
            Tool::ArcaneDesert => "ARCANE DESERT",
            Tool::Garlic => "GARLIC",
            Tool::Paradox => "PARADOX",
            Tool::SingularitySwamp => "SINGULARITY",
            Tool::Wasteland => "WASTELAND",
            Tool::Heat => "HEAT",
            Tool::Cold => "COLD",
            Tool::OreStone => "STONE ORE",
            Tool::OreOre => "IRON ORE",
            Tool::OreSilver => "SILVER ORE",
            Tool::OreMythril => "MYTHRIL",
            Tool::OreAdamant => "ADAMANTINE",
            Tool::OreGold => "GOLD ORE",
            Tool::FruitBush => "FRUIT BUSH",
            Tool::GoldenEgg => "GOLDEN EGG",
            Tool::EtherealHarp => "ETHEREAL HARP",
            Tool::AlienMold => "ALIEN MOLD",
            Tool::EvilComputer => "EVIL COMPUTER",
            Tool::RobotSanta => "ROBOT SANTA",
            Tool::CrabBomb => "CRAB BOMB",
            Tool::MushSpores => "MUSH SPORES",
            Tool::CorruptedBrain => "EVIL BRAIN",
            Tool::GoldenBrain => "GOLD BRAIN",
            Tool::Monolith => "MONOLITH",
            Tool::Conway => "LIFE GAME",
            Tool::Shield => "SHIELD",
            Tool::Sleep => "SLEEP",
            Tool::SmoothJazz => "SMOOTH JAZZ",
            Tool::Powerup => "POWERUP",
            Tool::DustBlack => "BLACK DUST",
            Tool::DustWhite => "WHITE DUST",
            Tool::DustRed => "RED DUST",
            Tool::DustGold => "GOLD DUST",
            Tool::DustBlue => "BLUE DUST",
            Tool::DustPurple => "PURPLE DUST",
            Tool::RainGamma => "GAMMA RAIN",
            Tool::RainOmega => "OMEGA RAIN",
            Tool::RainDelta => "DELTA RAIN",
            Tool::RainLoot => "LOOT RAIN",
            Tool::Sponge => "SPONGE",
            Tool::LifeEraser => "LIFE ERASER",
            Tool::AncientWall => "ANCIENT WALL",
            Tool::WoodedWall => "WOODED WALL",
            Tool::GreenWall => "GREEN WALL",
            Tool::IronWall => "IRON WALL",
            Tool::LightWall => "WALL OF LIGHT",
            Tool::PrintSquares => "SQUARES",
            Tool::PrintIsland => "ISLAND",
            Tool::PrintAlien => "ALIEN DRAWING",
            Tool::PrintCrater => "CRATER",
            Tool::PrintLabyrinth => "LABYRINTH",
            Tool::PrintSpiral => "SPIRAL",
            Tool::PrintStarFort => "STAR FORT",
            Tool::PrintCode => "CODE",
            Tool::Pickaxe => "PICKAXE",
            Tool::Finger => "FINGER",
            Tool::Vortex => "VORTEX",
            Tool::Paint => "PAINT",
            Tool::BorderBrush => "BORDER BRUSH",
            Tool::Acid => "ACID",
            Tool::AcidGeyser => "ACID GEYSER",
            Tool::CloudOfLife => "CLOUD OF LIFE",
            Tool::Flick => "FLICK",
            Tool::ComputerChip => "COMPUTER CHIP",
            Tool::Spite => "SPITE",
            Tool::Friendship => "FRIENDSHIP",
            Tool::WhisperOfWar => "WHISPER OF WAR",
            Tool::Discord => "DISCORD",
            Tool::IceTower => "ICE TOWER",
            Tool::FlameTower => "FLAME TOWER",
            Tool::AngleTower => "ANGLE TOWER",
            Tool::Beehive => "BEEHIVE",
            Tool::Biomass => "BIOMASS",
            Tool::Cybercore => "CYBERCORE",
            Tool::LilPumpkin => "LIL PUMPKIN",
            Tool::SuperPumpkin => "SUPER PUMPKIN",
        }
    }

    /// True for powers added in the extra pages.
    pub fn is_extra(self) -> bool {
        (self as usize) >= (Tool::Sickle as usize)
    }

    pub fn desc(self) -> &'static str {
        match self {
            Tool::Raise => "Push new land up from the sea.",
            Tool::Lower => "Sink land back into the water.",
            Tool::Water => "Flood the area with shallow sea.",
            Tool::Deep => "Drown the area in deep ocean.",
            Tool::Sand => "Turn the ground into warm sand.",
            Tool::Grass => "Cover the ground with green grass.",
            Tool::Forest => "Cover open land with trees.",
            Tool::Mountain => "Raise rocky peaks with snowy tops.",
            Tool::Snow => "Freeze the ground under snow.",
            Tool::Lava => "Pour molten rock on the land.",
            Tool::Road => "Lay a stone road across the ground.",
            Tool::Jungle => "Grow a hot jungle biome.",
            Tool::Savanna => "Grow a dry savanna biome.",
            Tool::Swamp => "Grow a murky swamp biome.",
            Tool::Corrupted => "Spread a dark corrupted biome.",
            Tool::Enchanted => "Spread a sparkling enchanted biome.",
            Tool::Infernal => "Spread a burning infernal biome.",
            Tool::Crystal => "Spread a pale crystal biome.",
            Tool::Human => "Plant a human village. It becomes a kingdom.",
            Tool::Elf => "Plant an elven village. It becomes a kingdom.",
            Tool::Dwarf => "Plant a dwarven village. It becomes a kingdom.",
            Tool::Orc => "Plant an orcish village. It becomes a kingdom.",
            Tool::Sheep => "Release a flock of sheep on the land.",
            Tool::Wolf => "Release hungry wolves. They hunt sheep and people.",
            Tool::Chicken => "Release a flock of chickens.",
            Tool::Cow => "Release a herd of cows.",
            Tool::Rabbit => "Release a bunch of rabbits.",
            Tool::Bear => "Release a hungry bear.",
            Tool::Fox => "Release a clever fox.",
            Tool::Unicorn => "Release a magic unicorn.",
            Tool::Fairy => "Release a tiny healing fairy.",
            Tool::Dragon => "Release a dragon that burns the land.",
            Tool::Demon => "Release a demon from the fire.",
            Tool::ColdOne => "Release a cold one from the ice.",
            Tool::Zombie => "Raise one walking zombie.",
            Tool::Skeleton => "Raise one skeleton.",
            Tool::Bandit => "Release a bandit with a bomb.",
            Tool::PlagueDoctor => "Release a plague doctor.",
            Tool::WhiteMage => "Release a white mage.",
            Tool::EvilMage => "Release an evil mage.",
            Tool::Necromancer => "Release a necromancer.",
            Tool::Snowman => "Build a snowman.",
            Tool::Ufo => "Send a UFO to abduct creatures.",
            Tool::Crabzilla => "Release the giant Crabzilla.",
            Tool::Lightning => "Call down a bolt that starts fires.",
            Tool::Rain => "Douse fire, cool lava and green the land.",
            Tool::Fire => "Set trees and buildings ablaze.",
            Tool::Meteor => "Blast a crater of lava and ash.",
            Tool::Plague => "Infect nearby creatures with a deadly illness.",
            Tool::Bless => "Heal creatures, cure plague and restore burnt land.",
            Tool::Earthquake => "Shake the ground and crack the land.",
            Tool::Tornado => "A spinning wind that throws things away.",
            Tool::Volcano => "Raise a volcano that pours out lava.",
            Tool::AcidRain => "Burn the land with acid rain.",
            Tool::HeatRay => "Heat the ground until it melts.",
            Tool::WaterGeyser => "Blast a geyser of water into the air.",
            Tool::LavaGeyser => "Blast a geyser of lava into the air.",
            Tool::RainCloud => "Drop rain on a wide area.",
            Tool::ThunderCloud => "Call a storm cloud with many bolts.",
            Tool::HellCloud => "Rain fire on the land.",
            Tool::AcidCloud => "Rain burning acid on the land.",
            Tool::LavaCloud => "Rain lava on the land.",
            Tool::SnowCloud => "Cover the land with snow.",
            Tool::MagicCloud => "Bless creatures and grow enchanted land.",
            Tool::AshCloud => "Rain ash and poison on the land.",
            Tool::RageCloud => "Drive creatures mad with rage.",
            Tool::Fertilize => "Grow trees that match the biome.",
            Tool::TNT => "Small blast that sets things on fire.",
            Tool::DelayedTNT => "A ticking bomb that bursts after a moment.",
            Tool::Grenade => "Throw a small bomb.",
            Tool::Bomb => "Drop a normal bomb.",
            Tool::NapalmBomb => "A bomb that spreads fire over the area.",
            Tool::AtomicBomb => "Drop a huge bomb from the sky.",
            Tool::AntimatterBomb => "Erase the land and turn it into deep sea.",
            Tool::TsarBomba => "The biggest bomb. It can destroy the world.",
            Tool::Landmine => "A mine that blasts creatures who step on it.",
            Tool::WaterBomb => "A bomb that bursts on the ground.",
            Tool::Fireworks => "Light up the sky with sparks.",
            Tool::Fuse => "A burning spark that sets fire to fuel.",
            Tool::BowlingBall => "A heavy ball that rolls over the land.",
            Tool::Force => "Push creatures away from the point.",
            Tool::Magnet => "Pull creatures toward the point.",
            Tool::GreyGoo => "A hungry goo that eats the land.",
            Tool::Tumor => "Grow a fleshy tumor that spawns monsters.",
            Tool::ZombieInfection => "Turn creatures into zombies.",
            Tool::Madness => "Make creatures mad and violent.",
            Tool::Curse => "Curse creatures: weaker and slower.",
            Tool::DivineLight => "Heal creatures and clean the land.",
            Tool::BloodRain => "Heal every creature in the area.",
            Tool::CloneRain => "Copy creatures in the area.",
            Tool::Dispel => "Remove spells and status effects.",
            Tool::InfinityCoin => "Erase half of all creatures in the world.",
            Tool::LivingPlants => "Make plants come alive and attack.",
            Tool::LivingHouses => "Make buildings come alive.",
            Tool::Peace => "Force peace on the nearest kingdom.",
            Tool::War => "Start a war between the nearest kingdoms.",
            Tool::Unity => "Make the nearest kingdoms allies.",
            Tool::Inspire => "Make the nearest village rebel and form a kingdom.",
            Tool::Crown => "Crown the nearest person as king.",
            Tool::Coffee => "Energize nearby creatures with coffee.",
            Tool::Sickle => "Mow down grass and bushes to open ground.",
            Tool::Sponge => "Clear burnt ground, ruins and fires.",
            Tool::LifeEraser => "Remove all creatures and trees in the area.",
            Tool::Bucket => "Scoop up water and leave wet sand behind.",
            Tool::Spade => "Strip the biome away and leave plain soil.",
            Tool::Axe => "Fell trees in the brush area.",
            Tool::Demolish => "Remove buildings and roads from the land.",
            Tool::PrintHeart => "Stamp a heart of your last terrain.",
            Tool::PrintStar => "Stamp a star of your last terrain.",
            Tool::PrintSkull => "Stamp a skull of your last terrain.",
            Tool::PrintHex => "Stamp a hexagon of your last terrain.",
            Tool::PrintDiamond => "Stamp a diamond of your last terrain.",
            Tool::PrintYinYang => "Stamp a yin yang of your last terrain.",
            Tool::Wall => "Build a stone wall across the brush.",
            Tool::EvilWall => "Raise a dark wall that harms the living.",
            Tool::Flower => "Cover the land with bright flower fields.",
            Tool::Candy => "Turn the land into sweet candy land.",
            Tool::Clover => "Cover the land with lucky clover.",
            Tool::Mushroom => "Grow strange mushroom land.",
            Tool::Permafrost => "Freeze the ground into hard permafrost.",
            Tool::Rocklands => "Cover the land with bare rock.",
            Tool::Maple => "Plant red maple woods.",
            Tool::Birch => "Plant white birch woods.",
            Tool::Lemon => "Plant lemon groves.",
            Tool::Celestial => "Paint the land with holy light.",
            Tool::ArcaneDesert => "Spread a desert full of wild magic.",
            Tool::Garlic => "Plant smelly garlic fields.",
            Tool::Paradox => "Bend the land into a paradox.",
            Tool::SingularitySwamp => "Open a swamp that bends all rules.",
            Tool::Wasteland => "Turn the land into dry wasteland.",
            Tool::Heat => "Warm the land. Melt snow and dry swamps.",
            Tool::Cold => "Chill the land. Freeze ground and water.",
            Tool::OreStone => "Place stone veins in the rock.",
            Tool::OreOre => "Place iron veins in the rock.",
            Tool::OreSilver => "Place silver veins in the rock.",
            Tool::OreMythril => "Place mythril veins in the rock.",
            Tool::OreAdamant => "Place adamantine veins in the rock.",
            Tool::OreGold => "Place gold veins in the rock.",
            Tool::FruitBush => "Plant fruit bushes that feed towns.",
            Tool::GoldenEgg => "Place a golden egg that makes gold.",
            Tool::EtherealHarp => "Place a harp that heals and calms.",
            Tool::AlienMold => "Place mold that corrupts the land.",
            Tool::EvilComputer => "Place a computer that spreads madness.",
            Tool::RobotSanta => "Call Robot Santa with gifts and snow.",
            Tool::CrabBomb => "Drop a bomb that wakes Crabzilla.",
            Tool::MushSpores => "Burst spores that grow mushroom land.",
            Tool::CorruptedBrain => "Place a dark brain that twists minds.",
            Tool::GoldenBrain => "Place a gold brain that teaches folk.",
            Tool::Monolith => "Place a monolith that evolves nearby animals into peoples.",
            Tool::Conway => "Run a step of the game of life on the land.",
            Tool::Shield => "Shield nearby creatures from harm.",
            Tool::Sleep => "Put nearby creatures to sleep.",
            Tool::SmoothJazz => "Calm angry creatures with smooth jazz.",
            Tool::Powerup => "Give nearby creatures a burst of power.",
            Tool::DustBlack => "Dust that wipes memory and old grudges.",
            Tool::DustWhite => "Dust that gives folk a brand new tongue.",
            Tool::DustRed => "Dust that breaks clan ties.",
            Tool::DustGold => "Dust that claims land for the nearest kingdom.",
            Tool::DustBlue => "Dust that gives folk a brand new culture.",
            Tool::DustPurple => "Dust that gives folk a brand new faith.",
            Tool::RainGamma => "Rain that mutates creatures with odd traits.",
            Tool::RainOmega => "Rain that burns and drives folk mad.",
            Tool::RainDelta => "Rain that heals, blesses and feeds the land.",
            Tool::RainLoot => "Rain of coins and useful items.",
            Tool::AncientWall => "Raise an old stone wall across the brush.",
            Tool::WoodedWall => "Raise a thick wall of living wood.",
            Tool::GreenWall => "Raise a green wall of vines and leaves.",
            Tool::IronWall => "Raise a strong iron wall.",
            Tool::LightWall => "Raise a shining wall of light.",
            Tool::PrintSquares => "Stamp a pattern of squares.",
            Tool::PrintIsland => "Stamp an island shape.",
            Tool::PrintAlien => "Stamp an alien drawing.",
            Tool::PrintCrater => "Stamp a crater shape.",
            Tool::PrintLabyrinth => "Stamp a labyrinth pattern.",
            Tool::PrintSpiral => "Stamp a spiral pattern.",
            Tool::PrintStarFort => "Stamp a star fort shape.",
            Tool::PrintCode => "Stamp a block of code marks.",
            Tool::Pickaxe => "Break mountains and hills into sand and grass.",
            Tool::Finger => "Push land up with one giant finger.",
            Tool::Vortex => "Pull nearby creatures into a spinning vortex.",
            Tool::Paint => "Paint the land with your last terrain.",
            Tool::BorderBrush => "Claim land for the nearest city.",
            Tool::Acid => "Burn creatures and plants with acid.",
            Tool::AcidGeyser => "Blast acid into the air.",
            Tool::CloudOfLife => "Heal and bless life under a pale cloud.",
            Tool::Flick => "Flick nearby creatures away.",
            Tool::ComputerChip => "Plant a chip that crystalizes the land.",
            Tool::Spite => "Make the nearest kingdoms dislike each other.",
            Tool::Friendship => "Make the nearest kingdoms like each other.",
            Tool::WhisperOfWar => "Whisper war between the nearest kingdoms.",
            Tool::Discord => "Make the nearest city angry and disloyal.",
            Tool::IceTower => "Place a tower that spawns cold ones and freezes the ground.",
            Tool::FlameTower => "Place a tower that spawns demons and shoots fireballs.",
            Tool::AngleTower => "Place a tower that spawns angles and strikes the wicked.",
            Tool::Beehive => "Place a hive that spawns bees.",
            Tool::Biomass => "Grow living biomass that makes bioblobs.",
            Tool::Cybercore => "Place a core that makes assimilators.",
            Tool::LilPumpkin => "Spawn small mischievous pumpkins.",
            Tool::SuperPumpkin => "Place a giant pumpkin that makes lil pumpkins.",
        }
    }

    pub fn category(self) -> ToolCategory {
        match self {
            Tool::Raise
            | Tool::Lower
            | Tool::Water
            | Tool::Deep
            | Tool::Sand
            | Tool::Grass
            | Tool::Forest
            | Tool::Mountain
            | Tool::Snow
            | Tool::Lava
            | Tool::Road
            | Tool::Jungle
            | Tool::Savanna
            | Tool::Swamp
            | Tool::Corrupted
            | Tool::Enchanted
            | Tool::Infernal
            | Tool::Crystal => ToolCategory::Terrain,
            Tool::Human
            | Tool::Elf
            | Tool::Dwarf
            | Tool::Orc
            | Tool::Sheep
            | Tool::Wolf
            | Tool::Chicken
            | Tool::Cow
            | Tool::Rabbit
            | Tool::Bear
            | Tool::Fox
            | Tool::Unicorn
            | Tool::Fairy
            | Tool::Dragon
            | Tool::Demon
            | Tool::ColdOne
            | Tool::Zombie
            | Tool::Skeleton
            | Tool::Bandit
            | Tool::PlagueDoctor
            | Tool::WhiteMage
            | Tool::EvilMage
            | Tool::Necromancer
            | Tool::Snowman
            | Tool::Ufo
            | Tool::Crabzilla => ToolCategory::Life,
            Tool::Lightning
            | Tool::Rain
            | Tool::Fire
            | Tool::Meteor
            | Tool::Plague
            | Tool::Bless
            | Tool::Earthquake
            | Tool::Tornado
            | Tool::Volcano
            | Tool::AcidRain
            | Tool::HeatRay
            | Tool::WaterGeyser
            | Tool::LavaGeyser
            | Tool::RainCloud
            | Tool::ThunderCloud
            | Tool::HellCloud
            | Tool::AcidCloud
            | Tool::LavaCloud
            | Tool::SnowCloud
            | Tool::MagicCloud
            | Tool::AshCloud
            | Tool::RageCloud
            | Tool::Fertilize => ToolCategory::Nature,
            Tool::TNT
            | Tool::DelayedTNT
            | Tool::Grenade
            | Tool::Bomb
            | Tool::NapalmBomb
            | Tool::AtomicBomb
            | Tool::AntimatterBomb
            | Tool::TsarBomba
            | Tool::Landmine
            | Tool::WaterBomb
            | Tool::Fireworks
            | Tool::Fuse
            | Tool::BowlingBall
            | Tool::Force
            | Tool::Magnet
            | Tool::GreyGoo
            | Tool::Tumor
            | Tool::ZombieInfection
            | Tool::Madness
            | Tool::Curse
            | Tool::DivineLight
            | Tool::BloodRain
            | Tool::CloneRain
            | Tool::Dispel
            | Tool::InfinityCoin
            | Tool::LivingPlants
            | Tool::LivingHouses => ToolCategory::Chaos,
            Tool::Sickle
            | Tool::Bucket
            | Tool::Spade
            | Tool::Axe
            | Tool::Demolish
            | Tool::PrintHeart
            | Tool::PrintStar
            | Tool::PrintSkull
            | Tool::PrintHex
            | Tool::PrintDiamond
            | Tool::PrintYinYang
            | Tool::Wall
            | Tool::EvilWall
            | Tool::Flower
            | Tool::Candy
            | Tool::Clover
            | Tool::Mushroom
            | Tool::Permafrost
            | Tool::Rocklands
            | Tool::Maple
            | Tool::Birch
            | Tool::Lemon
            | Tool::Celestial
            | Tool::ArcaneDesert
            | Tool::Garlic
            | Tool::Paradox
            | Tool::SingularitySwamp
            | Tool::Wasteland => ToolCategory::Terrain,
            Tool::Sponge
            | Tool::Vortex
            | Tool::Acid
            | Tool::AcidGeyser
            | Tool::CloudOfLife => ToolCategory::Nature,
            Tool::AncientWall
            | Tool::WoodedWall
            | Tool::GreenWall
            | Tool::IronWall
            | Tool::LightWall
            | Tool::PrintSquares
            | Tool::PrintIsland
            | Tool::PrintAlien
            | Tool::PrintCrater
            | Tool::PrintLabyrinth
            | Tool::PrintSpiral
            | Tool::PrintStarFort
            | Tool::PrintCode
            | Tool::Pickaxe
            | Tool::Finger
            | Tool::Paint
            | Tool::BorderBrush => ToolCategory::Terrain,
            Tool::Flick | Tool::ComputerChip => ToolCategory::Chaos,
            Tool::LifeEraser => ToolCategory::Chaos,
            Tool::Heat
            | Tool::Cold
            | Tool::OreStone
            | Tool::OreOre
            | Tool::OreSilver
            | Tool::OreMythril
            | Tool::OreAdamant
            | Tool::OreGold
            | Tool::FruitBush => ToolCategory::Nature,
            Tool::GoldenEgg
            | Tool::EtherealHarp
            | Tool::AlienMold
            | Tool::EvilComputer
            | Tool::RobotSanta
            | Tool::CrabBomb
            | Tool::MushSpores
            | Tool::CorruptedBrain
            |             Tool::GoldenBrain
            | Tool::Monolith
            | Tool::Conway
            | Tool::Biomass
            | Tool::Cybercore => ToolCategory::Chaos,
            Tool::IceTower
            | Tool::FlameTower
            | Tool::AngleTower
            | Tool::Beehive
            | Tool::LilPumpkin
            | Tool::SuperPumpkin => ToolCategory::Life,
            _ => ToolCategory::Other,
        }
    }

    pub fn icon(self) -> usize {
        match self {
            Tool::Raise => 0,
            Tool::Lower => 1,
            Tool::Water => 2,
            Tool::Sand => 3,
            Tool::Forest => 4,
            Tool::Mountain => 5,
            Tool::Human => 6,
            Tool::Elf => 7,
            Tool::Dwarf => 8,
            Tool::Orc => 9,
            Tool::Sheep => 10,
            Tool::Wolf => 11,
            Tool::Lightning => 12,
            Tool::Rain => 13,
            Tool::Fire => 14,
            Tool::Meteor => 15,
            Tool::Plague => 16,
            Tool::Bless => 17,
            Tool::Deep => 18,
            Tool::Grass => 19,
            Tool::Snow => 20,
            Tool::Lava => 21,
            Tool::Road => 22,
            Tool::Jungle => 23,
            Tool::Savanna => 24,
            Tool::Swamp => 25,
            Tool::Corrupted => 26,
            Tool::Enchanted => 27,
            Tool::Infernal => 28,
            Tool::Crystal => 29,
            Tool::Earthquake
            | Tool::Tornado
            | Tool::Volcano
            | Tool::AcidRain
            | Tool::HeatRay
            | Tool::WaterGeyser
            | Tool::LavaGeyser
            | Tool::RainCloud
            | Tool::ThunderCloud
            | Tool::HellCloud
            | Tool::AcidCloud
            | Tool::LavaCloud
            | Tool::SnowCloud
            | Tool::MagicCloud
            | Tool::AshCloud
            | Tool::RageCloud
            | Tool::Fertilize => 30 + (self as usize - Tool::Earthquake as usize),
            Tool::TNT
            | Tool::DelayedTNT
            | Tool::Grenade
            | Tool::Bomb
            | Tool::NapalmBomb
            | Tool::AtomicBomb
            | Tool::AntimatterBomb
            | Tool::TsarBomba
            | Tool::Landmine
            | Tool::WaterBomb
            | Tool::Fireworks
            | Tool::Fuse
            | Tool::BowlingBall
            | Tool::Force
            | Tool::Magnet
            | Tool::GreyGoo
            | Tool::Tumor
            | Tool::ZombieInfection
            | Tool::Madness
            | Tool::Curse
            | Tool::DivineLight
            | Tool::BloodRain
            | Tool::CloneRain
            | Tool::Dispel
            | Tool::InfinityCoin
            | Tool::LivingPlants
            | Tool::LivingHouses => 47 + (self as usize - Tool::TNT as usize),
            Tool::Peace | Tool::War | Tool::Unity | Tool::Inspire | Tool::Crown | Tool::Coffee => {
                74 + (self as usize - Tool::Peace as usize)
            }
            Tool::IceTower => Tool::ColdOne.icon(),
            Tool::FlameTower => Tool::Demon.icon(),
            Tool::AngleTower => Tool::WhiteMage.icon(),
            Tool::Beehive => Tool::Fairy.icon(),
            Tool::Biomass => Tool::Tumor.icon(),
            Tool::Cybercore => Tool::EvilComputer.icon(),
            Tool::LilPumpkin | Tool::SuperPumpkin => Tool::RobotSanta.icon(),
            Tool::AncientWall | Tool::WoodedWall | Tool::GreenWall | Tool::IronWall | Tool::LightWall => {
                Tool::Wall.icon()
            }
            Tool::PrintSquares => Tool::PrintHex.icon(),
            Tool::PrintIsland => Tool::PrintDiamond.icon(),
            Tool::PrintAlien => Tool::PrintSkull.icon(),
            Tool::PrintCrater => Tool::PrintYinYang.icon(),
            Tool::PrintLabyrinth => Tool::PrintHex.icon(),
            Tool::PrintSpiral => Tool::PrintYinYang.icon(),
            Tool::PrintStarFort => Tool::PrintStar.icon(),
            Tool::PrintCode => Tool::PrintDiamond.icon(),
            Tool::Pickaxe => Tool::Axe.icon(),
            Tool::Finger => Tool::Raise.icon(),
            Tool::Vortex => Tool::Tornado.icon(),
            Tool::Paint => Tool::Fertilize.icon(),
            Tool::BorderBrush => Tool::DustGold.icon(),
            Tool::Acid => Tool::AcidRain.icon(),
            Tool::AcidGeyser => Tool::WaterGeyser.icon(),
            Tool::CloudOfLife => Tool::MagicCloud.icon(),
            Tool::Flick => Tool::Force.icon(),
            Tool::ComputerChip => Tool::EvilComputer.icon(),
            Tool::Spite => Tool::Curse.icon(),
            Tool::Friendship => Tool::Peace.icon(),
            Tool::WhisperOfWar => Tool::War.icon(),
            Tool::Discord => Tool::Madness.icon(),
            t if t.is_extra() => 80 + (t as usize - Tool::Sickle as usize),
            _ => 0,
        }
    }

    /// Species spawned by this power, if any.
    pub fn spawn_kind(self) -> Option<CreatureKind> {
        Some(match self {
            Tool::Human => CreatureKind::Human,
            Tool::Elf => CreatureKind::Elf,
            Tool::Dwarf => CreatureKind::Dwarf,
            Tool::Orc => CreatureKind::Orc,
            Tool::Sheep => CreatureKind::Sheep,
            Tool::Wolf => CreatureKind::Wolf,
            Tool::Chicken => CreatureKind::Chicken,
            Tool::Cow => CreatureKind::Cow,
            Tool::Rabbit => CreatureKind::Rabbit,
            Tool::Bear => CreatureKind::Bear,
            Tool::Fox => CreatureKind::Fox,
            Tool::Unicorn => CreatureKind::Unicorn,
            Tool::Fairy => CreatureKind::Fairy,
            Tool::Dragon => CreatureKind::Dragon,
            Tool::Demon => CreatureKind::Demon,
            Tool::ColdOne => CreatureKind::ColdOne,
            Tool::Zombie => CreatureKind::Zombie,
            Tool::Skeleton => CreatureKind::Skeleton,
            Tool::Bandit => CreatureKind::Bandit,
            Tool::PlagueDoctor => CreatureKind::PlagueDoctor,
            Tool::WhiteMage => CreatureKind::WhiteMage,
            Tool::EvilMage => CreatureKind::EvilMage,
            Tool::Necromancer => CreatureKind::Necromancer,
            Tool::Snowman => CreatureKind::Snowman,
            Tool::Ufo => CreatureKind::Ufo,
            Tool::Crabzilla => CreatureKind::Crabzilla,
            _ => return None,
        })
    }

    /// Village tools act once per click. Everything else can be painted by holding.
    pub fn repeatable(self) -> bool {
        !matches!(
            self,
            Tool::Human
                | Tool::Elf
                | Tool::Dwarf
                | Tool::Orc
                | Tool::Sheep
                | Tool::Wolf
                | Tool::DelayedTNT
                | Tool::Grenade
                | Tool::Bomb
                | Tool::NapalmBomb
                | Tool::AtomicBomb
                | Tool::AntimatterBomb
                | Tool::TsarBomba
                | Tool::Landmine
                | Tool::WaterBomb
                | Tool::BowlingBall
                | Tool::GreyGoo
                | Tool::Tumor
                | Tool::InfinityCoin
                | Tool::CloneRain
                | Tool::Peace
                | Tool::War
                | Tool::Unity
                | Tool::Inspire
                | Tool::Crown
                | Tool::PrintHeart
                | Tool::PrintStar
                | Tool::PrintSkull
                | Tool::PrintHex
                | Tool::PrintDiamond
                | Tool::PrintYinYang
                | Tool::PrintSquares
                | Tool::PrintIsland
                | Tool::PrintAlien
                | Tool::PrintCrater
                | Tool::PrintLabyrinth
                | Tool::PrintSpiral
                | Tool::PrintStarFort
                | Tool::PrintCode
                | Tool::Spite
                | Tool::Friendship
                | Tool::WhisperOfWar
                | Tool::Discord
                | Tool::GoldenEgg
                | Tool::EtherealHarp
                | Tool::AlienMold
                | Tool::EvilComputer
                | Tool::RobotSanta
                | Tool::CrabBomb
                | Tool::MushSpores
                | Tool::CorruptedBrain
                | Tool::GoldenBrain
                | Tool::Monolith
                | Tool::Conway
                | Tool::IceTower
                | Tool::FlameTower
                | Tool::AngleTower
                | Tool::Beehive
                | Tool::Biomass
                | Tool::Cybercore
                | Tool::LilPumpkin
                | Tool::SuperPumpkin
        )
    }

    pub fn repeat_delay(self) -> f32 {
        match self.category() {
            ToolCategory::Terrain => 0.07,
            ToolCategory::Nature => 0.22,
            ToolCategory::Chaos => 0.30,
            ToolCategory::Other => 0.40,
            ToolCategory::Life => 0.25,
        }
    }

    /// Radius in cells used for the cursor ring and for the effect.
    pub fn effect_radius(self, brush: i32) -> f32 {
        let b = brush.clamp(1, 10) as f32;
        match self {
            Tool::Human | Tool::Elf | Tool::Dwarf | Tool::Orc | Tool::Sheep | Tool::Wolf => 1.25,
            Tool::RainCloud
            | Tool::ThunderCloud
            | Tool::HellCloud
            | Tool::AcidCloud
            | Tool::LavaCloud
            | Tool::SnowCloud
            | Tool::MagicCloud
            | Tool::AshCloud
            | Tool::RageCloud => b * 1.4 + 0.5,
            Tool::Earthquake | Tool::Tornado | Tool::Volcano | Tool::AcidRain => b * 1.2 + 0.5,
            Tool::Peace
            | Tool::War
            | Tool::Unity
            | Tool::Inspire
            | Tool::Crown
            | Tool::Spite
            | Tool::Friendship
            | Tool::WhisperOfWar
            | Tool::Discord => 1.0,
            Tool::CloudOfLife => b * 1.4 + 0.5,
            _ => b + 0.25,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Terrain {
    DeepWater,
    Water,
    Shallow,
    Sand,
    Grass,
    Forest,
    Hills,
    Mountain,
    Snow,
    Lava,
    Ash,
    Savanna,
    Jungle,
    Swamp,
    Corrupted,
    Enchanted,
    Infernal,
    Crystal,
    Flower,
    Candy,
    Clover,
    Mushroom,
    Permafrost,
    Rocklands,
    Maple,
    Birch,
    Lemon,
    Celestial,
    ArcaneDesert,
    Garlic,
    Paradox,
    SingularitySwamp,
    Wasteland,
}

pub const ALL_BIOMES: [Terrain; 15] = [
    Terrain::Flower,
    Terrain::Candy,
    Terrain::Clover,
    Terrain::Mushroom,
    Terrain::Permafrost,
    Terrain::Rocklands,
    Terrain::Maple,
    Terrain::Birch,
    Terrain::Lemon,
    Terrain::Celestial,
    Terrain::ArcaneDesert,
    Terrain::Garlic,
    Terrain::Paradox,
    Terrain::SingularitySwamp,
    Terrain::Wasteland,
];

impl Terrain {
    pub fn name(self) -> &'static str {
        match self {
            Terrain::DeepWater => "DEEP SEA",
            Terrain::Water => "SEA",
            Terrain::Shallow => "SHALLOWS",
            Terrain::Sand => "SAND",
            Terrain::Grass => "GRASSLAND",
            Terrain::Forest => "FOREST",
            Terrain::Hills => "HILLS",
            Terrain::Mountain => "MOUNTAINS",
            Terrain::Snow => "SNOWCAP",
            Terrain::Lava => "LAVA",
            Terrain::Ash => "ASH",
            Terrain::Savanna => "SAVANNA",
            Terrain::Jungle => "JUNGLE",
            Terrain::Swamp => "SWAMP",
            Terrain::Corrupted => "CORRUPTED LAND",
            Terrain::Enchanted => "ENCHANTED LAND",
            Terrain::Infernal => "INFERNAL LAND",
            Terrain::Crystal => "CRYSTAL LAND",
            Terrain::Flower => "FLOWER FIELDS",
            Terrain::Candy => "CANDY LAND",
            Terrain::Clover => "CLOVER FIELDS",
            Terrain::Mushroom => "MUSHROOM LAND",
            Terrain::Permafrost => "PERMAFROST",
            Terrain::Rocklands => "ROCKLANDS",
            Terrain::Maple => "MAPLE WOODS",
            Terrain::Birch => "BIRCH WOODS",
            Terrain::Lemon => "LEMON GROVES",
            Terrain::Celestial => "CELESTIAL LAND",
            Terrain::ArcaneDesert => "ARCANE DESERT",
            Terrain::Garlic => "GARLIC FIELDS",
            Terrain::Paradox => "PARADOX LAND",
            Terrain::SingularitySwamp => "SINGULARITY SWAMP",
            Terrain::Wasteland => "WASTELAND",
        }
    }

    /// Food multiplier for cities on this land.
    pub fn fertility(self) -> f32 {
        match self {
            Terrain::Grass | Terrain::Forest | Terrain::Flower | Terrain::Clover | Terrain::Maple
            | Terrain::Birch | Terrain::Lemon => 1.15,
            Terrain::Jungle | Terrain::Savanna => 1.05,
            Terrain::Swamp | Terrain::Mushroom | Terrain::Garlic => 1.0,
            Terrain::Permafrost | Terrain::Rocklands | Terrain::Wasteland | Terrain::ArcaneDesert => {
                0.75
            }
            Terrain::Candy | Terrain::Enchanted | Terrain::Celestial => 1.1,
            Terrain::Corrupted | Terrain::Infernal | Terrain::Paradox | Terrain::Crystal => 0.9,
            Terrain::SingularitySwamp => 0.85,
            _ => 1.0,
        }
    }

    pub fn is_water(self) -> bool {
        matches!(self, Terrain::DeepWater | Terrain::Water | Terrain::Shallow)
    }

    /// Creatures can walk here.
    pub fn is_walkable(self) -> bool {
        matches!(
            self,
            Terrain::Sand
                | Terrain::Grass
                | Terrain::Forest
                | Terrain::Hills
                | Terrain::Ash
                | Terrain::Savanna
                | Terrain::Jungle
                | Terrain::Swamp
                | Terrain::Corrupted
                | Terrain::Enchanted
                | Terrain::Infernal
                | Terrain::Crystal
                | Terrain::Flower
                | Terrain::Candy
                | Terrain::Clover
                | Terrain::Mushroom
                | Terrain::Permafrost
                | Terrain::Rocklands
                | Terrain::Maple
                | Terrain::Birch
                | Terrain::Lemon
                | Terrain::Celestial
                | Terrain::ArcaneDesert
                | Terrain::Garlic
                | Terrain::Paradox
                | Terrain::SingularitySwamp
                | Terrain::Wasteland
        )
    }

    /// True for the spreadable land biomes added on top of grass and forest.
    pub fn is_biome(self) -> bool {
        matches!(
            self,
            Terrain::Savanna
                | Terrain::Jungle
                | Terrain::Swamp
                | Terrain::Corrupted
                | Terrain::Enchanted
                | Terrain::Infernal
                | Terrain::Crystal
                | Terrain::Flower
                | Terrain::Candy
                | Terrain::Clover
                | Terrain::Mushroom
                | Terrain::Permafrost
                | Terrain::Rocklands
                | Terrain::Maple
                | Terrain::Birch
                | Terrain::Lemon
                | Terrain::Celestial
                | Terrain::ArcaneDesert
                | Terrain::Garlic
                | Terrain::Paradox
                | Terrain::SingularitySwamp
                | Terrain::Wasteland
        )
    }

    /// A city can claim and build here.
    pub fn is_buildable(self) -> bool {
        self.is_walkable()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Structure {
    None,
    Road,
    House,
    Farm,
    TownHall,
    Ruin,
    Bonfire,
    Well,
    Temple,
    Library,
    Barracks,
    Watchtower,
    Market,
    Mine,
    Dock,
    Windmill,
    Statue,
    School,
    Wall,
    EvilWall,
    Bush,
    ConstructionSite,
    Tent,
    TrainingDummy,
    Stockpile,
    FireproofStockpile,
    AcidproofStockpile,
    Abandoned,
}

pub const AMEN_COUNT: usize = 14;
pub const AMEN_BONFIRE: usize = 0;
pub const AMEN_WELL: usize = 1;
pub const AMEN_TEMPLE: usize = 2;
pub const AMEN_LIBRARY: usize = 3;
pub const AMEN_BARRACKS: usize = 4;
pub const AMEN_WATCHTOWER: usize = 5;
pub const AMEN_MARKET: usize = 6;
pub const AMEN_MINE: usize = 7;
pub const AMEN_DOCK: usize = 8;
pub const AMEN_WINDMILL: usize = 9;
pub const AMEN_STATUE: usize = 10;
pub const AMEN_SCHOOL: usize = 11;
pub const AMEN_DUMMY: usize = 12;
pub const AMEN_STOCKPILE: usize = 13;

impl Structure {
    pub fn name(self) -> &'static str {
        match self {
            Structure::None => "",
            Structure::Road => "ROAD",
            Structure::House => "HOUSE",
            Structure::Farm => "FARM",
            Structure::TownHall => "TOWN HALL",
            Structure::Ruin => "RUINS",
            Structure::Bonfire => "BONFIRE",
            Structure::Well => "WELL",
            Structure::Temple => "TEMPLE",
            Structure::Library => "LIBRARY",
            Structure::Barracks => "BARRACKS",
            Structure::Watchtower => "WATCHTOWER",
            Structure::Market => "MARKET",
            Structure::Mine => "MINE",
            Structure::Dock => "DOCK",
            Structure::Windmill => "WINDMILL",
            Structure::Statue => "STATUE",
            Structure::School => "SCHOOL",
            Structure::Wall => "STONE WALL",
            Structure::EvilWall => "EVIL WALL",
            Structure::Bush => "FRUIT BUSH",
            Structure::ConstructionSite => "CONSTRUCTION SITE",
            Structure::Tent => "TENT",
            Structure::TrainingDummy => "TRAINING DUMMY",
            Structure::Stockpile => "STOCKPILE",
            Structure::FireproofStockpile => "FIREPROOF STOCKPILE",
            Structure::AcidproofStockpile => "ACIDPROOF STOCKPILE",
            Structure::Abandoned => "ABANDONED BUILDING",
        }
    }

    /// Stable tag used by the save file.
    pub fn tag(self) -> u8 {
        match self {
            Structure::None => 0,
            Structure::Road => 1,
            Structure::House => 2,
            Structure::Farm => 3,
            Structure::TownHall => 4,
            Structure::Ruin => 5,
            Structure::Bonfire => 6,
            Structure::Well => 7,
            Structure::Temple => 8,
            Structure::Library => 9,
            Structure::Barracks => 10,
            Structure::Watchtower => 11,
            Structure::Market => 12,
            Structure::Mine => 13,
            Structure::Dock => 14,
            Structure::Windmill => 15,
            Structure::Statue => 16,
            Structure::School => 17,
            Structure::Wall => 18,
            Structure::EvilWall => 19,
            Structure::Bush => 20,
            Structure::ConstructionSite => 21,
            Structure::Tent => 22,
            Structure::TrainingDummy => 23,
            Structure::Stockpile => 24,
            Structure::FireproofStockpile => 25,
            Structure::AcidproofStockpile => 26,
            Structure::Abandoned => 27,
        }
    }

    pub fn from_tag(v: u8) -> Option<Structure> {
        Some(match v {
            0 => Structure::None,
            1 => Structure::Road,
            2 => Structure::House,
            3 => Structure::Farm,
            4 => Structure::TownHall,
            5 => Structure::Ruin,
            6 => Structure::Bonfire,
            7 => Structure::Well,
            8 => Structure::Temple,
            9 => Structure::Library,
            10 => Structure::Barracks,
            11 => Structure::Watchtower,
            12 => Structure::Market,
            13 => Structure::Mine,
            14 => Structure::Dock,
            15 => Structure::Windmill,
            16 => Structure::Statue,
            17 => Structure::School,
            18 => Structure::Wall,
            19 => Structure::EvilWall,
            20 => Structure::Bush,
            21 => Structure::ConstructionSite,
            22 => Structure::Tent,
            23 => Structure::TrainingDummy,
            24 => Structure::Stockpile,
            25 => Structure::FireproofStockpile,
            26 => Structure::AcidproofStockpile,
            27 => Structure::Abandoned,
            _ => return None,
        })
    }

    /// Index into `City::amenities` for special buildings.
    pub fn amenity_index(self) -> Option<usize> {
        Some(match self {
            Structure::Bonfire => AMEN_BONFIRE,
            Structure::Well => AMEN_WELL,
            Structure::Temple => AMEN_TEMPLE,
            Structure::Library => AMEN_LIBRARY,
            Structure::Barracks => AMEN_BARRACKS,
            Structure::Watchtower => AMEN_WATCHTOWER,
            Structure::Market => AMEN_MARKET,
            Structure::Mine => AMEN_MINE,
            Structure::Dock => AMEN_DOCK,
            Structure::Windmill => AMEN_WINDMILL,
            Structure::Statue => AMEN_STATUE,
            Structure::School => AMEN_SCHOOL,
            Structure::TrainingDummy => AMEN_DUMMY,
            Structure::Stockpile
            | Structure::FireproofStockpile
            | Structure::AcidproofStockpile => AMEN_STOCKPILE,
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    Civilian,
    Soldier,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ItemResult {
    Equipped,
    Consumed,
    Stored,
    NoTarget,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TraitResult {
    Added,
    Removed,
    NotFound,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Gender {
    Male,
    Female,
}

impl Gender {
    pub fn label(self) -> &'static str {
        match self {
            Gender::Male => "MALE",
            Gender::Female => "FEMALE",
        }
    }
}

/// Seconds an age lasts before the next one begins.
pub const AGE_LENGTH: f32 = 240.0;

/// Long eras with world-wide effects.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Age {
    Hope,
    Sun,
    Dark,
    Tears,
    Moon,
    Chaos,
    Wonders,
    Ice,
    Ash,
    Despair,
}

pub const ALL_AGES: [Age; 10] = [
    Age::Hope,
    Age::Sun,
    Age::Dark,
    Age::Tears,
    Age::Moon,
    Age::Chaos,
    Age::Wonders,
    Age::Ice,
    Age::Ash,
    Age::Despair,
];

impl Age {
    pub fn from_tag(v: u8) -> Option<Age> {
        ALL_AGES.get(v as usize).copied()
    }

    pub fn label(self) -> &'static str {
        match self {
            Age::Hope => "AGE OF HOPE",
            Age::Sun => "AGE OF SUN",
            Age::Dark => "AGE OF DARK",
            Age::Tears => "AGE OF TEARS",
            Age::Moon => "AGE OF MOON",
            Age::Chaos => "AGE OF CHAOS",
            Age::Wonders => "AGE OF WONDERS",
            Age::Ice => "AGE OF ICE",
            Age::Ash => "AGE OF ASH",
            Age::Despair => "AGE OF DESPAIR",
        }
    }

    pub fn desc(self) -> &'static str {
        match self {
            Age::Hope => "A bright time. Few disasters, fast growth and happy cities.",
            Age::Sun => "Burning sun. Crops grow well, but fires start and spread fast.",
            Age::Dark => "Endless night. Crops fail and foul creatures walk the land.",
            Age::Tears => "Endless rain. Fires die out and the land is green.",
            Age::Moon => "The moon rules. Night is long. Undead and wolves hunt.",
            Age::Chaos => "No order. Wars, madness and disasters strike without end.",
            Age::Wonders => "An age of magic. Healing light, fairies and enchanted land.",
            Age::Ice => "A long winter. Snow spreads, crops fail and creatures freeze.",
            Age::Ash => "Life fades. Ash spreads, crops die and monsters rise.",
            Age::Despair => "Cold, dark and full of danger. Few things grow here.",
        }
    }

    pub fn color(self) -> u32 {
        match self {
            Age::Hope => 0xFFE88A,
            Age::Sun => 0xFFB23E,
            Age::Dark => 0x8C7CF0,
            Age::Tears => 0x74D2E6,
            Age::Moon => 0xC9D4F2,
            Age::Chaos => 0xFF6A5A,
            Age::Wonders => 0xE08AF0,
            Age::Ice => 0xBFEAF5,
            Age::Ash => 0xB0A49A,
            Age::Despair => 0x8A6AA8,
        }
    }

    pub fn is_dark(self) -> bool {
        matches!(self, Age::Dark | Age::Moon | Age::Despair | Age::Chaos)
    }

    pub fn food_mul(self) -> f32 {
        match self {
            Age::Hope => 1.15,
            Age::Sun => 1.15,
            Age::Dark => 0.90,
            Age::Tears => 1.10,
            Age::Moon => 0.95,
            Age::Chaos => 0.90,
            Age::Wonders => 1.10,
            Age::Ice => 0.80,
            Age::Ash => 0.65,
            Age::Despair => 0.80,
        }
    }

    pub fn growth_mul(self) -> f32 {
        match self {
            Age::Hope => 1.25,
            Age::Sun => 1.10,
            Age::Dark => 0.90,
            Age::Tears => 1.00,
            Age::Moon => 0.95,
            Age::Chaos => 0.85,
            Age::Wonders => 1.20,
            Age::Ice => 0.80,
            Age::Ash => 0.65,
            Age::Despair => 0.75,
        }
    }

    pub fn heal(self) -> f32 {
        match self {
            Age::Wonders => 0.35,
            Age::Moon => 0.15,
            Age::Hope => 0.12,
            _ => 0.0,
        }
    }

    pub fn fire_mul(self) -> f32 {
        match self {
            Age::Sun => 1.8,
            Age::Chaos => 1.4,
            Age::Ash => 1.3,
            Age::Tears => 0.4,
            Age::Ice => 0.5,
            _ => 1.0,
        }
    }

    pub fn disaster_mul(self) -> f32 {
        match self {
            Age::Hope | Age::Wonders => 0.0,
            Age::Tears => 0.5,
            Age::Sun => 0.6,
            Age::Moon => 0.8,
            Age::Ice => 0.8,
            Age::Dark => 1.0,
            Age::Ash => 1.2,
            Age::Despair => 1.4,
            Age::Chaos => 1.8,
        }
    }

    pub fn war_mul(self) -> f32 {
        match self {
            Age::Hope => 0.7,
            Age::Wonders => 0.6,
            Age::Chaos => 2.0,
            Age::Dark => 1.3,
            Age::Ash => 1.2,
            Age::Despair => 1.3,
            _ => 1.0,
        }
    }

    pub fn monster_chance(self) -> f32 {
        match self {
            Age::Dark => 1.0,
            Age::Despair => 0.9,
            Age::Chaos => 0.7,
            Age::Moon => 0.6,
            Age::Ash => 0.4,
            _ => 0.0,
        }
    }

    pub fn loyalty_add(self) -> f32 {
        match self {
            Age::Hope => 0.6,
            Age::Wonders => 0.4,
            Age::Dark => -0.4,
            Age::Chaos => -0.5,
            Age::Despair => -0.4,
            _ => 0.0,
        }
    }

    pub fn rains(self) -> bool {
        matches!(self, Age::Tears | Age::Ice | Age::Despair)
    }
}

/// Toggleable world rules.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Law {
    Diplomacy,
    Rebellions,
    Expansion,
    Armies,
    Hunger,
    OldAge,
    PeacefulMonsters,
    NaturalDisasters,
    OtherDisasters,
    GaiaCovenant,
    EternalLava,
    ForeverCold,
    PopLimit100,
    GrowGrass,
    BiomesOvergrowth,
    Erosion,
    AnimalSpawn,
    CivBabies,
    PlantsGrowth,
    AngryVillagers,
    MagicRites,
    StealingBorders,
    GlitchedNoosphere,
    Terramorphing,
    HandsomeMigrants,
    GeneSpaghetti,
    MutantBox,
    AnimalBabies,
    CloudsOfLife,
    HighFloraDensity,
    RandomSeeds,
    RootsWithoutBorders,
    Minerals,
    FastTrees,
    FastPlants,
    FastFungi,
    ExplodingMushrooms,
    RatKing,
    EvolutionEvents,
    ForbiddenKnowledge,
    Trading,
    TreesGrowth,
    Entanglewood,
    BarkBitesBack,
    FungiGrowth,
    ForeverCreep,
    DropOfThoughts,
    PlantsTickles,
    RootPranks,
    NectarNap,
}

pub const ALL_LAWS: [Law; 50] = [
    Law::Diplomacy,
    Law::Rebellions,
    Law::Expansion,
    Law::Armies,
    Law::Hunger,
    Law::OldAge,
    Law::PeacefulMonsters,
    Law::NaturalDisasters,
    Law::OtherDisasters,
    Law::GaiaCovenant,
    Law::EternalLava,
    Law::ForeverCold,
    Law::PopLimit100,
    Law::GrowGrass,
    Law::BiomesOvergrowth,
    Law::Erosion,
    Law::AnimalSpawn,
    Law::CivBabies,
    Law::PlantsGrowth,
    Law::AngryVillagers,
    Law::MagicRites,
    Law::StealingBorders,
    Law::GlitchedNoosphere,
    Law::Terramorphing,
    Law::HandsomeMigrants,
    Law::GeneSpaghetti,
    Law::MutantBox,
    Law::AnimalBabies,
    Law::CloudsOfLife,
    Law::HighFloraDensity,
    Law::RandomSeeds,
    Law::RootsWithoutBorders,
    Law::Minerals,
    Law::FastTrees,
    Law::FastPlants,
    Law::FastFungi,
    Law::ExplodingMushrooms,
    Law::RatKing,
    Law::EvolutionEvents,
    Law::ForbiddenKnowledge,
    Law::Trading,
    Law::TreesGrowth,
    Law::Entanglewood,
    Law::BarkBitesBack,
    Law::FungiGrowth,
    Law::ForeverCreep,
    Law::DropOfThoughts,
    Law::PlantsTickles,
    Law::RootPranks,
    Law::NectarNap,
];

impl Law {
    pub fn label(self) -> &'static str {
        match self {
            Law::Diplomacy => "DIPLOMACY",
            Law::Rebellions => "REBELLIONS",
            Law::Expansion => "KINGDOM EXPANSION",
            Law::Armies => "ARMIES",
            Law::Hunger => "HUNGER",
            Law::OldAge => "OLD AGE",
            Law::PeacefulMonsters => "PEACEFUL MONSTERS",
            Law::NaturalDisasters => "NATURAL DISASTERS",
            Law::OtherDisasters => "OTHER DISASTERS",
            Law::GaiaCovenant => "GAIA'S COVENANT",
            Law::EternalLava => "ETERNAL LAVA",
            Law::ForeverCold => "FOREVER COLD",
            Law::PopLimit100 => "100 PEOPLE",
            Law::GrowGrass => "GROW GRASS",
            Law::BiomesOvergrowth => "BIOMES OVERGROWTH",
            Law::Erosion => "EROSION",
            Law::AnimalSpawn => "ANIMAL SPAWN",
            Law::CivBabies => "CIV BABIES",
            Law::PlantsGrowth => "PLANTS GROWTH",
            Law::AngryVillagers => "ANGRY VILLAGERS",
            Law::MagicRites => "MAGIC RITES",
            Law::StealingBorders => "STEALING BORDERS",
            Law::GlitchedNoosphere => "GLITCHED NOOSPHERE",
            Law::Terramorphing => "TERRAMORPHING",
            Law::HandsomeMigrants => "HANDSOME MIGRANTS",
            Law::GeneSpaghetti => "GENE SPAGHETTI",
            Law::MutantBox => "MUTANT BOX",
            Law::AnimalBabies => "ANIMAL BABIES",
            Law::CloudsOfLife => "CLOUDS OF LIFE",
            Law::HighFloraDensity => "HIGH FLORA DENSITY",
            Law::RandomSeeds => "RANDOM SEEDS",
            Law::RootsWithoutBorders => "ROOTS WITHOUT BORDERS",
            Law::Minerals => "MINERALS",
            Law::FastTrees => "FAST TREES GROWTH",
            Law::FastPlants => "FAST PLANTS GROWTH",
            Law::FastFungi => "FAST FUNGI GROWTH",
            Law::ExplodingMushrooms => "EXPLODING MUSHROOMS",
            Law::RatKing => "RAT KING",
            Law::EvolutionEvents => "EVOLUTION EVENTS",
            Law::ForbiddenKnowledge => "FORBIDDEN KNOWLEDGE",
            Law::Trading => "TRADING",
            Law::TreesGrowth => "TREES GROWTH",
            Law::Entanglewood => "ENTANGLEWOOD",
            Law::BarkBitesBack => "BARK BITES BACK",
            Law::FungiGrowth => "FUNGI GROWTH",
            Law::ForeverCreep => "FOREVER CREEP",
            Law::DropOfThoughts => "DROP OF THOUGHTS",
            Law::PlantsTickles => "PLANTS TICKLES",
            Law::RootPranks => "ROOT PRANKS",
            Law::NectarNap => "NECTAR NAP",
        }
    }

    pub fn desc(self) -> &'static str {
        match self {
            Law::Diplomacy => "Kingdoms make peace, war and alliances.",
            Law::Rebellions => "Unhappy cities can rebel and form new kingdoms.",
            Law::Expansion => "Kingdoms send settlers to found new cities.",
            Law::Armies => "Cities train soldiers in war time.",
            Law::Hunger => "Creatures starve when they have no food.",
            Law::OldAge => "Creatures can die of old age.",
            Law::PeacefulMonsters => "Wild creatures never attack anyone.",
            Law::NaturalDisasters => "Random storms, quakes and meteors can strike.",
            Law::OtherDisasters => "Random raids, plagues and odd events can happen.",
            Law::GaiaCovenant => "Fires and blasts do not harm the land.",
            Law::EternalLava => "Lava never cools into rock.",
            Law::ForeverCold => "Snow never melts away.",
            Law::PopLimit100 => "Cities stop growing at 100 people.",
            Law::GrowGrass => "Grass slowly spreads over bare sand.",
            Law::BiomesOvergrowth => "Biomes and forests spread over nearby land.",
            Law::Erosion => "Land near water slowly turns to sand.",
            Law::AnimalSpawn => "Wild animals appear on their own.",
            Law::CivBabies => "Cities have children when they have food.",
            Law::PlantsGrowth => "Forests and plants spread and grow.",
            Law::AngryVillagers => "Civilians fight back hard against invaders.",
            Law::MagicRites => "Kings may plan magical rites for their realm.",
            Law::StealingBorders => "Bold cities take land from their neighbours.",
            Law::GlitchedNoosphere => "New ideas start with many strange traits.",
            Law::Terramorphing => "Land slowly shifts from one biome to another.",
            Law::HandsomeMigrants => "New folk move into towns and help them grow.",
            Law::GeneSpaghetti => "Children gain extra traits from nowhere.",
            Law::MutantBox => "Babies sometimes change into mutants.",
            Law::AnimalBabies => "Wild animals breed and spread on their own.",
            Law::CloudsOfLife => "Warm life clouds heal the land and its folk.",
            Law::HighFloraDensity => "Forests and plants spread much faster.",
            Law::RandomSeeds => "Seeds fall at random and new plants appear.",
            Law::RootsWithoutBorders => "Biomes spread into any nearby land.",
            Law::Minerals => "Ore shows up in the rock. Mines give more gold.",
            Law::FastTrees => "Forests grow twice as fast.",
            Law::FastPlants => "Plants and crops grow twice as fast.",
            Law::FastFungi => "Mushroom land spreads twice as fast.",
            Law::ExplodingMushrooms => "Mushroom land bursts with spores and blasts.",
            Law::RatKing => "Rats gather in swarms and spread sickness.",
            Law::EvolutionEvents => "Random events give creatures new traits.",
            Law::ForbiddenKnowledge => "Libraries and schools teach much faster.",
            Law::Trading => "Docks build boats. Cities trade and fish.",
            Law::TreesGrowth => "Trees grow and spread on their own.",
            Law::Entanglewood => "Trees slow nearby creatures by 20%.",
            Law::BarkBitesBack => "Chopped trees can come alive and attack.",
            Law::FungiGrowth => "Mushroom land spreads and grows on its own.",
            Law::ForeverCreep => "Creep and abandoned buildings stay and never heal.",
            Law::DropOfThoughts => "Clouds of Life can bring sapient beings.",
            Law::PlantsTickles => "Plants tickle folk and make them stop.",
            Law::RootPranks => "Roots trip creatures that walk on plants.",
            Law::NectarNap => "Flowers release pollen that puts folk to sleep.",
        }
    }

    pub fn default_on(self) -> bool {
        !matches!(
            self,
            Law::PeacefulMonsters
                | Law::GaiaCovenant
                | Law::EternalLava
                | Law::ForeverCold
                | Law::PopLimit100
                | Law::AngryVillagers
                | Law::MagicRites
                | Law::StealingBorders
                | Law::GlitchedNoosphere
                | Law::Terramorphing
                | Law::HandsomeMigrants
                | Law::GeneSpaghetti
                | Law::MutantBox
                | Law::AnimalBabies
                | Law::HighFloraDensity
                | Law::RootsWithoutBorders
                | Law::Minerals
                | Law::FastTrees
                | Law::FastPlants
                | Law::FastFungi
                | Law::ExplodingMushrooms
                | Law::RatKing
                | Law::EvolutionEvents
                | Law::ForbiddenKnowledge
                | Law::BarkBitesBack
                | Law::ForeverCreep
                | Law::DropOfThoughts
                | Law::PlantsTickles
                | Law::RootPranks
                | Law::NectarNap
        )
    }
}

#[derive(Clone, Debug)]
pub struct Laws {
    v: [bool; 50],
}

impl Default for Laws {
    fn default() -> Self {
        let mut v = [false; 50];
        for law in ALL_LAWS {
            v[law as usize] = law.default_on();
        }
        Self { v }
    }
}

impl Laws {
    pub fn get(&self, law: Law) -> bool {
        self.v[law as usize]
    }
    pub fn set(&mut self, law: Law, on: bool) {
        self.v[law as usize] = on;
    }
    pub fn toggle(&mut self, law: Law) {
        let i = law as usize;
        self.v[i] = !self.v[i];
    }
}

#[derive(Clone, Debug)]
pub struct Culture {
    pub id: u16,
    pub alive: bool,
    pub name: String,
    pub race: Race,
    pub traits: u16,
    pub knowledge: f32,
    pub level: u8,
}

#[derive(Clone, Debug)]
pub struct Religion {
    pub id: u16,
    pub alive: bool,
    pub name: String,
    pub race: Race,
    pub traits: u16,
    pub knowledge: f32,
    pub level: u8,
}

#[derive(Clone, Debug)]
pub struct Language {
    pub id: u16,
    pub alive: bool,
    pub name: String,
    pub race: Race,
    pub traits: u16,
    pub knowledge: f32,
    pub level: u8,
}

#[derive(Clone, Debug)]
pub struct Clan {
    pub id: u16,
    pub alive: bool,
    pub name: String,
    pub race: Race,
    pub king: u16,
    pub level: u8,
    pub prestige: f32,
}

pub const MAX_FAMILIES: usize = 4096;
pub const MAX_SUBSPECIES: usize = 512;
pub const PHENOTYPE_COUNT: usize = 16;

/// Skin and fur color sets. Each subspecies allows a small set of these.
#[derive(Clone, Copy, Debug)]
pub struct Phenotype {
    pub name: &'static str,
    pub color: u32,
}

pub static PHENOTYPES: [Phenotype; PHENOTYPE_COUNT] = [
    Phenotype { name: "LIGHT", color: 0xF2C9A0 },
    Phenotype { name: "FAIR", color: 0xF6DDB5 },
    Phenotype { name: "TAN", color: 0xD9A066 },
    Phenotype { name: "BRONZE", color: 0xB87A4A },
    Phenotype { name: "BROWN", color: 0x8A5A3A },
    Phenotype { name: "PALE", color: 0xEAD9C8 },
    Phenotype { name: "GREY", color: 0x8C99A6 },
    Phenotype { name: "BROWN", color: 0x8A5A32 },
    Phenotype { name: "DARK", color: 0x4A4440 },
    Phenotype { name: "WHITE", color: 0xE8EEF0 },
    Phenotype { name: "GOLDEN", color: 0xD9B25A },
    Phenotype { name: "RUST", color: 0xB5583C },
    Phenotype { name: "BLACK", color: 0x2A2622 },
    Phenotype { name: "SAND", color: 0xC9B081 },
    Phenotype { name: "MOSS", color: 0x6B8A4A },
    Phenotype { name: "BLUE", color: 0x5A7A9A },
];

pub fn phenotype_color(idx: u8) -> Option<u32> {
    PHENOTYPES.get(idx as usize).map(|p| p.color)
}

pub fn phenotype_name(idx: u8) -> &'static str {
    PHENOTYPES
        .get(idx as usize)
        .map_or("UNKNOWN", |p| p.name)
}

/// A family is created when a couple has its first child. Children join the
/// family of their parents until they have children of their own.
#[derive(Clone, Debug)]
pub struct Family {
    pub id: u16,
    pub alive: bool,
    pub name: String,
    pub kind: CreatureKind,
    pub subspecies: u16,
    pub color: u32,
    pub founder_a: String,
    pub founder_b: String,
    pub origin_a: u16,
    pub origin_b: u16,
    pub head_a: u64,
    pub head_b: u64,
    pub founded: f32,
}

/// A subspecies is a smaller group inside one species. Members inherit its
/// birth traits and select colors (phenotypes) from its allowed set.
#[derive(Clone, Debug)]
pub struct Subspecies {
    pub id: u16,
    pub alive: bool,
    pub name: String,
    pub kind: CreatureKind,
    pub parent: u16,
    pub phenotypes: u32,
    pub birth_traits: TraitMask,
    pub color: u32,
    pub births: u32,
    pub level: u8,
}

/// A dead creature kept for family trees and history.
#[derive(Clone, Debug)]
pub struct Fallen {
    pub id: u64,
    pub name: String,
    pub kind: CreatureKind,
    pub gender: Gender,
    pub generation: u16,
    pub parent_a: u64,
    pub parent_b: u64,
    pub family: u16,
    pub subspecies: u16,
    pub phenotype: u8,
    pub died_at: f32,
}

/// One node of a family tree.
#[derive(Clone, Debug)]
pub struct FamilyTreeNode {
    pub id: u64,
    pub name: String,
    pub generation: u16,
    pub alive: bool,
    pub color: u32,
}

/// A family tree around one creature: rows from oldest ancestors down to
/// the youngest descendants, with parent to child links.
#[derive(Clone, Debug)]
pub struct FamilyTree {
    pub rows: Vec<Vec<u64>>,
    pub nodes: Vec<FamilyTreeNode>,
    pub links: Vec<(u64, u64)>,
    pub focus: u64,
}

const SUB_EPITHETS: [&str; 16] = [
    "COMMON", "ASH", "GREY", "GOLD", "PALE", "DARK", "WILD", "NOBLE", "STONE", "RIVER",
    "MOON", "SUN", "IRON", "MOSS", "STORM", "DAWN",
];
const SUB_COLORS: [u32; 8] = [
    0xE08A5A, 0xE8C86A, 0x8FD88A, 0x74C8F0, 0xB687F5, 0xE67EB5, 0x5AD8C8, 0xF08A6A,
];
const FAMILY_COLORS: [u32; 8] = [
    0xD8B8D8, 0x9AD0E8, 0xE8C98A, 0x9ADFA0, 0xF0A0A0, 0xC8A8F0, 0x8FE0D0, 0xF0C070,
];
const FAMILY_SUFFIX: [&str; 8] = [
    "SON", "KIN", "BORNE", "WARD", "HEART", "HAND", "LINE", "BLOOD",
];
const BIRTH_TRAITS: [TraitKind; 12] = [
    TraitKind::Strong,
    TraitKind::Tough,
    TraitKind::Fast,
    TraitKind::Agile,
    TraitKind::Fertile,
    TraitKind::LongLiver,
    TraitKind::Giant,
    TraitKind::Tiny,
    TraitKind::Fat,
    TraitKind::Slow,
    TraitKind::Weak,
    TraitKind::Attractive,
];

#[derive(Clone, Debug)]
pub struct Alliance {
    pub id: u16,
    pub alive: bool,
    pub name: String,
    pub members: Vec<u16>,
}

#[derive(Clone, Copy, Debug)]
pub struct Relation {
    pub a: u16,
    pub b: u16,
    pub value: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct PendingBomb {
    pub x: f32,
    pub y: f32,
    pub timer: f32,
    pub kind: u8,
    pub power: f32,
}

pub const CULTURE_TRAITS: [&str; 8] = [
    "WARLIKE",
    "INDUSTRIOUS",
    "LOYAL",
    "SCHOLARLY",
    "MAGICAL",
    "PEACEFUL",
    "FERVENT",
    "MARTIAL",
];
pub const RELIGION_TRAITS: [&str; 8] = [
    "SUN",
    "MOON",
    "WAR",
    "NATURE",
    "DEATH",
    "HEALING",
    "KNOWLEDGE",
    "WEALTH",
];
pub const LANGUAGE_TRAITS: [&str; 8] = [
    "COMMON",
    "ANCIENT",
    "SONG",
    "TRADE",
    "HARSH",
    "SOFT",
    "RUNIC",
    "SECRET",
];

/// Extra lore layers that can be drawn on the map.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Layer {
    None,
    Kingdom,
    Culture,
    Religion,
    Language,
    Clan,
    Relations,
    Army,
    Alliance,
    Village,
    Family,
    Subspecies,
}

pub const ALL_LAYERS: [Layer; 12] = [
    Layer::None,
    Layer::Kingdom,
    Layer::Culture,
    Layer::Religion,
    Layer::Language,
    Layer::Clan,
    Layer::Relations,
    Layer::Army,
    Layer::Alliance,
    Layer::Village,
    Layer::Family,
    Layer::Subspecies,
];

impl Layer {
    pub fn label(self) -> &'static str {
        match self {
            Layer::None => "OFF",
            Layer::Kingdom => "KINGDOMS",
            Layer::Culture => "CULTURE",
            Layer::Religion => "RELIGION",
            Layer::Language => "LANGUAGE",
            Layer::Clan => "CLANS",
            Layer::Relations => "RELATIONS",
            Layer::Army => "ARMIES",
            Layer::Alliance => "ALLIANCES",
            Layer::Village => "VILLAGES",
            Layer::Family => "FAMILIES",
            Layer::Subspecies => "SUBSPECIES",
        }
    }
    pub fn from_tag(v: u8) -> Layer {
        ALL_LAYERS.get(v as usize).copied().unwrap_or(Layer::None)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BoatKind {
    Fishing,
    Trade,
    Transport,
}

#[derive(Clone, Debug)]
pub struct Boat {
    pub id: u16,
    pub kind: BoatKind,
    pub kingdom: u16,
    pub city: usize,
    pub x: f32,
    pub y: f32,
    pub tx: f32,
    pub ty: f32,
    pub timer: f32,
    pub mission: u8,
    pub target_city: i16,
    /// Water waypoints for the current trip. Not saved; rebuilt from the map.
    pub path: Vec<(f32, f32)>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PlotKind {
    NewAlliance,
    BreakAlliance,
    Peace,
    NewWar,
    Rebellion,
    NewCulture,
    NewLanguage,
    NewReligion,
    NewBook,
    RiteMercy,
    RiteWrath,
    RiteSummon,
    RiteEntangle,
    RiteQuake,
    RiteStars,
    RiteStorm,
    RiteDemons,
    RitePlants,
    RiteSkeletons,
    RiteLies,
    RiteAscend,
    RiteShield,
    RiteFracturedMinds,
    RiteTempest,
    RiteInfernalWrath,
    RiteInfiniteEdges,
    RiteAbyss,
    RiteHarvest,
    RiteUndead,
    RiteEternalBrew,
}

impl PlotKind {
    pub fn label(self) -> &'static str {
        match self {
            PlotKind::NewAlliance => "FORM ALLIANCE",
            PlotKind::BreakAlliance => "BREAK ALLIANCE",
            PlotKind::Peace => "MAKE PEACE",
            PlotKind::NewWar => "START A WAR",
            PlotKind::Rebellion => "REBEL",
            PlotKind::NewCulture => "NEW CULTURE",
            PlotKind::NewLanguage => "NEW TONGUE",
            PlotKind::NewReligion => "NEW FAITH",
            PlotKind::NewBook => "WRITE A BOOK",
            PlotKind::RiteMercy => "RITE OF MERCY",
            PlotKind::RiteWrath => "RITE OF WRATH",
            PlotKind::RiteSummon => "RITE OF SUMMONING",
            PlotKind::RiteEntangle => "RITE OF ENTANGLEMENT",
            PlotKind::RiteQuake => "RITE OF SHATTERED EARTH",
            PlotKind::RiteStars => "RITE OF FALLING STARS",
            PlotKind::RiteStorm => "RITE OF ROARING SKIES",
            PlotKind::RiteDemons => "SUMMON DEMONS",
            PlotKind::RitePlants => "SUMMON LIVING PLANTS",
            PlotKind::RiteSkeletons => "SUMMON SKELETONS",
            PlotKind::RiteLies => "CAUSE REBELLION",
            PlotKind::RiteAscend => "RITE OF ASCENSION",
            PlotKind::RiteShield => "BUBBLE SHIELD",
            PlotKind::RiteFracturedMinds => "RITE OF FRACTURED MINDS",
            PlotKind::RiteTempest => "RITE OF TEMPEST CALL",
            PlotKind::RiteInfernalWrath => "RITE OF INFERNAL WRATH",
            PlotKind::RiteInfiniteEdges => "RITE OF INFINITE EDGES",
            PlotKind::RiteAbyss => "RITE OF THE ABYSS",
            PlotKind::RiteHarvest => "RITE OF LIVING HARVEST",
            PlotKind::RiteUndead => "RITE OF RESTLESS UNDEAD",
            PlotKind::RiteEternalBrew => "ETERNAL BREW",
        }
    }
    pub fn from_tag(v: u8) -> PlotKind {
        match v {
            1 => PlotKind::BreakAlliance,
            2 => PlotKind::Peace,
            3 => PlotKind::NewWar,
            4 => PlotKind::Rebellion,
            5 => PlotKind::NewCulture,
            6 => PlotKind::NewLanguage,
            7 => PlotKind::NewReligion,
            8 => PlotKind::NewBook,
            9 => PlotKind::RiteMercy,
            10 => PlotKind::RiteWrath,
            11 => PlotKind::RiteSummon,
            12 => PlotKind::RiteEntangle,
            13 => PlotKind::RiteQuake,
            14 => PlotKind::RiteStars,
            15 => PlotKind::RiteStorm,
            16 => PlotKind::RiteDemons,
            17 => PlotKind::RitePlants,
            18 => PlotKind::RiteSkeletons,
            19 => PlotKind::RiteLies,
            20 => PlotKind::RiteAscend,
            21 => PlotKind::RiteShield,
            22 => PlotKind::RiteFracturedMinds,
            23 => PlotKind::RiteTempest,
            24 => PlotKind::RiteInfernalWrath,
            25 => PlotKind::RiteInfiniteEdges,
            26 => PlotKind::RiteAbyss,
            27 => PlotKind::RiteHarvest,
            28 => PlotKind::RiteUndead,
            29 => PlotKind::RiteEternalBrew,
            _ => PlotKind::NewAlliance,
        }
    }
    pub fn tag(self) -> u8 {
        match self {
            PlotKind::NewAlliance => 0,
            PlotKind::BreakAlliance => 1,
            PlotKind::Peace => 2,
            PlotKind::NewWar => 3,
            PlotKind::Rebellion => 4,
            PlotKind::NewCulture => 5,
            PlotKind::NewLanguage => 6,
            PlotKind::NewReligion => 7,
            PlotKind::NewBook => 8,
            PlotKind::RiteMercy => 9,
            PlotKind::RiteWrath => 10,
            PlotKind::RiteSummon => 11,
            PlotKind::RiteEntangle => 12,
            PlotKind::RiteQuake => 13,
            PlotKind::RiteStars => 14,
            PlotKind::RiteStorm => 15,
            PlotKind::RiteDemons => 16,
            PlotKind::RitePlants => 17,
            PlotKind::RiteSkeletons => 18,
            PlotKind::RiteLies => 19,
            PlotKind::RiteAscend => 20,
            PlotKind::RiteShield => 21,
            PlotKind::RiteFracturedMinds => 22,
            PlotKind::RiteTempest => 23,
            PlotKind::RiteInfernalWrath => 24,
            PlotKind::RiteInfiniteEdges => 25,
            PlotKind::RiteAbyss => 26,
            PlotKind::RiteHarvest => 27,
            PlotKind::RiteUndead => 28,
            PlotKind::RiteEternalBrew => 29,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Plot {
    pub id: u16,
    pub kind: PlotKind,
    pub kingdom: u16,
    pub actor: u64,
    pub target: u16,
    pub city: usize,
    pub progress: f32,
    pub need: f32,
    pub text: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Weather {
    Clear,
    Rain,
    Storm,
    Snow,
}

impl Weather {
    pub fn label(self) -> &'static str {
        match self {
            Weather::Clear => "CLEAR",
            Weather::Rain => "RAIN",
            Weather::Storm => "STORM",
            Weather::Snow => "SNOW",
        }
    }
    pub fn tag(self) -> u8 {
        match self {
            Weather::Clear => 0,
            Weather::Rain => 1,
            Weather::Storm => 2,
            Weather::Snow => 3,
        }
    }
    pub fn from_tag(v: u8) -> Weather {
        match v {
            1 => Weather::Rain,
            2 => Weather::Storm,
            3 => Weather::Snow,
            _ => Weather::Clear,
        }
    }
}

/// Persistent map clouds that drift from left to right over the land.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CloudKind {
    Rain,
    Thunder,
    Hell,
    Acid,
    Lava,
    Snow,
    Magic,
    Ash,
    Rage,
    Life,
}

impl CloudKind {
    pub fn tag(self) -> u8 {
        match self {
            CloudKind::Rain => 1,
            CloudKind::Thunder => 2,
            CloudKind::Hell => 3,
            CloudKind::Acid => 4,
            CloudKind::Lava => 5,
            CloudKind::Snow => 6,
            CloudKind::Magic => 7,
            CloudKind::Ash => 8,
            CloudKind::Rage => 9,
            CloudKind::Life => 10,
        }
    }
    pub fn from_tag(v: u8) -> Option<CloudKind> {
        Some(match v {
            1 => CloudKind::Rain,
            2 => CloudKind::Thunder,
            3 => CloudKind::Hell,
            4 => CloudKind::Acid,
            5 => CloudKind::Lava,
            6 => CloudKind::Snow,
            7 => CloudKind::Magic,
            8 => CloudKind::Ash,
            9 => CloudKind::Rage,
            10 => CloudKind::Life,
            _ => return None,
        })
    }
}

pub fn cloud_palette(kind: CloudKind) -> [u32; 2] {
    match kind {
        CloudKind::Rain => [0x9AB4C8, 0xC8D8E4],
        CloudKind::Thunder => [0x5A6A7A, 0x9AA2AC],
        CloudKind::Hell => [0x5A2A22, 0xFF5A2E],
        CloudKind::Acid => [0x6FA84A, 0xC6F07A],
        CloudKind::Lava => [0x7A3A2A, 0xFF9A2E],
        CloudKind::Snow => [0xFFFFFF, 0xE8EEF0],
        CloudKind::Magic => [0xE08AF0, 0xC7F0FF],
        CloudKind::Ash => [0x6B6468, 0x9AA2AC],
        CloudKind::Rage => [0xE05D5D, 0xFF9A6A],
        CloudKind::Life => [0xDDF6E2, 0xC4ECCD],
    }
}

#[derive(Clone, Debug)]
pub struct Cloud {
    pub kind: CloudKind,
    pub x: f32,
    pub y: f32,
    pub r: f32,
    pub vx: f32,
    pub acc: f32,
}

/// A war band that gathers at a city, marches, fights and besieges enemy cities.
#[derive(Clone, Debug)]
pub struct Army {
    pub id: u16,
    pub kingdom: u16,
    pub city: usize,
    pub target_city: i16,
    pub target_kingdom: u16,
    pub x: f32,
    pub y: f32,
    pub tx: f32,
    pub ty: f32,
    pub soldiers: u16,
    pub loss: f32,
    pub timer: f32,
    /// 0 gather, 1 march, 2 siege, 3 return home.
    pub phase: u8,
    pub name: String,
    pub captain: u64,
    pub banner: u8,
}

/// A camp of bandits in the wild that raids nearby cities.
#[derive(Clone, Debug)]
pub struct BanditCamp {
    pub id: u16,
    pub x: f32,
    pub y: f32,
    pub members: u16,
    pub hp: f32,
    pub timer: f32,
}

/// A short speech or thought bubble shown above a creature for a moment.
#[derive(Clone, Debug)]
pub struct Thought {
    pub id: u64,
    pub text: &'static str,
    pub ttl: f32,
}

/// One point of the world history graph.
#[derive(Clone, Copy, Debug, Default)]
pub struct Sample {
    pub pop: u32,
    pub wars: u16,
    pub gold: u32,
}

/// Tree species stored in the low six bits of `Game::trees`.
pub const TREE_SPECIES: u8 = 26;

/// Large Celestial tree. It gives 100 wood and 3 celestial avocados.
pub const TREE_CELESTIAL_BIG: u8 = 26;

/// Dead tree left after a living tree burns. The Axe can chop it.
pub const TREE_DEAD: u8 = 22;

/// Default tree species for the ground type. 0 means grass or bare land.
pub fn terrain_tree_species(t: Terrain) -> u8 {
    match t {
        Terrain::Forest => 1,
        Terrain::Hills | Terrain::Permafrost => 2,
        Terrain::Jungle => 3,
        Terrain::Swamp => 4,
        Terrain::Maple => 5,
        Terrain::Birch => 6,
        Terrain::Lemon => 7,
        Terrain::Savanna => 8,
        Terrain::Crystal => 9,
        Terrain::Corrupted => 10,
        Terrain::Mushroom => 11,
        Terrain::Candy => 12,
        Terrain::Celestial => 13,
        Terrain::ArcaneDesert => 14,
        Terrain::Flower => 17,
        Terrain::Garlic => 18,
        Terrain::Rocklands => 19,
        Terrain::Enchanted => 20,
        Terrain::Infernal => 21,
        Terrain::Clover => 23,
        Terrain::Paradox => 24,
        Terrain::SingularitySwamp => 25,
        _ => 0,
    }
}

/// Short name for a tree species code.
pub fn tree_species_name(sp: u8) -> &'static str {
    match sp {
        1 => "OAK",
        2 => "PINE",
        3 => "JUNGLE",
        4 => "SWAMP",
        5 => "MAPLE",
        6 => "BIRCH",
        7 => "LEMON",
        8 => "ACACIA",
        9 => "CRYSTAL",
        10 => "CORRUPT",
        11 => "MUSHROOM",
        12 => "CANDY",
        13 => "CELESTIAL",
        14 => "PALM",
        15 => "CACTUS",
        16 => "BAOBAB",
        17 => "FLOWER",
        18 => "GARLIC",
        19 => "ROCKLAND",
        20 => "ENCHANTED",
        21 => "INFERNAL",
        22 => "DEAD",
        23 => "CLOVER",
        24 => "PARADOX",
        25 => "SINGULARITY",
        26 => "CELESTIAL ELDER",
        _ => "TREE",
    }
}

/// Yield of a felled tree: (wood, food, gold, shield seconds).
/// Food trees give fruit. Crystal trees give stone, metal and gems (gold).
/// Palm gives a coconut that grants Shield. Celestial trees give avocados.
pub fn tree_yield(sp: u8) -> (f32, f32, f32, f32) {
    match sp {
        2 => (5.0, 1.0, 0.0, 0.0),   // pine cones
        3 => (5.0, 1.5, 0.0, 0.0),   // bananas
        7 => (5.0, 1.5, 0.0, 0.0),   // lemons
        11 => (5.0, 1.0, 0.0, 0.0),  // mushrooms
        12 => (5.0, 1.5, 0.0, 0.0),  // candy
        14 => (5.0, 1.0, 0.0, 8.0),  // coconut: food and Shield
        16 => (5.0, 1.0, 0.0, 0.0),  // baobab fruit
        17 => (5.0, 1.5, 0.0, 0.0),  // flower fruit
        23 => (5.0, 1.0, 0.0, 0.0),  // clover
        9 => (5.0, 0.0, 2.0, 0.0),   // crystal: stone, metal, gems
        13 => (5.0, 1.0, 0.0, 0.0),  // small celestial: avocado
        TREE_CELESTIAL_BIG => (100.0, 3.0, 0.0, 0.0), // big celestial
        _ => (5.0, 0.0, 0.0, 0.0),
    }
}

pub const MAX_SAMPLES: usize = 140;
pub const SAMPLE_EVERY: f32 = 4.0;

pub const ORE_NAMES: [&str; 7] = ["", "STONE", "IRON", "SILVER", "MYTHRIL", "ADAMANTINE", "GOLD"];
pub const RELIC_NAMES: [&str; 15] = [
    "",
    "GOLDEN EGG",
    "ETHEREAL HARP",
    "ALIEN MOLD",
    "EVIL COMPUTER",
    "MONOLITH",
    "GOLDEN BRAIN",
    "CORRUPTED BRAIN",
    "ICE TOWER",
    "FLAME TOWER",
    "ANGLE TOWER",
    "BEEHIVE",
    "BIOMASS",
    "CYBERCORE",
    "SUPER PUMPKIN",
];

pub fn trait_labels(bits: u16, arr: &[&'static str; 8]) -> Vec<&'static str> {
    let mut out = Vec::new();
    for (i, name) in arr.iter().enumerate() {
        if bits & (1 << i) != 0 {
            out.push(*name);
        }
    }
    out
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Weapon {
    Fists,
    Sword,
    Bow,
    Warhammer,
    Axe,
}

impl Weapon {
    pub fn damage(self) -> f32 {
        match self {
            Weapon::Fists => 2.0,
            Weapon::Sword => 6.0,
            Weapon::Bow => 4.5,
            Weapon::Warhammer => 7.0,
            Weapon::Axe => 8.0,
        }
    }

    pub fn range(self) -> f32 {
        match self {
            Weapon::Fists => 1.15,
            Weapon::Sword => 1.6,
            Weapon::Bow => 4.8,
            Weapon::Warhammer => 1.5,
            Weapon::Axe => 1.55,
        }
    }

    pub fn cooldown(self) -> f32 {
        match self {
            Weapon::Fists => 1.0,
            Weapon::Sword => 0.7,
            Weapon::Bow => 0.95,
            Weapon::Warhammer => 1.05,
            Weapon::Axe => 0.95,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Weapon::Fists => "FISTS",
            Weapon::Sword => "SWORD",
            Weapon::Bow => "BOW",
            Weapon::Warhammer => "WARHAMMER",
            Weapon::Axe => "AXE",
        }
    }
}

impl Role {
    pub fn name(self) -> &'static str {
        match self {
            Role::Civilian => "CIVILIAN",
            Role::Soldier => "SOLDIER",
        }
    }
}

impl Creature {
    pub fn equipped_item(&self) -> Option<&'static items::Item> {
        if self.gear == u16::MAX {
            None
        } else {
            items::items().get(self.gear as usize)
        }
    }

    pub fn gear_attack(&self) -> f32 {
        self.equipped_item().map_or(0.0, |it| it.damage)
    }

    pub fn gear_armor(&self) -> f32 {
        self.equipped_item().map_or(0.0, |it| it.armor)
    }

    pub fn gear_range(&self) -> f32 {
        self.equipped_item().map_or(0.0, |it| it.range_bonus)
    }

    pub fn armor_total(&self) -> f32 {
        self.gear_armor() + self.traits.armor_add()
    }

    pub fn reach_total(&self) -> f32 {
        self.gear_range() + self.traits.reach_add()
    }

    /// Active status effects with the seconds left. Plague has no timer.
    pub fn active_statuses(&self) -> Vec<(&'static str, f32)> {
        let mut v = Vec::new();
        if self.burning > 0.0 {
            v.push(("BURNING", self.burning));
        }
        if self.bleeding > 0.0 {
            v.push(("BLEEDING", self.bleeding));
        }
        if self.poisoned > 0.0 {
            v.push(("POISONED", self.poisoned));
        }
        if self.stunned > 0.0 {
            v.push(("STUNNED", self.stunned));
        }
        if self.blessed > 0.0 {
            v.push(("BLESSED", self.blessed));
        }
        if self.infected {
            v.push(("PLAGUE", 0.0));
        }
        v
    }
}

pub fn race_weapon(race: Race) -> Weapon {
    match race {
        Race::Human => Weapon::Sword,
        Race::Elf => Weapon::Bow,
        Race::Dwarf => Weapon::Warhammer,
        Race::Orc => Weapon::Axe,
        Race::Evolved(_) => Weapon::Fists,
    }
}

pub fn weapon_for(kind: CreatureKind, role: Role) -> Weapon {
    if role == Role::Soldier {
        kind.race().map(race_weapon).unwrap_or(Weapon::Fists)
    } else {
        Weapon::Fists
    }
}

#[derive(Clone, Debug)]
pub struct Kingdom {
    pub id: u16,
    pub alive: bool,
    pub name: String,
    pub race: Race,
    pub color: u32,
    pub settle_timer: f32,
    pub king: u64,
    pub culture: u16,
    pub religion: u16,
    pub language: u16,
    pub clan: u16,
    pub treasury: f32,
}

#[derive(Clone, Debug)]
pub struct City {
    pub alive: bool,
    pub kingdom: u16,
    pub name: String,
    pub cx: usize,
    pub cy: usize,
    pub pop: u32,
    pub food: f32,
    pub territory: u32,
    pub houses: u32,
    /// Sum of house tiers. Higher tiers add population room.
    pub house_tiers: u32,
    pub farms: u32,
    pub growth: f32,
    pub birth_acc: f32,
    pub level: u8,
    pub capital: bool,
    pub capture_progress: f32,
    pub capture_by: u16,
    pub loyalty: f32,
    pub amenities: [u16; AMEN_COUNT],
    pub culture: u16,
    pub religion: u16,
    pub language: u16,
    pub gold: f32,
    pub wood: f32,
    pub leader: u64,
}

#[derive(Clone, Debug)]
pub struct Creature {
    pub id: u64,
    pub kind: CreatureKind,
    pub x: f32,
    pub y: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub age: f32,
    pub lifespan: f32,
    pub kingdom: u16,
    pub city: usize,
    pub role: Role,
    pub tx: f32,
    pub ty: f32,
    pub think: f32,
    pub attack_cd: f32,
    pub breed_cd: f32,
    pub infected: bool,
    pub gear: u16,
    pub weapon: Weapon,
    pub traits: TraitMask,
    pub burning: f32,
    pub bleeding: f32,
    pub poisoned: f32,
    pub stunned: f32,
    pub blessed: f32,
    pub name: String,
    pub gender: Gender,
    pub hunger: f32,
    pub xp: f32,
    pub level: u8,
    pub clan: u16,
    pub culture: u16,
    pub religion: u16,
    pub language: u16,
    pub favorite: bool,
    pub parent_a: u64,
    pub parent_b: u64,
    pub partner: u64,
    /// Family id (1-based). 0 means no family.
    pub family: u16,
    /// Subspecies id (1-based). 0 means none.
    pub subspecies: u16,
    /// Index into `PHENOTYPES`.
    pub phenotype: u8,
    /// Generation inside the family. Founders start at 1.
    pub generation: u16,
    pub diplo: u8,
    pub warfare: u8,
    pub steward: u8,
    pub intel: u8,
}

#[derive(Clone, Debug)]
pub struct War {
    pub a: u16,
    pub b: u16,
    pub time: f32,
    pub length: f32,
}

#[derive(Clone, Debug)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: f32,
    pub max_life: f32,
    pub w: f32,
    pub h: f32,
    pub color: u32,
    pub gravity: f32,
}

#[derive(Clone, Debug)]
pub struct FloatingText {
    pub x: f32,
    pub y: f32,
    pub text: String,
    pub color: u32,
    pub life: f32,
}

#[derive(Clone, Debug)]
pub struct LightningBolt {
    pub points: Vec<(f32, f32)>,
    pub life: f32,
    pub max_life: f32,
}

#[derive(Clone, Debug)]
pub struct LogEntry {
    pub text: String,
    pub color: u32,
}

#[derive(Default, Clone, Copy, Debug)]
pub struct Stats {
    pub kingdoms: u32,
    pub cities: u32,
    pub pop: u32,
    pub creatures: u32,
    pub sheep: u32,
    pub wolves: u32,
    pub wild: u32,
}

impl Stats {
    pub fn wildlife(&self) -> u32 {
        self.wild
    }
}

const HUMAN_NAMES: [&str; 24] = [
    "ALDRIC", "BRAN", "CASSIA", "DORAN", "ELENA", "FARON", "GRETA", "HALDEN", "IRIS", "JOREN",
    "KAEL", "LYRA", "MARCUS", "NORA", "OSWIN", "PIPPA", "QUENTIN", "ROSA", "SOREN", "TALIA",
    "ULRIC", "VERA", "WYATT", "YARA",
];
const ELF_NAMES: [&str; 24] = [
    "AELAR", "BRIONY", "CIRI", "DAEL", "ELOWEN", "FAELAR", "GALAD", "HALDIR", "ILIRA", "JAEL",
    "KIRAN", "LAERIEL", "MAERON", "NYLA", "ORIN", "PELLIS", "QUELIN", "RIEL", "SYLVIE", "THALION",
    "ULWEN", "VALA", "WYNN", "YETH",
];
const DWARF_NAMES: [&str; 24] = [
    "BALIN", "BRUNI", "DAIN", "DURIN", "ELGA", "FARIN", "GRIM", "HILDA", "IGRIM", "KORIN",
    "LODUR", "MORGRIM", "NARVI", "ODIN", "PELLA", "QUORI", "RUNI", "STEN", "THORIN", "ULF",
    "VORI", "WULF", "YRSI", "ZORIN",
];
const ORC_NAMES: [&str; 24] = [
    "AZOG", "BORG", "CRAG", "DRUK", "ESHKA", "FANG", "GROSH", "HAGRA", "IGNA", "KROG", "LUG",
    "MAZGA", "NAGRA", "OGH", "PAK", "QUOG", "RAGNA", "SNAG", "THOK", "URG", "VRAG", "WUG",
    "YAGRA", "ZOG",
];
const CLAN_WORDS: [&str; 16] = [
    "BLOOD", "IRON", "STONE", "FIRE", "STORM", "GOLD", "NIGHT", "WOLF", "BEAR", "CROW", "ASH",
    "THORN", "FROST", "SUN", "MOON", "SHIELD",
];
const CLAN_SUFFIX: [&str; 8] = [
    "BORNE", "HEART", "HAND", "FANG", "MANE", "CROWN", "SHIELD", "BLOOD",
];
const CULTURE_PREFIX: [&str; 14] = [
    "AURE", "VAL", "THAL", "DOR", "KHA", "GRO", "SYL", "MIR", "ZAR", "ELD", "VOR", "ASH",
    "KAZ", "NIM",
];
const CULTURE_SUFFIX: [&str; 10] = [
    "IAN", "OR", "AR", "EN", "IS", "OTH", "IR", "AN", "YTH", "ORIA",
];
const LANGUAGE_TAIL: [&str; 6] = ["TONGUE", "SPEECH", "WORDS", "VOICE", "SONG", "TALK"];
const RELIGION_KIND: [&str; 6] = [
    "ORDER", "CULT", "CHURCH", "WAY", "CIRCLE", "TEMPLE",
];
const RELIGION_CONCEPT: [&str; 12] = [
    "THE SUN",
    "THE MOON",
    "FLAME",
    "STARS",
    "THE DEEP",
    "LIFE",
    "DEATH",
    "STORM",
    "THE EARTH",
    "WAR",
    "WISDOM",
    "THE FOREST",
];

const HUMAN_CITIES: [&str; 10] = [
    "OAKVALE", "RIVERBEND", "STONEHAVEN", "GOLDCREST", "AMBERFALL", "HIGHWATCH", "BRIARGLEN",
    "DAWNMILL", "ELMWOOD", "FAIRHAVEN",
];
const HUMAN_KINGDOMS: [&str; 6] = [
    "VALORIA", "ALDOR", "WESTMARCH", "RIVERTON", "SOLARA", "HIGHREACH",
];
const ELF_CITIES: [&str; 10] = [
    "SYLVANOR", "ELDORIS", "LUNARIS", "THALORIEN", "MIRITHAL", "AELWYN", "MYTHRANDIR",
    "STARLEAF", "DAWNSING", "GLIMMERGLEN",
];
const ELF_KINGDOMS: [&str; 6] = [
    "ELDORIN", "SYLVARIA", "AETHELWOOD", "LUMINARI", "THALASSIA", "DAWNMERE",
];
const DWARF_CITIES: [&str; 10] = [
    "IRONDEEP", "STONEFORGE", "DURGHAL", "GRIMHOLD", "BRONZEGATE", "COALHEARTH", "KARAKDUN",
    "ANVILROCK", "DEEPMINE", "STEELBRIDGE",
];
const DWARF_KINGDOMS: [&str; 6] = [
    "KHAZADUN", "IRONHALL", "DEEPFORGE", "STONEBROW", "GRIMSBY", "UNDERPEAK",
];
const ORC_CITIES: [&str; 10] = [
    "GROMMASH", "SKULLCRAG", "BONEFIRE", "DREADMAW", "ASHGRUK", "IRONJAW", "WARDRUM",
    "GRIMTUSK", "MURKHOLLOW", "BLOODSPIRE",
];
const ORC_KINGDOMS: [&str; 6] = [
    "BLOODTUSK", "ASHCLAW", "SKULLHORDE", "GROMMASH", "DREADHORN", "WARMAW",
];

fn extra_biome_target(tool: Tool) -> Option<Terrain> {
    Some(match tool {
        Tool::Flower => Terrain::Flower,
        Tool::Candy => Terrain::Candy,
        Tool::Clover => Terrain::Clover,
        Tool::Mushroom => Terrain::Mushroom,
        Tool::Permafrost => Terrain::Permafrost,
        Tool::Rocklands => Terrain::Rocklands,
        Tool::Maple => Terrain::Maple,
        Tool::Birch => Terrain::Birch,
        Tool::Lemon => Terrain::Lemon,
        Tool::Celestial => Terrain::Celestial,
        Tool::ArcaneDesert => Terrain::ArcaneDesert,
        Tool::Garlic => Terrain::Garlic,
        Tool::Paradox => Terrain::Paradox,
        Tool::SingularitySwamp => Terrain::SingularitySwamp,
        Tool::Wasteland => Terrain::Wasteland,
        _ => return None,
    })
}

fn print_shape(tool: Tool, dx: f32, dy: f32, k: f32) -> bool {
    let u = dx / k;
    let v = -dy / k;
    match tool {
        Tool::PrintHeart => {
            let a = u * u + v * v - 1.0;
            a * a * a - u * u * v * v * v <= 0.0
        }
        Tool::PrintStar => {
            let ang = dy.atan2(dx);
            let rad = (dx * dx + dy * dy).sqrt() / k;
            rad <= 0.4 + 0.6 * (0.5 + 0.5 * (ang * 5.0).cos())
        }
        Tool::PrintSkull => {
            let head = u * u + (v - 0.2) * (v - 0.2) <= 0.62;
            let jaw = u.abs() <= 0.4 && (-0.95..=-0.3).contains(&v);
            let eye_l = (u + 0.3) * (u + 0.3) + (v - 0.22) * (v - 0.22) <= 0.045;
            let eye_r = (u - 0.3) * (u - 0.3) + (v - 0.22) * (v - 0.22) <= 0.045;
            let nose = u * u + (v + 0.10) * (v + 0.10) <= 0.016;
            let gap = jaw && v < -0.42 && ((u * 7.0).round() as i32).rem_euclid(2) == 0;
            (head || jaw) && !eye_l && !eye_r && !nose && !gap
        }
        Tool::PrintHex => u.abs() <= 0.866 && v.abs() <= 1.0 - u.abs() * 0.577,
        Tool::PrintDiamond => u.abs() + v.abs() <= 1.0,
                    Tool::PrintYinYang => {
                let rad2 = u * u + v * v;
                let ring = (0.32..=1.0).contains(&rad2);
                let dot1 = u * u + (v - 0.48) * (v - 0.48) <= 0.07;
                let dot2 = u * u + (v + 0.48) * (v + 0.48) <= 0.07;
                ring || dot1 || dot2
            }
            Tool::PrintSquares => {
                let cx = (u * 2.0).floor() as i32;
                let cy = (v * 2.0).floor() as i32;
                u.abs() <= 1.0 && v.abs() <= 1.0 && (cx + cy).rem_euclid(2) == 0
            }
            Tool::PrintIsland => {
                let r = u * u + v * v;
                let bay = (u - 0.2) * (u - 0.2) + (v + 0.8) * (v + 0.8) <= 0.08;
                r <= 0.95 && !bay
            }
            Tool::PrintAlien => {
                let head = u * u / 0.6 + v * v <= 0.95;
                let eye_l = (u + 0.3) * (u + 0.3) + (v - 0.1) * (v - 0.1) <= 0.05;
                let eye_r = (u - 0.3) * (u - 0.3) + (v - 0.1) * (v - 0.1) <= 0.05;
                let stem = u.abs() <= 0.06 && (0.9..=1.25).contains(&v);
                (head && !eye_l && !eye_r) || stem
            }
            Tool::PrintCrater => {
                let r = u * u + v * v;
                (0.18..=0.95).contains(&r)
            }
            Tool::PrintLabyrinth => {
                u.abs() <= 1.0
                    && v.abs() <= 1.0
                    && (((u * 2.0).floor() as i32 + (v * 2.0).floor() as i32).rem_euclid(2) == 0)
            }
            Tool::PrintSpiral => {
                let ang = dy.atan2(dx);
                let rad = (dx * dx + dy * dy).sqrt() / k;
                rad <= 1.0 && (rad * 4.0 - ang).sin() >= 0.0
            }
            Tool::PrintStarFort => {
                let ang = dy.atan2(dx);
                let rad = (dx * dx + dy * dy).sqrt() / k;
                rad <= 0.42 + 0.42 * (0.5 + 0.5 * (ang * 8.0).cos())
            }
            Tool::PrintCode => {
                u.abs() <= 0.9
                    && v.abs() <= 0.9
                    && (((u + 1.0) * 3.0).floor() as i32).rem_euclid(2) == 0
                    && (((v + 1.0) * 5.0).floor() as i32).rem_euclid(3) != 0
            }
            _ => false,
    }
}

pub struct Game {
    pub seed: u32,
    pub terrain: Vec<Terrain>,
    pub structure: Vec<Structure>,
    pub fire: Vec<u8>,
    pub lava_ttl: Vec<u8>,
    pub owner: Vec<u16>,
    pub city_grid: Vec<u16>,
    pub kingdoms: Vec<Kingdom>,
    pub cities: Vec<City>,
    pub creatures: Vec<Creature>,
    pub wars: Vec<War>,
    pub particles: Vec<Particle>,
    pub texts: Vec<FloatingText>,
    pub bolts: Vec<LightningBolt>,
    pub log: Vec<LogEntry>,
    pub time: f32,
    pub speed: u32,
    pub tick_count: u64,
    pub shake: f32,
    pub(crate) rng: Rng,
    pub(crate) econ_timer: f32,
    pub(crate) diplo_timer: f32,
    pub next_creature_id: u64,
    pub laws: Laws,
    pub age: Age,
    pub age_timer: f32,
    pub age_auto: bool,
    pub cultures: Vec<Culture>,
    pub religions: Vec<Religion>,
    pub languages: Vec<Language>,
    pub clans: Vec<Clan>,
    pub families: Vec<Family>,
    pub subspecies: Vec<Subspecies>,
    pub fallen: Vec<Fallen>,
    pub alliances: Vec<Alliance>,
    pub relations: Vec<Relation>,
    pub history: Vec<LogEntry>,
    pub bombs: Vec<PendingBomb>,
    pub disaster_timer: f32,
    pub event_timer: f32,
    pub show_names: bool,
    pub show_tint: bool,
    pub show_night: bool,
    pub opts: WorldOptions,
    pub layer: Layer,
    pub fav_items: Vec<u16>,
    pub ore: Vec<u8>,
    pub relic: Vec<u8>,
    pub boats: Vec<Boat>,
    pub clouds: Vec<Cloud>,
    pub plots: Vec<Plot>,
    pub print_terrain: Terrain,
    pub boat_seq: u16,
    pub plot_seq: u16,
    pub meta_timer: f32,
    pub extra_timer: f32,
    pub armies: Vec<Army>,
    pub bandits: Vec<BanditCamp>,
    pub weather: Weather,
    pub weather_timer: f32,
    pub damage: Vec<u8>,
    pub sound_on: bool,
    pub sfx: Vec<u8>,
    pub army_seq: u16,
    pub bandit_seq: u16,
    pub bandit_timer: f32,
    pub rebel_timer: f32,
    pub slow: bool,
    pub volume: u8,
    pub thoughts: Vec<Thought>,
    pub thought_timer: f32,
    pub samples: Vec<Sample>,
    pub history_timer: f32,
    /// Per tile tree code: 0 = no tree; low 6 bits species, top 2 bits stage
    /// (0 sapling, 1 young, 2 full grown).
    pub trees: Vec<u8>,
    pub tree_grow: Vec<u8>,
    pub tree_timer: f32,
    /// Building tier per tile: 0 base, 1 upgraded, 2 grand.
    pub tier: Vec<u8>,
    /// Target structure tag for construction sites.
    pub site_target: Vec<u8>,
    /// Construction progress 0..=100.
    pub site_progress: Vec<u8>,
    /// Seconds until an abandoned building collapses.
    pub decay: Vec<u8>,
}

fn clean_name(raw: &str) -> String {
    let mut out = String::new();
    for ch in raw.trim().chars() {
        if out.chars().count() >= 24 {
            break;
        }
        if ch.is_ascii_alphanumeric() || ch == ' ' || ch == '-' || ch == '\'' {
            out.push(ch.to_ascii_uppercase());
        }
    }
    while out.ends_with(' ') {
        out.pop();
    }
    out
}

/// Small local generator for tree spreading and woodcutting. It keeps the
/// main world RNG untouched so saves and other systems stay deterministic.
struct TreeRng(u32);

impl TreeRng {
    fn new(seed: u32) -> Self {
        TreeRng(seed | 1)
    }
    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        self.0
    }
    fn unit(&mut self) -> f32 {
        (self.next() >> 8) as f32 / 16_777_216.0
    }
    fn chance(&mut self, p: f32) -> bool {
        self.unit() < p
    }
    fn below(&mut self, n: u32) -> u32 {
        if n == 0 {
            0
        } else {
            (self.next() >> 8) % n
        }
    }
    fn range(&mut self, lo: i32, hi: i32) -> i32 {
        if hi <= lo {
            lo
        } else {
            lo + self.below((hi - lo) as u32) as i32
        }
    }
}

fn h1_for_tree(i: usize, seed: u32) -> f32 {
    let x = (i % world_w()) as i32;
    let y = (i / world_w()) as i32;
    hash2(x, y, seed ^ 0x7EE5)
}

fn preview_color(t: Terrain) -> u32 {
    match t {
        Terrain::DeepWater => 0x12344F,
        Terrain::Water => 0x1A4F70,
        Terrain::Shallow => 0x2E89A3,
        Terrain::Sand => 0xE3CD8D,
        Terrain::Grass => 0x6DA851,
        Terrain::Forest => 0x3F8049,
        Terrain::Hills => 0x8B9056,
        Terrain::Mountain => 0x7C838D,
        Terrain::Snow => 0xE8EEF0,
        Terrain::Lava => 0xD9481F,
        Terrain::Ash => 0x555055,
        Terrain::Savanna => 0xC2A94E,
        Terrain::Jungle => 0x2F7D3B,
        Terrain::Swamp => 0x4B5F3D,
        Terrain::Corrupted => 0x6B3B7A,
        Terrain::Enchanted => 0x7A6BD0,
        Terrain::Infernal => 0xB33B2A,
        Terrain::Crystal => 0x86D8E8,
        Terrain::Flower => 0x8FB45C,
        Terrain::Candy => 0xE38BB4,
        Terrain::Clover => 0x5BA35B,
        Terrain::Mushroom => 0x9C6C6C,
        Terrain::Permafrost => 0xC8DCE2,
        Terrain::Rocklands => 0x8A7F6A,
        Terrain::Maple => 0xB56B3A,
        Terrain::Birch => 0x9FAF6A,
        Terrain::Lemon => 0xD6C64A,
        Terrain::Celestial => 0xB9C8F2,
        Terrain::ArcaneDesert => 0xC7A5D8,
        Terrain::Garlic => 0xD8D2BC,
        Terrain::Paradox => 0x4E4A6E,
        Terrain::SingularitySwamp => 0x3A3550,
        Terrain::Wasteland => 0x7A6A4A,
    }
}

fn generate_terrain(seed: u32, opts: WorldOptions, w: usize, h: usize) -> Vec<Terrain> {
    let mut out = vec![Terrain::DeepWater; w * h];
        let mut heights = vec![0.0f32; w * h];
        for y in 0..h {
            let fy = y as f32;
            for x in 0..w {
                let fx = x as f32;
                let wx = fbm(fx * 0.012 + 3.1, fy * 0.012 + 7.7, seed ^ 0x1234_5678, 3);
                let wy = fbm(fx * 0.012 + 8.3, fy * 0.012 + 2.9, seed ^ 0x8765_4321, 3);
                let cont = fbm(
                    (fx + (wx - 0.5) * 46.0) * 0.015 + 11.0,
                    (fy + (wy - 0.5) * 46.0) * 0.015 + 5.0,
                    seed.wrapping_add(101),
                    5,
                );
                let detail = fbm(fx * 0.065, fy * 0.065, seed.wrapping_add(202), 3);
                let big = fbm(fx * 0.008 + 2.0, fy * 0.008 + 8.0, seed.wrapping_add(303), 2) - 0.5;
                let dx = fx / (w as f32 - 1.0) * 2.0 - 1.0;
                let dy = fy / (h as f32 - 1.0) * 2.0 - 1.0;
                let radial = ((dx * dx) * 0.85 + (dy * dy) * 0.95).sqrt();
                let sl = opts.sliders;
                let sq = dx.abs().max(dy.abs());
                let edge = if sl.f(10) > 0.5 {
                    smoothstep(0.55, 1.15, sq) * (0.5 + sl.f(10) * 0.9)
                } else {
                    smoothstep(0.55, 1.15, radial) * (0.25 + sl.f(9) * 1.1)
                };
                let nm = 1.0 + (sl.f(0) - 0.5) * 1.2;
                let nd = 1.0 + (sl.f(1) - 0.5) * 1.2;
                let nb = 1.0 + (sl.f(2) - 0.5) * 1.2;
                let mut h = if matches!(opts.shape, WorldShape::Islands) {
                    cont * 0.44 * nm + detail * 0.52 * nd + big * 0.44 * nb - edge * 0.34 - radial * 0.12
                } else {
                    cont * 0.74 * nm + detail * 0.26 * nd + big * 0.16 * nb - edge * 0.23
                };
                // Center lake subtracts ground, center land adds ground.
                let core = (1.0 - radial * 1.7).max(0.0);
                h -= sl.f(7) * 0.42 * core;
                h += sl.f(8) * 0.34 * core;
                h += (sl.f(13) - sl.f(12)) * 0.22;
                if sl.f(4) > 0.6 {
                    h += (edge - 0.3) * (sl.f(4) - 0.6) * 1.8;
                }
                if sl.f(15) > 0.05 {
                    let rn = hash2(x as i32, y as i32, seed ^ 0x5A9E) - 0.5;
                    h += rn * (sl.f(15) - 0.5) * 0.5;
                }
                heights[y * w + x] = h;
            }
        }
        let mut sorted = heights.clone();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let q = |p: f32| -> f32 { sorted[((sorted.len() - 1) as f32 * p) as usize] };
        let (p_deep, p_water, p_shallow, p_sand) = match opts.land {
            LandLevel::Low => (q(0.30), q(0.48), q(0.57), q(0.60)),
            LandLevel::Normal => (q(0.22), q(0.39), q(0.47), q(0.50)),
            LandLevel::High => (q(0.10), q(0.27), q(0.36), q(0.40)),
        };
        let p_hill = q(0.82);
        let p_mount = q(0.945);
        let p_snow = q(0.982);
        for y in 0..h {
            let fy = y as f32;
            for x in 0..w {
                let fx = x as f32;
                let i = y * w + x;
                let h = heights[i];
                let t = if h < p_deep {
                    Terrain::DeepWater
                } else if h < p_water {
                    Terrain::Water
                } else if h < p_shallow {
                    Terrain::Shallow
                } else if h < p_sand {
                    Terrain::Sand
                } else if h >= p_snow {
                    Terrain::Snow
                } else if h >= p_mount {
                    Terrain::Mountain
                } else if h >= p_hill {
                    Terrain::Hills
                } else {
                    let m = fbm(
                        fx * 0.036 + 21.0,
                        fy * 0.036 + 13.0,
                        seed ^ 0x55AA_55AA,
                        4,
                    );
                    if m > 0.53 + (0.5 - opts.sliders.f(5)) * 0.28 {
                        Terrain::Forest
                    } else {
                        Terrain::Grass
                    }
                };
                // Scatter the extra biomes over grass and forest land.
                let t = if matches!(t, Terrain::Grass | Terrain::Forest) {
                    let bio = fbm(fx * 0.030 + 31.0, fy * 0.030 + 7.0, seed ^ 0xB10E, 3);
                    let kind = fbm(fx * 0.020 + 5.0, fy * 0.020 + 19.0, seed ^ 0xC0DE, 2);
                    if opts.sliders.f(3) < 0.05 {
                        t
                    } else if bio > 0.66 + (0.6 - opts.sliders.f(3)) * 0.3 {
                        if kind > 0.68 {
                            Terrain::Infernal
                        } else if kind > 0.58 {
                            Terrain::Jungle
                        } else if kind > 0.47 {
                            Terrain::Savanna
                        } else {
                            Terrain::Swamp
                        }
                    } else if bio < 0.34 - (0.6 - opts.sliders.f(3)) * 0.25 {
                        if kind > 0.57 {
                            Terrain::Enchanted
                        } else if kind > 0.47 {
                            Terrain::Corrupted
                        } else {
                            Terrain::Crystal
                        }
                    } else {
                        t
                    }
                } else {
                    t
                };
                // Scatter the newer biomes in patches as well.
                let t = if matches!(
                    t,
                    Terrain::Grass | Terrain::Forest | Terrain::Savanna | Terrain::Jungle
                ) {
                    let nb = fbm(fx * 0.038 + 15.0, fy * 0.038 + 23.0, seed ^ 0xB10A, 3);
                    let bio_amt = opts.sliders.f(3);
                    if bio_amt >= 0.05 && (nb > 0.66 + (0.6 - bio_amt) * 0.3 || nb < 0.29 - (0.6 - bio_amt) * 0.22) {
                        let kind = fbm(fx * 0.021 + 9.0, fy * 0.021 + 4.0, seed ^ 0xB10F, 2);
                        let pick = ((kind * ALL_BIOMES.len() as f32) as usize)
                            .min(ALL_BIOMES.len() - 1);
                        let patch = fbm(fx * 0.014 + 2.0, fy * 0.014 + 6.0, seed ^ 0xB101, 2);
                        if (nb > 0.66) == (patch > 0.5) || nb > 0.74 || nb < 0.22 {
                            ALL_BIOMES[pick]
                        } else {
                            t
                        }
                    } else {
                        t
                    }
                } else {
                    t
                };
                out[i] = t;
            }
        }
        apply_template(&mut out, seed, opts, w, h);
        let sl = opts.sliders;
        let n = w * h;
        if sl.f(14) > 0.5 {
            for t in out.iter_mut().take(n) {
                if matches!(*t, Terrain::Mountain | Terrain::Snow) {
                    *t = Terrain::Hills;
                }
            }
        }
        if sl.f(11) > 0.5 {
            let cx = w as f32 * 0.5;
            let cy = h as f32 * 0.5;
            let rr = (w.min(h) as f32) * 0.42;
            let band = 2.5 + sl.f(11) * 4.0;
            for y in 0..h {
                for x in 0..w {
                    let i = y * w + x;
                    if !out[i].is_walkable() {
                        continue;
                    }
                    let d = ((x as f32 - cx).powi(2) + (y as f32 - cy).powi(2)).sqrt();
                    if (d - rr).abs() <= band && matches!(out[i], Terrain::Grass | Terrain::Sand | Terrain::Savanna) {
                        out[i] = Terrain::Forest;
                    }
                }
            }
        }
    out
}

/// Apply the chosen WorldBox generator template over the base terrain.
fn apply_template(out: &mut [Terrain], seed: u32, opts: WorldOptions, w: usize, h: usize) {
    let t = opts.template;
    if t == WorldTemplate::Continent && opts.sliders.f(3) > 0.05 && opts.sliders.f(9) < 0.95 {
        // The default noise world already looks like a continent.
    }
    let rng = |x: usize, y: usize, salt: u32| -> f32 { hash2(x as i32, y as i32, seed ^ salt) };
    let min_dim = w.min(h) as f32;
    let cubicle_div = 2 + (opts.sliders.get(16) as usize * 8) / 100;
    for y in 0..h {
        let ny = y as f32 / (h.max(2) - 1) as f32;
        let dy = ny - 0.5;
        for x in 0..w {
            let nx = x as f32 / (w.max(2) - 1) as f32;
            let dx = nx - 0.5;
            let i = y * w + x;
            let r = ((dx * dx + dy * dy).sqrt()) * 2.0; // 0 center, 1 edge of circle
            let sq = dx.abs().max(dy.abs()) * 2.0;
            let base = out[i];
            let land_or = |want: Terrain, cur: Terrain, salt: u32| -> Terrain {
                if cur.is_walkable() {
                    cur
                } else if rng(x, y, salt) > 0.55 {
                        Terrain::Forest
                } else {
                    want
                }
            };
            let sea_at = |r: f32| -> Terrain {
                if r > 0.94 {
                    Terrain::DeepWater
                } else if r > 0.82 {
                    Terrain::Water
                } else {
                    Terrain::Shallow
                }
            };
            out[i] = match t {
                WorldTemplate::Continent => {
                    if r > 0.93 {
                        sea_at(r)
                    } else if !base.is_walkable() {
                        if r < 0.72 {
                            land_or(Terrain::Grass, base, 0x1111)
                        } else {
                            base
                        }
                    } else {
                        base
                    }
                }
                WorldTemplate::BoxWorld => {
                    if sq < 0.68 || (sq >= 0.76 && sq < 0.82) {
                        if sq >= 0.76 {
                            if rng(x, y, 0xB0B0) > 0.45 { Terrain::Mountain } else { Terrain::Hills }
                        } else {
                            land_or(Terrain::Grass, base, 0x1112)
                        }
                    } else {
                        sea_at(r)
                    }
                }
                WorldTemplate::Islands => {
                    let f = fbm(nx * 5.0 + 2.0, ny * 5.0 + 4.0, seed ^ 0x1515, 3);
                    if r < 0.86 && f > 0.50 {
                        if base.is_walkable() && rng(x, y, 0x1516) > 0.3 {
                            base
                        } else if f > 0.58 {
                            Terrain::Forest
                        } else if rng(x, y, 0x1517) > 0.75 {
                            Terrain::Hills
                        } else {
                            Terrain::Grass
                        }
                    } else {
                        sea_at(r)
                    }
                }
                WorldTemplate::BoringPlains => {
                    if sq < 0.86 {
                        if sq > 0.80 {
                            Terrain::Sand
                        } else if rng(x, y, 0xBEEF) > 0.96 {
                            Terrain::Forest
                        } else if rng(x, y, 0xBEF0) > 0.985 {
                            Terrain::Hills
                        } else {
                            Terrain::Grass
                        }
                    } else {
                        sea_at(r)
                    }
                }
                WorldTemplate::Donut => {
                    if (0.34..=0.74).contains(&r) {
                        land_or(Terrain::Grass, base, 0x1114)
                    } else if r < 0.34 {
                        if r < 0.16 { Terrain::DeepWater } else { Terrain::Water }
                    } else {
                        sea_at(r)
                    }
                }
                WorldTemplate::Toast => {
                    let ax = dx.abs();
                    let ay = dy.abs();
                    let inside = ax < 0.34 && ay < 0.30 && (ax - 0.24).max(0.0).powi(2) + (ay - 0.20).max(0.0).powi(2) < 0.010;
                    if inside {
                        if ax > 0.31 || ay > 0.27 {
                            if rng(x, y, 0x1055) > 0.5 { Terrain::Sand } else { Terrain::Hills }
                        } else {
                            match land_or(Terrain::Grass, base, 0x1115) {
                                Terrain::Infernal | Terrain::Corrupted | Terrain::Crystal | Terrain::Enchanted => Terrain::Grass,
                                o => o,
                            }
                        }
                    } else {
                        sea_at(r)
                    }
                }
                WorldTemplate::Pancake => {
                    if sq < 0.64 {
                        if sq > 0.59 { Terrain::Sand } else { land_or(Terrain::Grass, base, 0x1116) }
                    } else {
                        sea_at(r)
                    }
                }
                WorldTemplate::DormantVolcano => {
                    if sq < 0.76 {
                        if r < 0.10 {
                            if r < 0.045 { Terrain::Water } else { Terrain::Hills }
                        } else if r < 0.20 {
                            Terrain::Mountain
                        } else if sq > 0.70 {
                            Terrain::Sand
                        } else if r < 0.42 {
                            if rng(x, y, 0xD0A1) > 0.55 { Terrain::Hills } else { Terrain::Grass }
                        } else {
                            Terrain::Grass
                        }
                    } else {
                        sea_at(r)
                    }
                }
                WorldTemplate::Cheese => {
                    if r < 0.82 {
                        let hole = fbm(nx * 9.0 + 1.0, ny * 9.0 + 5.0, seed ^ 0xCEE5, 2);
                        if hole > 0.63 && r > 0.12 {
                            Terrain::Water
                        } else if r > 0.76 || rng(x, y, 0xCEE6) > 0.72 {
                            Terrain::Sand
                        } else if rng(x, y, 0xCEE7) > 0.8 {
                            Terrain::Hills
                        } else {
                            Terrain::Grass
                        }
                    } else {
                        sea_at(r)
                    }
                }
                WorldTemplate::BadApple => {
                    let stem = (nx - 0.5).abs() < 0.02 && ny > 0.06 && ny < 0.24;
                    if stem {
                        Terrain::Forest
                    } else if r < 0.76 {
                        if r > 0.58 {
                            Terrain::Mountain
                        } else if r > 0.54 {
                            Terrain::Hills
                        } else if rng(x, y, 0xA991) > 0.6 {
                            Terrain::Forest
                        } else {
                            Terrain::Grass
                        }
                    } else {
                        sea_at(r)
                    }
                }
                WorldTemplate::ChaosPearl => {
                    if r < 0.80 {
                        let ang = dy.atan2(dx);
                        let band = (((ang * std::f32::consts::FRAC_1_PI * 0.5 + r * 3.0) * 6.0).sin() * 0.5 + 0.5) * 3.0;
                        let idx = (((r * 5.0 + band) as usize) + (seed as usize)) % ALL_BIOMES.len();
                        let pick = ALL_BIOMES[idx];
                        if r > 0.74 {
                            Terrain::Sand
                        } else if pick == Terrain::DeepWater || pick == Terrain::Water || pick == Terrain::Shallow {
                            Terrain::Grass
                        } else {
                            pick
                        }
                    } else {
                        sea_at(r)
                    }
                }
                WorldTemplate::ChaosLasagna => {
                    if ny < 0.06 || ny > 0.94 {
                        Terrain::DeepWater
                    } else {
                        let row = ((ny - 0.06) / 0.88 * 10.0).floor() as usize;
                        let pick = ALL_BIOMES[(row + (seed as usize % 3)) % ALL_BIOMES.len()];
                        if matches!(pick, Terrain::DeepWater | Terrain::Water | Terrain::Shallow) {
                            Terrain::Grass
                        } else if pick == Terrain::Mountain || pick == Terrain::Snow {
                            Terrain::Hills
                        } else {
                            pick
                        }
                    }
                }
                WorldTemplate::Anthill => {
                    if r < 0.82 {
                        let tunnel = ((dx * 26.0).sin() + (dy * 22.0).cos()).abs() < 0.16 && r > 0.25;
                        if r > 0.76 {
                            Terrain::Sand
                        } else if r < 0.20 {
                            Terrain::Mountain
                        } else if tunnel {
                            Terrain::Shallow
                        } else if r < 0.45 || rng(x, y, 0xA471) > 0.72 {
                            Terrain::Hills
                        } else {
                            Terrain::Sand
                        }
                    } else {
                        sea_at(r)
                    }
                }
                WorldTemplate::Checkerboard => {
                    let cell = (min_dim / 8.0).max(4.0) as i32;
                    let cxi = (x as i32 / cell) + (y as i32 / cell);
                    if cxi % 2 == 0 {
                        if rng(x, y, 0xC4EC) > 0.72 { Terrain::Forest } else { Terrain::Grass }
                    } else if rng(x, y, 0xC4ED) > 0.8 {
                        Terrain::Shallow
                    } else {
                        Terrain::DeepWater
                    }
                }
                WorldTemplate::Cubicles => {
                    let cw = (w / cubicle_div).max(1);
                    let ch = (h / cubicle_div).max(1);
                    let wall = (x % cw) < 2 || (y % ch) < 2;
                    if wall {
                        Terrain::DeepWater
                    } else {
                        let b = ((x / cw) + (y / ch) * 3 + seed as usize) % 5;
                        match b {
                            0 => Terrain::Sand,
                            1 => Terrain::Forest,
                            2 => if rng(x, y, 0xC0B1) > 0.8 { Terrain::Hills } else { Terrain::Grass },
                            3 => Terrain::Grass,
                            _ => if rng(x, y, 0xC0B2) > 0.75 { Terrain::Flower } else { Terrain::Grass },
                        }
                    }
                }
                WorldTemplate::Empty => Terrain::DeepWater,
            };
        }
    }
}



fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Small stable hash for ids and counters. Returns a float in [0, 1).
fn mix_hash(a: u64, b: u64) -> f32 {
    let mut x = a
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ b.wrapping_mul(0xBF58_476D_1CE4_E5B9)
        ^ 0x94D0_49BB_1331_11EB;
    x ^= x >> 30;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^= x >> 31;
    (x >> 40) as f32 / 16_777_216.0
}

fn hash2(ix: i32, iy: i32, seed: u32) -> f32 {
    let mut h = (ix as u32)
        .wrapping_mul(0x27d4_eb2d)
        ^ (iy as u32).wrapping_mul(0x1656_67b1)
        ^ seed.wrapping_mul(0x9e37_79b1);
    h ^= h >> 15;
    h = h.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 13;
    h = h.wrapping_mul(0xc2b2_ae35);
    h ^= h >> 16;
    (h & 0x00ff_ffff) as f32 / 16_777_215.0
}

fn value_noise(x: f32, y: f32, seed: u32) -> f32 {
    let ix = x.floor() as i32;
    let iy = y.floor() as i32;
    let fx = x - ix as f32;
    let fy = y - iy as f32;
    let ux = fx * fx * (3.0 - 2.0 * fx);
    let uy = fy * fy * (3.0 - 2.0 * fy);
    let a = hash2(ix, iy, seed);
    let b = hash2(ix + 1, iy, seed);
    let c = hash2(ix, iy + 1, seed);
    let d = hash2(ix + 1, iy + 1, seed);
    let top = a + (b - a) * ux;
    let bot = c + (d - c) * ux;
    top + (bot - top) * uy
}

fn fbm(x: f32, y: f32, seed: u32, octaves: u32) -> f32 {
    let mut sum = 0.0;
    let mut amp = 0.5;
    let mut norm = 0.0;
    let mut freq = 1.0;
    for o in 0..octaves {
        sum += amp * value_noise(x * freq, y * freq, seed.wrapping_add(o.wrapping_mul(1013)));
        norm += amp;
        amp *= 0.5;
        freq *= 2.0;
    }
    sum / norm
}

fn can_stand(terrain: &[Terrain], x: f32, y: f32) -> bool {
    if x < 0.0 || y < 0.0 {
        return false;
    }
    let ix = x.floor() as usize;
    let iy = y.floor() as usize;
    if ix >= world_w() || iy >= world_h() {
        return false;
    }
    terrain[iy * world_w() + ix].is_walkable()
}

fn circle_cells(cx: f32, cy: f32, r: f32, mut f: impl FnMut(usize, i32, i32, f32)) {
    let x0 = ((cx - r - 1.0).floor() as i32).max(0);
    let x1 = ((cx + r + 1.0).ceil() as i32).min(world_w() as i32 - 1);
    let y0 = ((cy - r - 1.0).floor() as i32).max(0);
    let y1 = ((cy + r + 1.0).ceil() as i32).min(world_h() as i32 - 1);
    for y in y0..=y1 {
        for x in x0..=x1 {
            let dx = x as f32 + 0.5 - cx;
            let dy = y as f32 + 0.5 - cy;
            let d2 = dx * dx + dy * dy;
            if d2 <= r * r {
                f(y as usize * world_w() + x as usize, x, y, d2.sqrt());
            }
        }
    }
}

impl Game {
    pub fn new(seed: u32) -> Self {
        Self::new_with(seed, WorldOptions::default())
    }

    pub fn new_with(seed: u32, opts: WorldOptions) -> Self {
        let (nw, nh) = opts.size.dims();
        set_world_dims(nw, nh);
        let n = world_n();
        let mut game = Game {
            seed,
            terrain: vec![Terrain::DeepWater; n],
            structure: vec![Structure::None; n],
            fire: vec![0; n],
            lava_ttl: vec![0; n],
            owner: vec![0; n],
            city_grid: vec![0; n],
            ore: vec![0; n],
            relic: vec![0; n],
            kingdoms: vec![Kingdom {
                id: 0,
                alive: false,
                name: String::from("NONE"),
                race: Race::Human,
                color: 0xFFFFFF,
                settle_timer: 0.0,
                king: 0,
                culture: 0,
                religion: 0,
                language: 0,
                clan: 0,
                treasury: 0.0,
            }],
            cities: Vec::new(),
            creatures: Vec::new(),
            wars: Vec::new(),
            particles: Vec::new(),
            texts: Vec::new(),
            bolts: Vec::new(),
            log: Vec::new(),
            time: DAY_SECONDS * 0.2,
            speed: 1,
            tick_count: 0,
            shake: 0.0,
            rng: Rng::new(seed ^ 0x51ED_5EED),
            econ_timer: 0.0,
            diplo_timer: 0.0,
            next_creature_id: 1,
            laws: Laws::default(),
            age: Age::Hope,
            age_timer: 0.0,
            age_auto: true,
            cultures: Vec::new(),
            religions: Vec::new(),
            languages: Vec::new(),
            clans: Vec::new(),
            families: Vec::new(),
            subspecies: Vec::new(),
            fallen: Vec::new(),
            alliances: Vec::new(),
            relations: Vec::new(),
            history: Vec::new(),
            bombs: Vec::new(),
            disaster_timer: 28.0,
            event_timer: 34.0,
            show_names: true,
            show_tint: true,
            show_night: true,
            opts,
            layer: Layer::None,
            fav_items: Vec::new(),
            boats: Vec::new(),
            clouds: Vec::new(),
            plots: Vec::new(),
            print_terrain: Terrain::Grass,
            boat_seq: 0,
            plot_seq: 0,
            meta_timer: 0.0,
            extra_timer: 0.0,
            armies: Vec::new(),
            bandits: Vec::new(),
            weather: Weather::Clear,
            weather_timer: 45.0,
            damage: vec![0; n],
            sound_on: true,
            sfx: Vec::new(),
            army_seq: 0,
            bandit_seq: 0,
            bandit_timer: 40.0,
            rebel_timer: 8.0,
            slow: false,
            volume: 2,
            thoughts: Vec::new(),
            thought_timer: 1.5,
            samples: Vec::new(),
            history_timer: 0.0,
            trees: vec![0; n],
            tree_grow: vec![0; n],
            tree_timer: 0.0,
            tier: vec![0; n],
            site_target: vec![0; n],
            site_progress: vec![0; n],
            decay: vec![0; n],
        };
        game.generate_world();
        game.seed_initial_life();
        game.seed_initial_trees();
        game.recalc_city_stats();
        game.log.push(LogEntry {
            text: String::from("A NEW WORLD RISES - SHAPE IT AS YOU WISH"),
            color: LOG_INFO,
        });
        game.push_sample();
        game
    }

    fn generate_world(&mut self) {
        let terrain = generate_terrain(self.seed, self.opts, world_w(), world_h());
        self.terrain = terrain;
    }

    /// Colour preview of the terrain for the chosen seed and options.
    pub fn terrain_preview(seed: u32, opts: WorldOptions, out_w: usize, out_h: usize) -> Vec<u32> {
        let (w, h) = opts.size.dims();
        let terrain = generate_terrain(seed, opts, w, h);
        let ow = out_w.max(1);
        let oh = out_h.max(1);
        let mut out = vec![0u32; ow * oh];
        for py in 0..oh {
            let sy = (py * h / oh).min(h - 1);
            for px in 0..ow {
                let sx = (px * w / ow).min(w - 1);
                out[py * ow + px] = preview_color(terrain[sy * w + sx]);
            }
        }
        out
    }

    fn push_sample(&mut self) {
        let pop: u32 = self.cities.iter().filter(|c| c.alive).map(|c| c.pop).sum();
        let gold: u32 = self
            .cities
            .iter()
            .filter(|c| c.alive)
            .map(|c| c.gold.max(0.0) as u32)
            .sum();
        self.samples.push(Sample {
            pop,
            wars: self.wars.len().min(u16::MAX as usize) as u16,
            gold,
        });
        if self.samples.len() > MAX_SAMPLES {
            let extra = self.samples.len() - MAX_SAMPLES;
            self.samples.drain(0..extra);
        }
    }

    fn update_history(&mut self, dt: f32) {
        self.history_timer += dt;
        if self.history_timer >= SAMPLE_EVERY {
            self.history_timer = 0.0;
            self.push_sample();
        }
    }

    fn update_thoughts(&mut self, dt: f32) {
        for t in &mut self.thoughts {
            t.ttl -= dt;
        }
        self.thoughts.retain(|t| t.ttl > 0.0);
        if self.thoughts.len() > 8 {
            let extra = self.thoughts.len() - 8;
            self.thoughts.drain(0..extra);
        }
        self.thought_timer -= dt;
        if self.thought_timer > 0.0 {
            return;
        }
        // Thought bubbles use their own tiny generator so the main RNG stream
        // (and a loaded save) stays deterministic.
        let mut state = self
            .tick_count
            .wrapping_mul(0x9E37_79B9_7F4A_7C15)
            .wrapping_add(self.creatures.len() as u64)
            ^ 0xD1B5_4A32_D192_ED03;
        let mut next = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        self.thought_timer = 1.1 + (next() % 1000) as f32 / 1000.0 * 1.2;
        let n = self.creatures.len();
        if n == 0 || self.thoughts.len() >= 8 {
            return;
        }
        for _ in 0..10 {
            let ci = (next() % n as u64) as usize;
            let cr = &self.creatures[ci];
            if !cr.kind.is_person() || cr.hp <= 0.0 {
                continue;
            }
            if self.thoughts.iter().any(|t| t.id == cr.id) {
                continue;
            }
            let id = cr.id;
            let kingdom = cr.kingdom;
            let role = cr.role;
            let hungry = cr.hunger < 35.0;
            let burning = cr.burning > 0.0;
            let at_war = kingdom != 0 && self.kingdom_at_war(kingdom);
            let text = if burning {
                "HOT HOT HOT!"
            } else if hungry {
                "I AM HUNGRY"
            } else if at_war && role == Role::Soldier {
                "FOR THE KING!"
            } else if self.is_night() && next() & 1 == 0 {
                "SO TIRED"
            } else if matches!(self.weather, Weather::Storm | Weather::Rain) {
                "BAD WEATHER"
            } else if matches!(self.weather, Weather::Snow) {
                "BRRR!"
            } else {
                let lines = [
                    "HELLO!",
                    "WHAT A DAY",
                    "NICE PLACE",
                    "HAIL THE KING!",
                    "FOR THE REALM!",
                    "GOLD GOLD GOLD",
                    "GOOD HARVEST",
                ];
                lines[(next() % lines.len() as u64) as usize]
            };
            self.thoughts.push(Thought {
                id,
                text,
                ttl: 2.4,
            });
            break;
        }
    }

    /// Rename a creature. Returns false when the name is empty or the creature is gone.
    pub fn rename_creature(&mut self, id: u64, name: &str) -> bool {
        let name = clean_name(name);
        if name.is_empty() {
            return false;
        }
        for c in &mut self.creatures {
            if c.id == id {
                c.name = name;
                return true;
            }
        }
        false
    }

    /// Rename a city city.
    pub fn rename_city(&mut self, ci: usize, name: &str) -> bool {
        let name = clean_name(name);
        if name.is_empty() {
            return false;
        }
        if let Some(c) = self.cities.get_mut(ci) {
            if c.alive {
                c.name = name;
                return true;
            }
        }
        false
    }

    /// Rename a kingdom.
    pub fn rename_kingdom(&mut self, k: u16, name: &str) -> bool {
        let name = clean_name(name);
        if name.is_empty() {
            return false;
        }
        if let Some(kd) = self.kingdoms.get_mut(k as usize) {
            if kd.alive {
                kd.name = name;
                return true;
            }
        }
        false
    }

    fn site_quality(&self, cx: i32, cy: i32, race: Race) -> f32 {
        let mut land = 0.0f32;
        let mut score = 0.0f32;
        for dy in -5..=5 {
            for dx in -5..=5 {
                if dx * dx + dy * dy > 30 {
                    continue;
                }
                let x = cx + dx;
                let y = cy + dy;
                if !in_bounds(x, y) {
                    continue;
                }
                let t = self.terrain[y as usize * world_w() + x as usize];
                if t.is_buildable() {
                    land += 1.0;
                    score += 1.0;
                    score += match (race, t) {
                        (Race::Human, Terrain::Grass) => 0.6,
                        (Race::Human, Terrain::Sand) => 0.4,
                        (Race::Elf, Terrain::Forest) => 1.3,
                        (Race::Elf, Terrain::Grass) => 0.5,
                        (Race::Dwarf, Terrain::Hills) => 1.4,
                        (Race::Dwarf, Terrain::Grass) => 0.2,
                        (Race::Orc, Terrain::Sand) => 0.6,
                        (Race::Orc, Terrain::Forest) => 0.4,
                        (Race::Orc, Terrain::Grass) => 0.3,
                        (Race::Evolved(_), Terrain::Grass) => 0.35,
                        (Race::Evolved(_), Terrain::Forest) => 0.25,
                        _ => 0.0,
                    };
                } else if t.is_water() {
                    score -= 0.25;
                }
            }
        }
        if land < 22.0 {
            return -1000.0 + land;
        }
        score + land * 0.2
    }

    fn choose_site(&mut self, race: Race, min_dist: f32) -> Option<(i32, i32)> {
        let cities: Vec<(i32, i32)> = self
            .cities
            .iter()
            .filter(|c| c.alive)
            .map(|c| (c.cx as i32, c.cy as i32))
            .collect();
        let mut best: Option<(i32, i32)> = None;
        let mut best_score = f32::NEG_INFINITY;
        let min_d2 = min_dist * min_dist;
        for _ in 0..2600 {
            let x = self.rng.range(8, world_w() as i32 - 8);
            let y = self.rng.range(7, world_h() as i32 - 7);
            let i = y as usize * world_w() + x as usize;
            if !self.terrain[i].is_buildable() || self.owner[i] != 0 {
                continue;
            }
            let too_close = cities.iter().any(|&(cx, cy)| {
                let dx = (cx - x) as f32;
                let dy = (cy - y) as f32;
                dx * dx + dy * dy < min_d2
            });
            if too_close {
                continue;
            }
            let score = self.site_quality(x, y, race) + self.rng.f32() * 4.0;
            if score > best_score {
                best_score = score;
                best = Some((x, y));
            }
        }
        best
    }

    fn seed_initial_life(&mut self) {
        let mut founded = Vec::new();
        for race in Race::ALL {
            let mut site = None;
            for min_dist in [24.0f32, 19.0, 14.0, 10.0] {
                if let Some(s) = self.choose_site(race, min_dist) {
                    site = Some(s);
                    break;
                }
            }
            if let Some((x, y)) = site {
                if let Some(ci) = self.found_city(x, y, race, None, true, 0) {
                    founded.push(ci);
                }
            }
        }
        // Guarantee at least a couple of kingdoms on very fragmented maps.
        if founded.len() < 2 {
            for race in Race::ALL {
                if founded.len() >= 3 {
                    break;
                }
                for attempt in 0..400 {
                    let x = self.rng.range(6, world_w() as i32 - 6);
                    let y = self.rng.range(5, world_h() as i32 - 5);
                    let i = y as usize * world_w() + x as usize;
                    if self.terrain[i].is_buildable() && self.owner[i] == 0 {
                        if let Some(ci) = self.found_city(x, y, race, None, true, 0) {
                            founded.push(ci);
                            break;
                        }
                    }
                    let _ = attempt;
                }
            }
        }
        self.spawn_initial_animals();
    }

    fn spawn_initial_animals(&mut self) {
        let mut herds = 0;
        for _ in 0..600 {
            if herds >= 6 {
                break;
            }
            let x = self.rng.range(4, world_w() as i32 - 4);
            let y = self.rng.range(4, world_h() as i32 - 4);
            let i = y as usize * world_w() + x as usize;
            if !self.terrain[i].is_buildable() || self.owner[i] != 0 || self.fire[i] > 0 {
                continue;
            }
            let count = self.rng.range(3, 7);
            let mut placed = 0;
            for _ in 0..count * 2 {
                if placed >= count {
                    break;
                }
                let ox = x as f32 + 0.5 + self.rng.range_f32(-2.0, 2.0);
                let oy = y as f32 + 0.5 + self.rng.range_f32(-2.0, 2.0);
                let age = 20.0 + self.rng.f32() * 25.0;
                if self
                    .add_creature(CreatureKind::Sheep, ox, oy, 0, NO_CITY, Role::Civilian, age)
                    .is_some()
                {
                    placed += 1;
                }
            }
            if placed > 0 {
                herds += 1;
            }
        }
        let mut packs = 0;
        for _ in 0..300 {
            if packs >= 4 {
                break;
            }
            let x = self.rng.range(5, world_w() as i32 - 5);
            let y = self.rng.range(5, world_h() as i32 - 5);
            let i = y as usize * world_w() + x as usize;
            if !self.terrain[i].is_buildable() || self.owner[i] != 0 || self.fire[i] > 0 {
                continue;
            }
            let count = self.rng.range(1, 3);
            let mut placed = 0;
            for _ in 0..count * 2 {
                if placed >= count {
                    break;
                }
                let ox = x as f32 + 0.5 + self.rng.range_f32(-2.0, 2.0);
                let oy = y as f32 + 0.5 + self.rng.range_f32(-2.0, 2.0);
                let age = 25.0 + self.rng.f32() * 25.0;
                if self
                    .add_creature(CreatureKind::Wolf, ox, oy, 0, NO_CITY, Role::Civilian, age)
                    .is_some()
                {
                    placed += 1;
                }
            }
            if placed > 0 {
                packs += 1;
            }
        }
        let extras: [(CreatureKind, i32, i32, i32); 8] = [
            (CreatureKind::Chicken, 2, 2, 4),
            (CreatureKind::Cow, 2, 1, 3),
            (CreatureKind::Rabbit, 2, 2, 4),
            (CreatureKind::Fox, 2, 1, 2),
            (CreatureKind::Bear, 1, 1, 2),
            (CreatureKind::Monkey, 1, 1, 3),
            (CreatureKind::Piranha, 2, 2, 4),
            (CreatureKind::Crab, 1, 1, 3),
        ];
        for (kind, herds_wanted, min_c, max_c) in extras {
            let mut done = 0;
            for _ in 0..300 {
                if done >= herds_wanted {
                    break;
                }
                let x = self.rng.range(4, world_w() as i32 - 4);
                let y = self.rng.range(4, world_h() as i32 - 4);
                let i = y as usize * world_w() + x as usize;
                if !self.terrain[i].is_buildable() || self.owner[i] != 0 || self.fire[i] > 0 {
                    continue;
                }
                let count = self.rng.range(min_c, max_c + 1);
                let mut placed = 0;
                for _ in 0..count * 2 {
                    if placed >= count {
                        break;
                    }
                    let ox = x as f32 + 0.5 + self.rng.range_f32(-2.0, 2.0);
                    let oy = y as f32 + 0.5 + self.rng.range_f32(-2.0, 2.0);
                    let age = 10.0 + self.rng.f32() * 25.0;
                    if self
                        .add_creature(kind, ox, oy, 0, NO_CITY, Role::Civilian, age)
                        .is_some()
                    {
                        placed += 1;
                    }
                }
                if placed > 0 {
                    done += 1;
                }
            }
        }
    }
}

impl Game {
    fn set_terrain_raw(&mut self, i: usize, t: Terrain) {
        if self.terrain[i] == t {
            if t == Terrain::Lava && self.lava_ttl[i] == 0 {
                self.lava_ttl[i] = 80;
            }
            return;
        }
        self.terrain[i] = t;
        // A changed ground can no longer hold its old tree. New saplings are
        // planted by the forest spread and seeding code.
        self.trees[i] = 0;
        self.tree_grow[i] = 0;
        if !t.is_walkable() {
            self.structure[i] = Structure::None;
            self.owner[i] = 0;
            self.city_grid[i] = 0;
            self.fire[i] = 0;
            self.tier[i] = 0;
            self.site_target[i] = 0;
            self.site_progress[i] = 0;
            self.decay[i] = 0;
        }
        if t == Terrain::Lava {
            self.lava_ttl[i] = 70 + self.rng.range(0, 60) as u8;
            self.fire[i] = 0;
        } else {
            self.lava_ttl[i] = 0;
        }
        if matches!(t, Terrain::Mountain | Terrain::Snow) {
            self.fire[i] = 0;
        }
    }

    pub fn add_text(&mut self, x: f32, y: f32, text: impl Into<String>, color: u32) {
        if self.texts.len() >= 26 {
            self.texts.remove(0);
        }
        let life = 3.0;
        self.texts.push(FloatingText {
            x,
            y,
            text: text.into(),
            color,
            life,
        });
    }

    pub fn emit(
        &mut self,
        x: f32,
        y: f32,
        vx: f32,
        vy: f32,
        life: f32,
        w: f32,
        h: f32,
        color: u32,
        gravity: f32,
    ) {
        if self.particles.len() >= 720 {
            return;
        }
        self.particles.push(Particle {
            x,
            y,
            vx,
            vy,
            life,
            max_life: life,
            w,
            h,
            color,
            gravity,
        });
    }

    fn find_walkable_f32(&self, x: f32, y: f32, max_r: i32) -> Option<(f32, f32)> {
        let ix = x.floor() as i32;
        let iy = y.floor() as i32;
        if in_bounds(ix, iy) {
            let i = iy as usize * world_w() + ix as usize;
            if self.terrain[i].is_walkable() && self.fire[i] == 0 {
                return Some((
                    x.clamp(ix as f32 + 0.1, ix as f32 + 0.9),
                    y.clamp(iy as f32 + 0.1, iy as f32 + 0.9),
                ));
            }
        }
        let mut best = None;
        let mut best_d2 = f32::MAX;
        let r = max_r.max(0);
        for dy in -r..=r {
            for dx in -r..=r {
                let x2 = ix + dx;
                let y2 = iy + dy;
                if !in_bounds(x2, y2) {
                    continue;
                }
                let i = y2 as usize * world_w() + x2 as usize;
                if self.terrain[i].is_walkable() && self.fire[i] == 0 {
                    let px = x2 as f32 + 0.5;
                    let py = y2 as f32 + 0.5;
                    let d2 = (px - x) * (px - x) + (py - y) * (py - y);
                    if d2 < best_d2 {
                        best_d2 = d2;
                        best = Some((px, py));
                    }
                }
            }
        }
        best
    }

    fn add_creature(
        &mut self,
        kind: CreatureKind,
        x: f32,
        y: f32,
        kingdom: u16,
        city: usize,
        role: Role,
        age: f32,
    ) -> Option<usize> {
        if self.creatures.len() >= MAX_CREATURES {
            return None;
        }
        let (sx, sy) = self.find_spawn_pos(kind, x, y)?;
        let is_person = kind.is_person();
        let (base_hp, lifespan) = if is_person {
            let hp = if role == Role::Soldier { 18.0 } else { 10.0 };
            (hp, 130.0 + self.rng.f32() * 70.0)
        } else {
            let info = kind.info();
            (info.hp, info.lifespan * (0.7 + self.rng.f32() * 0.6))
        };
        let traits = self.roll_traits(is_person);
        let max_hp = base_hp * traits.hp_mul();
        let lifespan = (lifespan * traits.lifespan_mul() + traits.lifespan_add()).max(1.0);
        let breed_cd = 8.0 + self.rng.f32() * 10.0;
        let name = if is_person {
            self.gen_person_name(kind.race().unwrap_or(Race::Human))
        } else {
            String::new()
        };
        let gender = if self.rng.chance(0.5) {
            Gender::Female
        } else {
            Gender::Male
        };
        let idx = self.creatures.len();
        let id = self.next_creature_id;
        self.next_creature_id += 1;
        self.creatures.push(Creature {
            id,
            kind,
            x: sx,
            y: sy,
            hp: max_hp,
            max_hp,
            age,
            lifespan,
            kingdom,
            city,
            role,
            tx: sx,
            ty: sy,
            think: 0.0,
            attack_cd: 0.0,
            breed_cd,
            infected: traits.carrier(),
            gear: u16::MAX,
            weapon: weapon_for(kind, role),
            traits,
            burning: 0.0,
            bleeding: 0.0,
            poisoned: 0.0,
            stunned: 0.0,
            blessed: 0.0,
            name,
            gender,
            hunger: 100.0,
            xp: 0.0,
            level: 1,
            clan: 0,
            culture: 0,
            religion: 0,
            language: 0,
            favorite: false,
            parent_a: 0,
            parent_b: 0,
            partner: 0,
            family: 0,
            subspecies: 0,
            phenotype: 0,
            generation: 0,
            diplo: if is_person { 1 + self.rng.index(10) as u8 } else { 0 },
            warfare: if is_person { 1 + self.rng.index(10) as u8 } else { 0 },
            steward: if is_person { 1 + self.rng.index(10) as u8 } else { 0 },
            intel: if is_person { 1 + self.rng.index(10) as u8 } else { 0 },
        });
        if is_person || kind.info().breed {
            let sub = self.assign_subspecies(kind, sx, sy);
            let ph = self.pick_spawn_phenotype(sub, kind, id);
            self.creatures[idx].subspecies = sub;
            self.creatures[idx].phenotype = ph;
        }
        Some(idx)
    }

    fn find_spawn_pos(&self, kind: CreatureKind, x: f32, y: f32) -> Option<(f32, f32)> {
        let hab = kind.info().habitat;
        match hab {
            Habitat::Air => Some((
                x.clamp(0.6, world_w() as f32 - 0.6),
                y.clamp(0.6, world_h() as f32 - 0.6),
            )),
            Habitat::Land => self.find_walkable_f32(x, y, 2),
            Habitat::Water | Habitat::Amphibious => {
                let ix = x.floor() as i32;
                let iy = y.floor() as i32;
                let ok = |cx: i32, cy: i32| -> bool {
                    if !in_bounds(cx, cy) {
                        return false;
                    }
                    let t = self.terrain[cy as usize * world_w() + cx as usize];
                    match hab {
                        Habitat::Water => t.is_water(),
                        _ => t.is_walkable() || t.is_water(),
                    }
                };
                if ok(ix, iy) {
                    return Some((
                        x.clamp(0.2, world_w() as f32 - 0.2),
                        y.clamp(0.2, world_h() as f32 - 0.2),
                    ));
                }
                for r in 1..=8i32 {
                    for dy in -r..=r {
                        for dx in -r..=r {
                            if dx.abs() != r && dy.abs() != r {
                                continue;
                            }
                            if ok(ix + dx, iy + dy) {
                                return Some((
                                    (ix + dx) as f32 + 0.5,
                                    (iy + dy) as f32 + 0.5,
                                ));
                            }
                        }
                    }
                }
                if hab == Habitat::Amphibious {
                    self.find_walkable_f32(x, y, 3)
                } else {
                    None
                }
            }
        }
    }

    fn gen_person_name(&mut self, race: Race) -> String {
        let list: &[&str] = match race {
            Race::Human => &HUMAN_NAMES,
            Race::Elf => &ELF_NAMES,
            Race::Dwarf => &DWARF_NAMES,
            Race::Orc => &ORC_NAMES,
            Race::Evolved(_) => &HUMAN_NAMES,
        };
        String::from(list[self.rng.index(list.len())])
    }

    pub fn family_by_id(&self, id: u16) -> Option<&Family> {
        if id == 0 {
            None
        } else {
            self.families.get((id - 1) as usize)
        }
    }

    pub fn subspecies_by_id(&self, id: u16) -> Option<&Subspecies> {
        if id == 0 {
            None
        } else {
            self.subspecies.get((id - 1) as usize)
        }
    }

    /// Direct and indirect children of a creature.
    pub fn descendant_count(&self, id: u64) -> usize {
        let mut count = 0usize;
        let mut stack = vec![id];
        let mut guard = 0usize;
        while let Some(pid) = stack.pop() {
            guard += 1;
            if guard > 4096 {
                break;
            }
            for c in &self.creatures {
                if c.kind.is_person() && (c.parent_a == pid || c.parent_b == pid) {
                    count += 1;
                    stack.push(c.id);
                }
            }
        }
        count
    }

    fn creature_parents(&self, id: u64) -> (u64, u64) {
        if let Some(c) = self.creature_by_id(id) {
            (c.parent_a, c.parent_b)
        } else if let Some(f) = self.fallen.iter().find(|f| f.id == id) {
            (f.parent_a, f.parent_b)
        } else {
            (0, 0)
        }
    }

    fn creature_children(&self, id: u64) -> Vec<u64> {
        let mut out: Vec<u64> = Vec::new();
        for c in &self.creatures {
            if c.hp > 0.0 && c.kind.is_person() && (c.parent_a == id || c.parent_b == id) {
                out.push(c.id);
            }
        }
        for f in &self.fallen {
            if (f.parent_a == id || f.parent_b == id) && !out.contains(&f.id) {
                out.push(f.id);
            }
        }
        out.sort_unstable();
        out
    }

    fn tree_node_info(&self, id: u64) -> Option<FamilyTreeNode> {
        if let Some(c) = self.creature_by_id(id) {
            let color = self
                .family_by_id(c.family)
                .map(|f| f.color)
                .or_else(|| self.subspecies_by_id(c.subspecies).map(|s| s.color))
                .unwrap_or(0x9AA2AC);
            let name = if c.name.is_empty() {
                String::from(c.kind.name())
            } else {
                c.name.clone()
            };
            Some(FamilyTreeNode {
                id,
                name,
                generation: c.generation.max(1),
                alive: true,
                color,
            })
        } else if let Some(f) = self.fallen.iter().find(|f| f.id == id) {
            let color = self
                .family_by_id(f.family)
                .map(|f| f.color)
                .or_else(|| self.subspecies_by_id(f.subspecies).map(|s| s.color))
                .unwrap_or(0x9AA2AC);
            let name = if f.name.is_empty() {
                String::from(f.kind.name())
            } else {
                f.name.clone()
            };
            Some(FamilyTreeNode {
                id,
                name,
                generation: f.generation.max(1),
                alive: false,
                color,
            })
        } else {
            None
        }
    }

    /// Build a small family tree: up to 4 ancestor rows and 3 descendant rows
    /// around the focus creature. Includes dead relatives from the archive.
    pub fn family_tree(&self, focus_id: u64) -> Option<FamilyTree> {
        const MAX_UP: usize = 4;
        const MAX_DOWN: usize = 3;
        const MAX_PER_ROW: usize = 6;
        self.tree_node_info(focus_id)?;
        let mut up_levels: Vec<Vec<u64>> = vec![vec![focus_id]];
        let mut seen: Vec<u64> = vec![focus_id];
        let mut frontier = vec![focus_id];
        for _ in 0..MAX_UP {
            let mut next: Vec<u64> = Vec::new();
            for id in frontier {
                let (pa, pb) = self.creature_parents(id);
                for p in [pa, pb] {
                    if p != 0 && !seen.contains(&p) && next.len() < MAX_PER_ROW {
                        seen.push(p);
                        next.push(p);
                    }
                }
            }
            if next.is_empty() {
                break;
            }
            up_levels.push(next.clone());
            frontier = next;
        }
        let mut down_levels: Vec<Vec<u64>> = Vec::new();
        let mut down_seen: Vec<u64> = vec![focus_id];
        let mut frontier = vec![focus_id];
        for _ in 0..MAX_DOWN {
            let mut next: Vec<u64> = Vec::new();
            for id in frontier {
                for cid in self.creature_children(id) {
                    if !down_seen.contains(&cid)
                        && !seen.contains(&cid)
                        && next.len() < MAX_PER_ROW
                    {
                        down_seen.push(cid);
                        next.push(cid);
                    }
                }
            }
            if next.is_empty() {
                break;
            }
            down_levels.push(next.clone());
            frontier = next;
        }
        let mut rows: Vec<Vec<u64>> = Vec::new();
        for row in up_levels[1..].iter().rev() {
            rows.push(row.clone());
        }
        rows.push(vec![focus_id]);
        rows.extend(down_levels);
        let mut nodes: Vec<FamilyTreeNode> = Vec::new();
        for row in &rows {
            for &id in row {
                if let Some(info) = self.tree_node_info(id) {
                    nodes.push(info);
                }
            }
        }
        let mut links: Vec<(u64, u64)> = Vec::new();
        for n in &nodes {
            let (pa, pb) = self.creature_parents(n.id);
            for p in [pa, pb] {
                if p != 0
                    && nodes.iter().any(|x| x.id == p)
                    && !links.contains(&(p, n.id))
                {
                    links.push((p, n.id));
                }
            }
        }
        Some(FamilyTree {
            rows,
            nodes,
            links,
            focus: focus_id,
        })
    }

    /// Keep a small record of dead creatures so family trees still show them.
    fn archive_dead(&mut self) {
        if self.creatures.iter().all(|c| c.hp > 0.0) {
            return;
        }
        let now = self.time;
        let mut added: Vec<Fallen> = Vec::new();
        for c in &self.creatures {
            if c.hp <= 0.0 {
                added.push(Fallen {
                    id: c.id,
                    name: c.name.clone(),
                    kind: c.kind,
                    gender: c.gender,
                    generation: c.generation,
                    parent_a: c.parent_a,
                    parent_b: c.parent_b,
                    family: c.family,
                    subspecies: c.subspecies,
                    phenotype: c.phenotype,
                    died_at: now,
                });
            }
        }
        for f in added {
            if self.fallen.iter().any(|x| x.id == f.id) {
                continue;
            }
            if self.fallen.len() >= 2048 {
                self.fallen.remove(0);
            }
            self.fallen.push(f);
        }
    }

    /// Names of the direct ancestors from oldest to youngest, then the creature.
    pub fn bloodline(&self, cr: &Creature) -> Vec<String> {
        let mut names: Vec<String> = vec![cr.name.clone()];
        let mut cur = cr.parent_a;
        for _ in 0..4 {
            if cur == 0 {
                break;
            }
            let Some(p) = self.creature_by_id(cur) else {
                break;
            };
            names.push(p.name.clone());
            cur = p.parent_a;
        }
        names.reverse();
        names
    }

    fn gen_subspecies_name(&self, kind: CreatureKind, salt: u64) -> String {
        let base = kind.info().name;
        let n = SUB_EPITHETS.len() as f32;
        for attempt in 0..48u64 {
            let h = mix_hash(salt.wrapping_mul(131).wrapping_add(attempt), kind as u64);
            let ep = SUB_EPITHETS[((h * n) as usize) % SUB_EPITHETS.len()];
            let cand = format!("{} {}", ep, base);
            if self.subspecies.iter().all(|s| s.name != cand) {
                return cand;
            }
        }
        format!("{} {}", base, salt.wrapping_add(1) % 1000)
    }

    fn phenotype_group(kind: CreatureKind) -> (usize, usize) {
        if kind.is_person() {
            (0, 6)
        } else {
            (6, PHENOTYPE_COUNT)
        }
    }

    fn new_sub_phenotypes(&self, kind: CreatureKind, salt: u64) -> u32 {
        let (lo, hi) = Self::phenotype_group(kind);
        let span = (hi - lo) as f32;
        let a = lo + ((mix_hash(salt, 0x901) * span) as usize) % (hi - lo);
        let mut b = lo + ((mix_hash(salt, 0x902) * span) as usize) % (hi - lo);
        if b == a {
            b = lo + ((a - lo + 1) % (hi - lo));
        }
        (1u32 << a) | (1u32 << b)
    }

    fn expand_phenotypes(&self, mask: u32, kind: CreatureKind, salt: u64) -> u32 {
        if mask == 0 {
            return self.new_sub_phenotypes(kind, salt);
        }
        let (lo, hi) = Self::phenotype_group(kind);
        let span = (hi - lo) as f32;
        let p = lo + ((mix_hash(salt, 0x903) * span) as usize) % (hi - lo);
        mask | (1u32 << p)
    }

    fn pick_allowed_phenotype(&self, mask: u32, salt: u64) -> u8 {
        let mut opts: Vec<u8> = Vec::new();
        for i in 0..PHENOTYPE_COUNT {
            if mask & (1 << i) != 0 {
                opts.push(i as u8);
            }
        }
        if opts.is_empty() {
            return 0;
        }
        let i = ((mix_hash(salt, 0x904) * opts.len() as f32) as usize) % opts.len();
        opts[i]
    }

    fn pick_spawn_phenotype(&self, sub: u16, kind: CreatureKind, salt: u64) -> u8 {
        match self.subspecies_by_id(sub) {
            Some(s) => self.pick_allowed_phenotype(s.phenotypes, salt),
            None => {
                // Fallback to any phenotype of the right group.
                let (lo, hi) = Self::phenotype_group(kind);
                let mut mask = 0u32;
                for i in lo..hi {
                    mask |= 1 << i;
                }
                self.pick_allowed_phenotype(mask, salt)
            }
        }
    }

    /// Give a new creature the subspecies of a nearby same-kind creature, or
    /// start a new subspecies when none is close.
    fn assign_subspecies(&mut self, kind: CreatureKind, x: f32, y: f32) -> u16 {
        let mut best: Option<(u16, f32)> = None;
        for c in &self.creatures {
            if c.hp > 0.0 && c.kind == kind && c.subspecies != 0 {
                let dx = c.x - x;
                let dy = c.y - y;
                let d = dx * dx + dy * dy;
                if d <= 64.0 && best.map_or(true, |(_, bd)| d < bd) {
                    best = Some((c.subspecies, d));
                }
            }
        }
        if let Some((sid, _)) = best {
            return sid;
        }
        let n = self.subspecies.len();
        if n >= MAX_SUBSPECIES {
            return 0;
        }
        let id = (n + 1) as u16;
        let salt = (id as u64) ^ (kind as u64).wrapping_mul(7919);
        let name = self.gen_subspecies_name(kind, salt);
        let phenotypes = self.new_sub_phenotypes(kind, salt);
        let color = SUB_COLORS[n % SUB_COLORS.len()];
        self.subspecies.push(Subspecies {
            id,
            alive: true,
            name,
            kind,
            parent: 0,
            phenotypes,
            birth_traits: TraitMask::EMPTY,
            color,
            births: 0,
            level: 1,
        });
        id
    }

    /// Children usually keep their mother's subspecies. Now and then a child
    /// splits off as a new subspecies with one new trait.
    fn assign_birth_subspecies(&mut self, parent_sub: u16, kind: CreatureKind, salt: u64) -> u16 {
        if parent_sub != 0 && mix_hash(salt, 0x5AB1) < 0.05 && self.subspecies.len() < MAX_SUBSPECIES {
            let p = match self.subspecies_by_id(parent_sub) {
                Some(p) => p.clone(),
                None => return parent_sub,
            };
            let n = self.subspecies.len();
            let id = (n + 1) as u16;
            let phenotypes = self.expand_phenotypes(p.phenotypes, kind, salt ^ 0x77);
            let name = self.gen_subspecies_name(kind, salt ^ 0xABCD);
            let mut birth_traits = p.birth_traits;
            let start = (mix_hash(salt, 0x5AB2) * BIRTH_TRAITS.len() as f32) as usize;
            for i in 0..BIRTH_TRAITS.len() {
                let t = BIRTH_TRAITS[(start + i) % BIRTH_TRAITS.len()];
                if !birth_traits.has(t) && !birth_traits.conflicts(t) {
                    birth_traits.insert(t);
                    break;
                }
            }
            let color = SUB_COLORS[n % SUB_COLORS.len()];
            self.subspecies.push(Subspecies {
                id,
                alive: true,
                name,
                kind,
                parent: parent_sub,
                phenotypes,
                birth_traits,
                color,
                births: 0,
                level: 1,
            });
            return id;
        }
        parent_sub
    }

    fn pick_birth_phenotype(&self, sub: u16, pa: u8, pb: u8, salt: u64) -> u8 {
        let Some(s) = self.subspecies_by_id(sub) else {
            return pa;
        };
        let mask = s.phenotypes;
        let allow = |p: u8| (p as usize) < PHENOTYPE_COUNT && (mask & (1u32 << p)) != 0;
        if pa == pb && allow(pa) && mix_hash(salt, 0x201) < 0.9 {
            return pa;
        }
        if allow(pa) && allow(pb) {
            return if mix_hash(salt, 0x202) < 0.5 { pa } else { pb };
        }
        if allow(pa) && mix_hash(salt, 0x203) < 0.6 {
            return pa;
        }
        if allow(pb) {
            return pb;
        }
        self.pick_allowed_phenotype(mask, salt)
    }

    /// Count a birth for a subspecies. Enough births raise its level and add a
    /// new birth trait that all later children inherit.
    fn register_subspecies_birth(&mut self, sub: u16, salt: u64) {
        if sub == 0 {
            return;
        }
        let mut leveled: Option<(String, u8, TraitKind)> = None;
        if let Some(s) = self.subspecies.get_mut((sub - 1) as usize) {
            s.alive = true;
            s.births += 1;
            let need = 12 * s.level as u32;
            if s.births >= need && s.level < 5 {
                s.births = 0;
                s.level += 1;
                let mask = s.birth_traits;
                let start = (mix_hash(salt, 0xB17) * BIRTH_TRAITS.len() as f32) as usize;
                for i in 0..BIRTH_TRAITS.len() {
                    let t = BIRTH_TRAITS[(start + i) % BIRTH_TRAITS.len()];
                    if !mask.has(t) && !mask.conflicts(t) {
                        s.birth_traits.insert(t);
                        leveled = Some((s.name.clone(), s.level, t));
                        break;
                    }
                }
            }
        }
        if let Some((nm, lv, t)) = leveled {
            let tn = traits::TRAITS[t as usize].name;
            self.log.push(LogEntry {
                text: format!("SUBSPECIES {} REACHES LEVEL {} - {}", nm, lv, tn),
                color: LOG_GOOD,
            });
        }
    }

    fn gen_family_name(&self, founder: &str) -> String {
        let mut base: String = founder
            .chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .take(12)
            .collect();
        if base.is_empty() {
            base = String::from("NEW");
        }
        let salt = self.families.len() as u64;
        for attempt in 0..FAMILY_SUFFIX.len() as u64 {
            let h = mix_hash(salt, attempt ^ 0xFA);
            let suf = FAMILY_SUFFIX[((h * FAMILY_SUFFIX.len() as f32) as usize) % FAMILY_SUFFIX.len()];
            let cand = format!("{}{}", base, suf);
            if self.families.iter().all(|f| f.name != cand) {
                return cand;
            }
        }
        format!("{}{}", base, self.families.len() + 2)
    }

    /// Create or reuse the family of a couple that has a child. Returns the
    /// family id and the generation of the child.
    fn assign_family_birth(
        &mut self,
        p1_idx: Option<usize>,
        mate_idx: Option<usize>,
        kind: CreatureKind,
        sub: u16,
    ) -> (u16, u16) {
        let Some(pi) = p1_idx else {
            return (0, 1);
        };
        let (id1, name1, fam1, gen1) = {
            let c = &self.creatures[pi];
            (c.id, c.name.clone(), c.family, c.generation)
        };
        let (id2, name2, fam2, gen2) = match mate_idx {
            Some(mi) => {
                let c = &self.creatures[mi];
                (c.id, c.name.clone(), c.family, c.generation)
            }
            None => (0u64, String::new(), 0u16, 0u16),
        };
        let mut fid = 0u16;
        for f in &self.families {
            if (f.head_a == id1 && f.head_b == id2) || (f.head_a == id2 && f.head_b == id1) {
                fid = f.id;
                break;
            }
        }
        if fid != 0 {
            let gen = gen1.max(gen2).saturating_add(1).clamp(1, 999);
            return (fid, gen);
        }
        if self.families.len() >= MAX_FAMILIES {
            return (0, gen1.max(gen2).saturating_add(1).clamp(1, 999));
        }
        let n = self.families.len();
        let id = (n + 1) as u16;
        let name = self.gen_family_name(&name1);
        let color = FAMILY_COLORS[n % FAMILY_COLORS.len()];
        self.families.push(Family {
            id,
            alive: true,
            name,
            kind,
            subspecies: sub,
            color,
            founder_a: name1,
            founder_b: name2,
            origin_a: fam1,
            origin_b: fam2,
            head_a: id1,
            head_b: id2,
            founded: self.time,
        });
        fid = id;
        self.creatures[pi].family = fid;
        self.creatures[pi].generation = 1;
        if let Some(mi) = mate_idx {
            self.creatures[mi].family = fid;
            self.creatures[mi].generation = 1;
        }
        (fid, 2)
    }

    fn gen_clan_name(&mut self) -> String {
        let a = CLAN_WORDS[self.rng.index(CLAN_WORDS.len())];
        let b = CLAN_SUFFIX[self.rng.index(CLAN_SUFFIX.len())];
        format!("{}{}", a, b)
    }

    fn gen_culture_name(&mut self) -> String {
        let a = CULTURE_PREFIX[self.rng.index(CULTURE_PREFIX.len())];
        let b = CULTURE_SUFFIX[self.rng.index(CULTURE_SUFFIX.len())];
        format!("{}{}", a, b)
    }

    fn gen_religion_name(&mut self) -> String {
        let a = RELIGION_KIND[self.rng.index(RELIGION_KIND.len())];
        let b = RELIGION_CONCEPT[self.rng.index(RELIGION_CONCEPT.len())];
        format!("{} OF {}", a, b)
    }

    fn gen_language_name(&mut self) -> String {
        let a = CULTURE_PREFIX[self.rng.index(CULTURE_PREFIX.len())];
        let b = LANGUAGE_TAIL[self.rng.index(LANGUAGE_TAIL.len())];
        format!("{}{}", a, b)
    }

    fn roll_meta_traits(&mut self) -> u16 {
        let mut bits = 0u16;
        let count = if self.laws.get(Law::GlitchedNoosphere) {
            3 + self.rng.index(4)
        } else {
            1 + self.rng.index(3)
        };
        for _ in 0..count {
            bits |= 1 << self.rng.index(8);
        }
        if bits == 0 {
            bits = 1 << self.rng.index(8);
        }
        bits
    }

    fn create_culture(&mut self, race: Race) -> u16 {
        let name = self.gen_culture_name();
        let traits = self.roll_meta_traits();
        let n = self.cultures.len() as u16;
        self.cultures.push(Culture {
            id: n,
            alive: true,
            name,
            race,
            traits,
            knowledge: 0.0,
            level: 1,
        });
        n
    }

    fn create_religion(&mut self, race: Race) -> u16 {
        let name = self.gen_religion_name();
        let traits = self.roll_meta_traits();
        let n = self.religions.len() as u16;
        self.religions.push(Religion {
            id: n,
            alive: true,
            name,
            race,
            traits,
            knowledge: 0.0,
            level: 1,
        });
        n
    }

    fn create_language(&mut self, race: Race) -> u16 {
        let name = self.gen_language_name();
        let traits = self.roll_meta_traits();
        let n = self.languages.len() as u16;
        self.languages.push(Language {
            id: n,
            alive: true,
            name,
            race,
            traits,
            knowledge: 0.0,
            level: 1,
        });
        n
    }

    fn create_clan(&mut self, race: Race) -> u16 {
        let name = self.gen_clan_name();
        let n = self.clans.len() as u16;
        self.clans.push(Clan {
            id: n,
            alive: true,
            name,
            race,
            king: 0,
            level: 1,
            prestige: 0.0,
        });
        n
    }

    fn make_city_name(&mut self, race: Race) -> String {
        let list: &[&str] = match race {
            Race::Human => &HUMAN_CITIES,
            Race::Elf => &ELF_CITIES,
            Race::Dwarf => &DWARF_CITIES,
            Race::Orc => &ORC_CITIES,
            Race::Evolved(_) => &HUMAN_CITIES,
        };
        let used: Vec<String> = self.cities.iter().map(|c| c.name.clone()).collect();
        for _ in 0..80 {
            let base = list[self.rng.index(list.len())];
            let cand = if self.rng.f32() < 0.72 {
                base.to_string()
            } else {
                let suffix = ["II", "III", "IV", "V"][self.rng.index(4)];
                format!("{} {}", base, suffix)
            };
            if used.iter().all(|n| n != &cand) {
                return cand;
            }
        }
        format!("{} {}", list[self.rng.index(list.len())], self.rng.range(2, 100))
    }

    fn make_kingdom_name(&mut self, race: Race) -> String {
        let list: &[&str] = match race {
            Race::Human => &HUMAN_KINGDOMS,
            Race::Elf => &ELF_KINGDOMS,
            Race::Dwarf => &DWARF_KINGDOMS,
            Race::Orc => &ORC_KINGDOMS,
            Race::Evolved(_) => &HUMAN_KINGDOMS,
        };
        let used: Vec<String> = self
            .kingdoms
            .iter()
            .filter(|k| k.id != 0)
            .map(|k| k.name.clone())
            .collect();
        for _ in 0..80 {
            let base = list[self.rng.index(list.len())];
            let cand = if self.rng.f32() < 0.78 {
                base.to_string()
            } else {
                format!("{} {}", base, ["II", "III", "IV"][self.rng.index(3)])
            };
            if used.iter().all(|n| n != &cand) {
                return cand;
            }
        }
        format!("{} {}", list[self.rng.index(list.len())], self.rng.range(2, 100))
    }

    fn create_kingdom(&mut self, race: Race) -> u16 {
        let used: Vec<u32> = self
            .kingdoms
            .iter()
            .filter(|k| k.alive)
            .map(|k| k.color)
            .collect();
        let color = match KINGDOM_COLORS.iter().copied().find(|c| !used.contains(c)) {
            Some(c) => c,
            None => KINGDOM_COLORS[self.rng.index(KINGDOM_COLORS.len())],
        };
        let name = self.make_kingdom_name(race);
        let id = self.kingdoms.len() as u16;
        let settle_timer = 19.0 + self.rng.f32() * 16.0;
        let culture = self.create_culture(race);
        let religion = self.create_religion(race);
        let language = self.create_language(race);
        let clan = self.create_clan(race);
        self.kingdoms.push(Kingdom {
            id,
            alive: true,
            name,
            race,
            color,
            settle_timer,
            king: 0,
            culture,
            religion,
            language,
            clan,
            treasury: 0.0,
        });
        id
    }

    /// Give every person of a new city the culture, faith, tongue and clan of its kingdom.
    fn apply_kingdom_meta(&mut self, k: u16, ci: usize) {
        let (cul, rel, lang, clan) = {
            let kd = &self.kingdoms[k as usize];
            (kd.culture, kd.religion, kd.language, kd.clan)
        };
        for c in self.creatures.iter_mut() {
            if c.kingdom == k && c.city == ci && c.kind.is_person() {
                c.culture = cul;
                c.religion = rel;
                c.language = lang;
                if c.clan == 0 {
                    c.clan = clan;
                }
            }
        }
    }

    /// Pick the best living person of a kingdom and crown them king.
    fn crown_king(&mut self, k: u16) {
        if k == 0
            || k as usize >= self.kingdoms.len()
            || !self.kingdoms[k as usize].alive
        {
            return;
        }
        let clan = self.kingdoms[k as usize].clan;
        let mut best: Option<(usize, f32)> = None;
        for (i, c) in self.creatures.iter().enumerate() {
            if c.hp > 0.0 && c.kind.is_person() && c.kingdom == k {
                let royal = if clan != 0 && c.clan == clan { 1000.0 } else { 0.0 };
                let score = royal + c.level as f32 * 10.0 + c.age.min(80.0) * 0.1;
                if best.map_or(true, |(_, s)| score > s) {
                    best = Some((i, score));
                }
            }
        }
        if let Some((i, _)) = best {
            let id = self.creatures[i].id;
            self.kingdoms[k as usize].king = id;
            if clan != 0 {
                self.creatures[i].clan = clan;
            }
            if let Some(cl) = self.clans.get_mut(clan as usize) {
                cl.king = k;
                cl.alive = true;
            }
            let cname = self.creatures[i].name.clone();
            let kname = self.kingdoms[k as usize].name.clone();
            let (x, y) = (self.creatures[i].x, self.creatures[i].y);
            self.add_text(x, y - 0.8, "KING!", 0xF2C14E);
            self.log.push(LogEntry {
                text: format!("{} IS KING OF {}", cname, kname),
                color: LOG_GOLD,
            });
        } else {
            self.kingdoms[k as usize].king = 0;
        }
    }

    fn count_unowned_buildable(&self, cx: i32, cy: i32, r: i32) -> i32 {
        let mut n = 0;
        let rr = (r as f32 + 0.3) * (r as f32 + 0.3);
        for dy in -r..=r {
            for dx in -r..=r {
                if (dx * dx + dy * dy) as f32 > rr {
                    continue;
                }
                let x = cx + dx;
                let y = cy + dy;
                if !in_bounds(x, y) {
                    continue;
                }
                let i = y as usize * world_w() + x as usize;
                if self.owner[i] == 0
                    && self.city_grid[i] == 0
                    && self.terrain[i].is_buildable()
                    && self.fire[i] == 0
                {
                    n += 1;
                }
            }
        }
        n
    }

    fn find_founding_spot(&self, near_x: i32, near_y: i32, search_radius: i32) -> Option<(usize, usize)> {
        let mut best: Option<(usize, usize, f32)> = None;
        let sr = search_radius.max(0);
        for dy in -sr..=sr {
            for dx in -sr..=sr {
                if dx * dx + dy * dy > sr * sr + sr {
                    continue;
                }
                let x = near_x + dx;
                let y = near_y + dy;
                if x < 2 || y < 2 || x >= world_w() as i32 - 2 || y >= world_h() as i32 - 2 {
                    continue;
                }
                let ix = x as usize;
                let iy = y as usize;
                let i = iy * world_w() + ix;
                if !self.terrain[i].is_buildable()
                    || self.owner[i] != 0
                    || self.city_grid[i] != 0
                    || self.fire[i] > 0
                {
                    continue;
                }
                let too_close = self.cities.iter().any(|c| {
                    if !c.alive {
                        return false;
                    }
                    let ddx = c.cx as f32 + 0.5 - (ix as f32 + 0.5);
                    let ddy = c.cy as f32 + 0.5 - (iy as f32 + 0.5);
                    ddx * ddx + ddy * ddy < MIN_CITY_DIST * MIN_CITY_DIST
                });
                if too_close {
                    continue;
                }
                if self.count_unowned_buildable(x, y, 3) < 10 {
                    continue;
                }
                let d2 = (dx * dx + dy * dy) as f32;
                if best.map_or(true, |b| d2 < b.2) {
                    best = Some((ix, iy, d2));
                }
            }
        }
        best.map(|b| (b.0, b.1))
    }

    /// Found a village and return its city index.
    fn found_city(
        &mut self,
        near_x: i32,
        near_y: i32,
        race: Race,
        existing: Option<u16>,
        initial: bool,
        search_radius: i32,
    ) -> Option<usize> {
        if self.cities.iter().filter(|c| c.alive).count() >= MAX_CITIES {
            return None;
        }
        let existing_k = match existing {
            Some(k)
                if self
                    .kingdoms
                    .get(k as usize)
                    .map_or(false, |kd| kd.alive) =>
            {
                Some(k)
            }
            _ => None,
        };
        if existing_k.is_none()
            && self.kingdoms.iter().filter(|k| k.alive).count() >= MAX_KINGDOMS
        {
            return None;
        }
        let (cx, cy) = self.find_founding_spot(near_x, near_y, search_radius)?;
        let cidx = self.cities.len();
        let k = match existing_k {
            Some(k) => k,
            None => self.create_kingdom(race),
        };
        let claim_r: i32 = if initial { 4 } else { 3 };
        let mut claimed = Vec::new();
        for dy in -claim_r..=claim_r {
            for dx in -claim_r..=claim_r {
                if dx * dx + dy * dy > claim_r * claim_r + 2 {
                    continue;
                }
                let x = cx as i32 + dx;
                let y = cy as i32 + dy;
                if !in_bounds(x, y) {
                    continue;
                }
                let i = y as usize * world_w() + x as usize;
                if self.owner[i] == 0
                    && self.city_grid[i] == 0
                    && self.terrain[i].is_buildable()
                    && self.fire[i] == 0
                {
                    self.owner[i] = k;
                    self.city_grid[i] = (cidx + 1) as u16;
                    claimed.push(i);
                }
            }
        }
        let center_i = idx(cx, cy);
        if !claimed.contains(&center_i) {
            claimed.push(center_i);
            self.owner[center_i] = k;
            self.city_grid[center_i] = (cidx + 1) as u16;
        }
        self.structure[center_i] = Structure::TownHall;
        self.terrain[center_i] = Terrain::Grass;
        self.fire[center_i] = 0;
        self.lava_ttl[center_i] = 0;

        let mut candidates: Vec<usize> = claimed
            .iter()
            .copied()
            .filter(|&i| i != center_i)
            .collect();
        let (n_houses, n_farms, n_roads, pop_target) = if initial {
            (4usize, 3usize, 3usize, 7usize)
        } else if existing_k.is_some() {
            (2, 1, 1, 3)
        } else {
            (3, 2, 2, 6)
        };
        let mut plan: Vec<Structure> = Vec::new();
        plan.push(Structure::Bonfire);
        for _ in 0..n_houses {
            plan.push(Structure::House);
        }
        for _ in 0..n_farms {
            plan.push(Structure::Farm);
        }
        for _ in 0..n_roads {
            plan.push(Structure::Road);
        }
        for i in (1..plan.len()).rev() {
            let j = self.rng.index(i + 1);
            plan.swap(i, j);
        }
        let mut placed_houses = 0u32;
        let mut placed_farms = 0u32;
        let mut placed_bonfires = 0u32;
        let mut house_tiles: Vec<usize> = Vec::new();
        for s in plan {
            if candidates.is_empty() {
                break;
            }
            let pick = self.rng.index(candidates.len());
            let ti = candidates.remove(pick);
            self.structure[ti] = s;
            self.fire[ti] = 0;
            self.lava_ttl[ti] = 0;
            match s {
                Structure::House => {
                    placed_houses += 1;
                    house_tiles.push(ti);
                    if self.terrain[ti] != Terrain::Hills {
                        self.terrain[ti] = Terrain::Grass;
                    }
                }
                Structure::Farm => {
                    placed_farms += 1;
                    if self.terrain[ti] != Terrain::Hills {
                        self.terrain[ti] = Terrain::Grass;
                    }
                }
                Structure::Road => {
                    if self.terrain[ti] == Terrain::Forest {
                        self.terrain[ti] = Terrain::Grass;
                    }
                }
                Structure::Bonfire => {
                    placed_bonfires += 1;
                    if self.terrain[ti] != Terrain::Hills {
                        self.terrain[ti] = Terrain::Grass;
                    }
                }
                _ => {}
            }
        }
        // Young towns start with a few tents next to their first houses.
        let tent_count = if initial { 2 } else { 1 };
        for &ti in house_tiles.iter().take(tent_count) {
            self.structure[ti] = Structure::Tent;
            placed_houses = placed_houses.saturating_sub(1);
        }
        let name = self.make_city_name(race);
        let capital = existing_k.is_none()
            || !self
                .cities
                .iter()
                .any(|c| c.alive && c.kingdom == k && c.capital);
        let territory = claimed.len() as u32;
        let (cul, rel, lang) = {
            let kd = &self.kingdoms[k as usize];
            (kd.culture, kd.religion, kd.language)
        };
        self.cities.push(City {
            alive: true,
            kingdom: k,
            name,
            cx,
            cy,
            pop: 0,
            food: 8.0,
            territory,
            houses: placed_houses,
            house_tiers: 0,
            farms: placed_farms,
            growth: 0.35,
            birth_acc: 0.0,
            level: 1,
            capital,
            capture_progress: 0.0,
            capture_by: 0,
            loyalty: if capital { 85.0 } else { 65.0 },
            amenities: {
                let mut a = [0u16; AMEN_COUNT];
                a[AMEN_BONFIRE] = placed_bonfires as u16;
                a
            },
            culture: cul,
            religion: rel,
            language: lang,
            gold: 0.0,
            wood: 0.0,
            leader: 0,
        });
        for _ in 0..pop_target {
            let pick = claimed[self.rng.index(claimed.len())];
            let px = (pick % world_w()) as f32;
            let py = (pick / world_w()) as f32;
            let ox = px + self.rng.range_f32(0.25, 0.75);
            let oy = py + self.rng.range_f32(0.25, 0.75);
            let age = 20.0 + self.rng.f32() * 42.0;
            self.add_creature(race.kind(), ox, oy, k, cidx, Role::Civilian, age);
        }
        self.cities[cidx].pop = pop_target as u32;
        self.apply_kingdom_meta(k, cidx);
        let kid = self.kingdoms[k as usize].king;
        let has_king = kid != 0 && self.creature_by_id(kid).is_some();
        if !has_king {
            self.crown_king(k);
        }
        Some(cidx)
    }

    fn recalc_city_stats(&mut self) -> Vec<u32> {
        let len = self.cities.len();
        let mut pop = vec![0u32; len];
        let mut houses = vec![0u32; len];
        let mut house_tiers = vec![0u32; len];
        let mut farms = vec![0u32; len];
        let mut territory = vec![0u32; len];
        let mut soldiers = vec![0u32; len];
        let mut amenities = vec![[0u16; AMEN_COUNT]; len];
        for c in &self.creatures {
            if c.kind.is_person() && c.city != NO_CITY && c.city < len && c.hp > 0.0 {
                pop[c.city] += 1;
                if c.role == Role::Soldier {
                    soldiers[c.city] += 1;
                }
            }
        }
        for i in 0..world_n() {
            let cg = self.city_grid[i] as usize;
            if cg > 0 && cg <= len {
                let ci = cg - 1;
                if self.cities[ci].alive {
                    territory[ci] += 1;
                    match self.structure[i] {
                        Structure::House => {
                            houses[ci] += 1;
                            house_tiers[ci] += self.tier[i] as u32;
                        }
                        Structure::Farm => farms[ci] += 1,
                        _ => {}
                    }
                    if let Some(ai) = self.structure[i].amenity_index() {
                        amenities[ci][ai] += 1;
                    }
                }
            }
        }
        for i in 0..len {
            if self.cities[i].alive {
                self.cities[i].pop = pop[i];
                self.cities[i].houses = houses[i];
                self.cities[i].house_tiers = house_tiers[i];
                self.cities[i].farms = farms[i];
                self.cities[i].territory = territory[i];
                self.cities[i].amenities = amenities[i];
            }
        }
        soldiers
    }

    pub fn cleanup_world(&mut self) {
        let mut i = 0;
        while i < self.cities.len() {
            if self.cities[i].alive {
                let c = &self.cities[i];
                let center = c.cy * world_w() + c.cx;
                let k = c.kingdom as usize;
                let valid = k < self.kingdoms.len()
                    && self.kingdoms[k].alive
                    && self.structure[center] == Structure::TownHall
                    && self.city_grid[center] == (i + 1) as u16
                    && self.owner[center] == c.kingdom
                    && self.terrain[center].is_buildable();
                if !valid {
                    self.destroy_city(i);
                }
            }
            i += 1;
        }
        let kingdoms = &self.kingdoms;
        let cities = &self.cities;
        for c in &mut self.creatures {
            if c.hp > 0.0 && c.kind.is_person() {
                if c.kingdom != 0
                    && !kingdoms.get(c.kingdom as usize).map_or(false, |k| k.alive)
                {
                    c.hp = 0.0;
                } else if c.city != NO_CITY
                    && (c.city >= cities.len() || !cities[c.city].alive)
                {
                    c.hp = 0.0;
                }
            }
        }
        self.archive_dead();
        self.creatures.retain(|c| c.hp > 0.0);
    }

    fn destroy_city(&mut self, ci: usize) {
        if ci >= self.cities.len() || !self.cities[ci].alive {
            return;
        }
        let k = self.cities[ci].kingdom;
        let name = self.cities[ci].name.clone();
        let cx = self.cities[ci].cx;
        let cy = self.cities[ci].cy;
        self.cities[ci].alive = false;
        self.cities[ci].pop = 0;
        self.cities[ci].territory = 0;
        self.cities[ci].capital = false;
        for pos in 0..world_n() {
            if self.city_grid[pos] == (ci + 1) as u16 {
                self.owner[pos] = 0;
                self.city_grid[pos] = 0;
                self.tier[pos] = 0;
                self.site_target[pos] = 0;
                self.site_progress[pos] = 0;
                self.decay[pos] = 0;
                match self.structure[pos] {
                    Structure::TownHall => {
                        self.structure[pos] = Structure::Ruin;
                    }
                    Structure::Road => self.structure[pos] = Structure::None,
                    Structure::Ruin | Structure::None => {}
                    Structure::ConstructionSite => {
                        self.structure[pos] = Structure::Abandoned;
                        self.decay[pos] = 20;
                    }
                    Structure::FireproofStockpile | Structure::AcidproofStockpile => {}
                    _ => {
                        let x = (pos % world_w()) as i32;
                        let y = (pos / world_w()) as i32;
                        let roll = hash2(x, y, self.seed ^ 0x404);
                        if roll < 0.42 {
                            self.structure[pos] = Structure::Abandoned;
                            self.decay[pos] = 16 + (hash2(x, y, self.seed ^ 0x405) * 24.0) as u8;
                        } else if roll < 0.72 {
                            self.structure[pos] = Structure::Ruin;
                        } else {
                            self.structure[pos] = Structure::None;
                        }
                    }
                }
            }
        }
        for c in &mut self.creatures {
            if c.city == ci {
                c.hp = 0.0;
            }
        }
        self.add_text(
            cx as f32 + 0.5,
            cy as f32 + 0.5,
            format!("{} FALLS", name),
            LOG_WAR,
        );
        self.log.push(LogEntry {
            text: format!("{} HAS FALLEN!", name),
            color: LOG_BAD,
        });
        let still_alive = self
            .cities
            .iter()
            .any(|c| c.alive && c.kingdom == k);
        if !still_alive {
            self.destroy_kingdom(k);
        }
    }

    fn destroy_kingdom(&mut self, k: u16) {
        if k == 0 || !self.kingdoms.get(k as usize).map_or(false, |kd| kd.alive) {
            return;
        }
        self.kingdoms[k as usize].alive = false;
        let name = self.kingdoms[k as usize].name.clone();
        for i in 0..world_n() {
            if self.owner[i] == k {
                self.owner[i] = 0;
                self.city_grid[i] = 0;
            }
        }
        self.wars.retain(|w| w.a != k && w.b != k);
        for al in &mut self.alliances {
            if al.members.contains(&k) {
                al.members.retain(|m| *m != k);
                if al.members.len() < 2 {
                    al.alive = false;
                }
            }
        }
        self.relations.retain(|r| r.a != k && r.b != k);
        let gone = &self.kingdoms[k as usize];
        let (cul, rel, lang, clan) = (gone.culture, gone.religion, gone.language, gone.clan);
        let cul_used = self.kingdoms.iter().any(|o| o.alive && o.culture == cul);
        let rel_used = self.kingdoms.iter().any(|o| o.alive && o.religion == rel);
        let lang_used = self.kingdoms.iter().any(|o| o.alive && o.language == lang);
        let clan_used = self.kingdoms.iter().any(|o| o.alive && o.clan == clan);
        if !cul_used {
            if let Some(c) = self.cultures.get_mut(cul as usize) {
                c.alive = false;
            }
        }
        if !rel_used {
            if let Some(r) = self.religions.get_mut(rel as usize) {
                r.alive = false;
            }
        }
        if !lang_used {
            if let Some(l) = self.languages.get_mut(lang as usize) {
                l.alive = false;
            }
        }
        if !clan_used {
            if let Some(c) = self.clans.get_mut(clan as usize) {
                c.alive = false;
            }
        }
        for c in &mut self.creatures {
            if c.kingdom == k {
                c.hp = 0.0;
            }
        }
        self.log.push(LogEntry {
            text: format!("THE {} KINGDOM HAS FALLEN", name),
            color: LOG_BAD,
        });
    }

    fn capture_city(&mut self, ci: usize, new_k: u16) {
        if ci >= self.cities.len() || !self.cities[ci].alive {
            return;
        }
        self.sfx(SFX_CAPTURE);
        let old_k = self.cities[ci].kingdom;
        if old_k == new_k
            || !self.kingdoms.get(new_k as usize).map_or(false, |k| k.alive)
        {
            return;
        }
        let name = self.cities[ci].name.clone();
        let cx = self.cities[ci].cx;
        let cy = self.cities[ci].cy;
        for pos in 0..world_n() {
            if self.city_grid[pos] == (ci + 1) as u16 {
                self.owner[pos] = new_k;
            }
        }
        let has_other_capital = self
            .cities
            .iter()
            .enumerate()
            .any(|(j, c)| j != ci && c.alive && c.kingdom == new_k && c.capital);
        let (cul, rel, lang) = {
            let kd = &self.kingdoms[new_k as usize];
            (kd.culture, kd.religion, kd.language)
        };
        {
            let c = &mut self.cities[ci];
            c.kingdom = new_k;
            c.capture_progress = 0.0;
            c.capture_by = 0;
            c.capital = !has_other_capital;
            c.loyalty = 45.0;
            c.culture = cul;
            c.religion = rel;
            c.language = lang;
        }
        for c in &mut self.creatures {
            if c.city == ci {
                c.kingdom = new_k;
                c.think = 0.0;
                c.attack_cd = 0.0;
                c.culture = cul;
                c.religion = rel;
                c.language = lang;
            }
        }
        let color = self.kingdoms[new_k as usize].color;
        let kname = self.kingdoms[new_k as usize].name.clone();
        self.log.push(LogEntry {
            text: format!("{} SEIZES {}!", kname, name),
            color: LOG_WAR,
        });
        self.add_text(cx as f32 + 0.5, cy as f32 + 0.5, "CAPTURED!", color);
        self.shake = self.shake.max(0.2);
        let old_alive = self
            .cities
            .iter()
            .any(|c| c.alive && c.kingdom == old_k);
        if !old_alive {
            self.destroy_kingdom(old_k);
        }
    }

    fn kingdom_power(&self, k: u16) -> u32 {
        self.cities
            .iter()
            .filter(|c| c.alive && c.kingdom == k)
            .map(|c| c.pop)
            .sum()
    }

    fn min_city_distance(&self, a: u16, b: u16) -> f32 {
        let mut best = f32::MAX;
        for ca in &self.cities {
            if !ca.alive || ca.kingdom != a {
                continue;
            }
            for cb in &self.cities {
                if !cb.alive || cb.kingdom != b {
                    continue;
                }
                let dx = ca.cx as f32 - cb.cx as f32;
                let dy = ca.cy as f32 - cb.cy as f32;
                let d = (dx * dx + dy * dy).sqrt();
                if d < best {
                    best = d;
                }
            }
        }
        best
    }

    pub fn is_at_war(wars: &[War], a: u16, b: u16) -> bool {
        a != 0 && b != 0 && a != b && wars.iter().any(|w| (w.a == a && w.b == b) || (w.a == b && w.b == a))
    }

    pub fn kingdom_at_war(&self, k: u16) -> bool {
        self.wars.iter().any(|w| w.a == k || w.b == k)
    }

    pub fn stats(&self) -> Stats {
        let mut st = Stats::default();
        for k in self.kingdoms.iter().skip(1) {
            if k.alive {
                st.kingdoms += 1;
            }
        }
        st.cities = self.cities.iter().filter(|c| c.alive).count() as u32;
        for c in &self.creatures {
            st.creatures += 1;
            if c.kind.is_person() {
                if c.kingdom != 0 {
                    st.pop += 1;
                }
            } else {
                st.wild += 1;
                if c.kind == CreatureKind::Sheep {
                    st.sheep += 1;
                } else if c.kind == CreatureKind::Wolf {
                    st.wolves += 1;
                }
            }
        }
        st
    }

    pub fn tile_info(&self, x: usize, y: usize) -> String {
        let i = idx(x, y);
        let mut s = String::from(self.terrain[i].name());
        let tcode = self.trees[i];
        if tcode != 0 {
            let sp = tcode & 0x3F;
            let stage = match tcode >> 6 {
                0 => "SAPLING",
                1 => "YOUNG",
                _ => "TREE",
            };
            s.push_str(" - ");
            s.push_str(tree_species_name(sp));
            s.push(' ');
            s.push_str(stage);
        }
        if self.structure[i] != Structure::None {
            s.push_str(" - ");
            s.push_str(self.structure[i].name());
        }
        if self.owner[i] != 0 {
            let k = &self.kingdoms[self.owner[i] as usize];
            let cg = self.city_grid[i] as usize;
            if cg > 0 {
                if let Some(c) = self.cities.get(cg - 1) {
                    if c.alive {
                        s.push_str(" - ");
                        s.push_str(&c.name);
                    }
                }
            }
            s.push_str(" - ");
            s.push_str(&k.race.plural());
        }
        s
    }

    /// Nearest living creature to a world point inside `radius` cells.
    pub fn creature_at(&self, x: f32, y: f32, radius: f32) -> Option<&Creature> {
        let r2 = radius * radius;
        let mut best: Option<(f32, &Creature)> = None;
        for c in &self.creatures {
            if c.hp <= 0.0 {
                continue;
            }
            let dx = c.x - x;
            let dy = c.y - y;
            let d2 = dx * dx + dy * dy;
            if d2 <= r2 && best.map_or(true, |(bd, _)| d2 < bd) {
                best = Some((d2, c));
            }
        }
        best.map(|(_, c)| c)
    }

    pub fn creature_by_id(&self, id: u64) -> Option<&Creature> {
        self.creatures.iter().find(|c| c.id == id && c.hp > 0.0)
    }

    // === TIME ===
    pub fn day_phase(&self) -> f32 {
        (self.time / DAY_SECONDS).fract()
    }

    pub fn season_index(&self) -> usize {
        let day0 = (self.time / DAY_SECONDS).floor() as u32;
        ((day0 % 12) / 3).min(3) as usize
    }

    pub fn season_name(&self) -> &'static str {
        match self.season_index() {
            0 => "SPRING",
            1 => "SUMMER",
            2 => "AUTUMN",
            _ => "WINTER",
        }
    }

    pub fn season_day(&self) -> u32 {
        let day0 = (self.time / DAY_SECONDS).floor() as u32;
        (day0 % 3) + 1
    }

    /// 1.0 at full day, about 0.42 at midnight.
    pub fn sunlight(&self) -> f32 {
        let p = self.day_phase();
        let base = if p < 0.52 {
            1.0
        } else if p < 0.64 {
            1.0 - 0.58 * smoothstep(0.52, 0.64, p)
        } else if p < 0.88 {
            0.42
        } else {
            0.42 + 0.58 * smoothstep(0.88, 1.0, p)
        };
        if self.age.is_dark() {
            base.min(0.5)
        } else {
            base
        }
    }

    pub fn set_age(&mut self, age: Age) {
        self.age = age;
        self.age_timer = 0.0;
        self.sfx(SFX_AGE);
        self.log.push(LogEntry {
            text: format!("{} BEGINS", age.label()),
            color: LOG_GOLD,
        });
        self.add_text(
            world_w() as f32 * 0.5,
            world_h() as f32 * 0.35,
            age.label(),
            age.color(),
        );
        // Dark and lost ages wake monsters near a city.
        if age.monster_chance() > 0.0 && self.rng.chance((age.monster_chance() * 0.6).min(0.95)) {
            if let Some(ci) = self.random_city() {
                let fx = self.cities[ci].cx as f32 + 0.5;
                let fy = self.cities[ci].cy as f32 + 0.5;
                let kinds = [CreatureKind::Zombie, CreatureKind::Demon, CreatureKind::Skeleton];
                for _ in 0..2 {
                    let kind = kinds[self.rng.index(3)];
                    let ang = self.rng.f32() * std::f32::consts::TAU;
                    let rad = 7.0 + self.rng.f32() * 3.0;
                    let _ = self.add_creature(
                        kind,
                        fx + ang.cos() * rad,
                        fy + ang.sin() * rad,
                        0,
                        NO_CITY,
                        Role::Civilian,
                        0.0,
                    );
                }
            }
        }
    }

    pub fn age_progress(&self) -> f32 {
        (self.age_timer / AGE_LENGTH).clamp(0.0, 1.0)
    }

    pub fn is_night(&self) -> bool {
        self.sunlight() < 0.72
    }
}

fn neighbors4_of(x: i32, y: i32) -> Vec<usize> {
    let mut out = Vec::with_capacity(4);
    for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
        let nx = x + dx;
        let ny = y + dy;
        if in_bounds(nx, ny) {
            out.push(ny as usize * world_w() + nx as usize);
        }
    }
    out
}

impl Game {
    pub fn apply_tool(&mut self, tool: Tool, px: f32, py: f32, brush: i32) {
        let brush = brush.clamp(1, 10);
        let px = px.clamp(0.001, world_w() as f32 - 0.001);
        let py = py.clamp(0.001, world_h() as f32 - 0.001);
        self.sfx(if tool.category() == ToolCategory::Chaos {
            SFX_BOOM
        } else {
            SFX_POWER
        });
        if tool.is_extra() {
            self.apply_extra_tool(tool, px, py, brush);
            self.cleanup_world();
            return;
        }
        match tool {
            Tool::Raise
            | Tool::Lower
            | Tool::Water
            | Tool::Sand
            | Tool::Forest
            | Tool::Mountain => self.apply_terrain_tool(tool, px, py, brush),
            Tool::Deep
            | Tool::Grass
            | Tool::Snow
            | Tool::Lava
            | Tool::Road
            | Tool::Jungle
            | Tool::Savanna
            | Tool::Swamp
            | Tool::Corrupted
            | Tool::Enchanted
            | Tool::Infernal
            | Tool::Crystal => self.apply_ground_tool(tool, px, py, brush),
            Tool::Human | Tool::Elf | Tool::Dwarf | Tool::Orc => {
                let race = match tool {
                    Tool::Human => Race::Human,
                    Tool::Elf => Race::Elf,
                    Tool::Dwarf => Race::Dwarf,
                    _ => Race::Orc,
                };
                let alive_k = self.kingdoms.iter().filter(|k| k.alive).count();
                let alive_c = self.cities.iter().filter(|c| c.alive).count();
                if alive_k >= MAX_KINGDOMS {
                    self.log.push(LogEntry {
                        text: String::from("THE HEAVENS ALLOW NO MORE KINGDOMS"),
                        color: LOG_INFO,
                    });
                } else if alive_c >= MAX_CITIES {
                    self.log.push(LogEntry {
                        text: String::from("THE WORLD IS FULL OF CITIES"),
                        color: LOG_INFO,
                    });
                } else {
                    let ix = px.floor() as i32;
                    let iy = py.floor() as i32;
                    match self.found_city(ix, iy, race, None, false, 4) {
                        Some(ci) => {
                            let cname = self.cities[ci].name.clone();
                            let k = self.cities[ci].kingdom;
                            let color = self.kingdoms[k as usize].color;
                            let cx = self.cities[ci].cx as f32 + 0.5;
                            let cy = self.cities[ci].cy as f32 + 0.5;
                            self.log.push(LogEntry {
                                text: format!("{} FOUND {}!", race.plural(), cname),
                                color: LOG_GOLD,
                            });
                            self.add_text(cx, cy, format!("{} FOUNDED", cname), color);
                        }
                        None => {
                            self.log.push(LogEntry {
                                text: String::from("NO ROOM FOR A NEW VILLAGE HERE"),
                                color: LOG_INFO,
                            });
                        }
                    }
                }
            }
            Tool::Sheep | Tool::Wolf => self.apply_animals(tool, px, py, brush),
            Tool::Lightning => self.apply_lightning(px, py),
            Tool::Rain => self.apply_rain(px, py, brush),
            Tool::Fire => self.apply_fire(px, py, brush),
            Tool::Meteor => self.apply_meteor(px, py, brush),
            Tool::Plague => self.apply_plague(px, py, brush),
            Tool::Bless => self.apply_bless(px, py, brush),
            Tool::Earthquake
            | Tool::Tornado
            | Tool::Volcano
            | Tool::AcidRain
            | Tool::HeatRay
            | Tool::WaterGeyser
            | Tool::LavaGeyser
            | Tool::RainCloud
            | Tool::ThunderCloud
            | Tool::HellCloud
            | Tool::AcidCloud
            | Tool::LavaCloud
            | Tool::SnowCloud
            | Tool::MagicCloud
            | Tool::AshCloud
            | Tool::RageCloud
            | Tool::Fertilize => self.apply_nature_tool(tool, px, py, brush),
            Tool::TNT
            | Tool::DelayedTNT
            | Tool::Grenade
            | Tool::Bomb
            | Tool::NapalmBomb
            | Tool::AtomicBomb
            | Tool::AntimatterBomb
            | Tool::TsarBomba
            | Tool::Landmine
            | Tool::WaterBomb
            | Tool::BowlingBall => self.apply_bomb_tool(tool, px, py, brush),
            Tool::Fireworks
            | Tool::Fuse
            | Tool::Force
            | Tool::Magnet
            | Tool::GreyGoo
            | Tool::Tumor
            | Tool::ZombieInfection
            | Tool::Madness
            | Tool::Curse
            | Tool::DivineLight
            | Tool::BloodRain
            | Tool::CloneRain
            | Tool::Dispel
            | Tool::InfinityCoin
            | Tool::LivingPlants
            | Tool::LivingHouses => self.apply_chaos_tool(tool, px, py, brush),
            Tool::Peace | Tool::War | Tool::Unity | Tool::Inspire | Tool::Crown | Tool::Coffee => {
                self.apply_other_tool(tool, px, py, brush)
            }
            _ => {
                if tool.spawn_kind().is_some() {
                    self.apply_spawn_tool(tool, px, py, brush);
                }
            }
        }
        self.cleanup_world();
    }

    fn apply_terrain_tool(&mut self, tool: Tool, px: f32, py: f32, brush: i32) {
        match tool {
            Tool::Water => self.print_terrain = Terrain::Shallow,
            Tool::Sand => self.print_terrain = Terrain::Sand,
            _ => {}
        }
        let b = brush as f32;
        let r = b + 0.15;
        circle_cells(px, py, r, |i, _x, _y, d| {
            let t = self.terrain[i];
            match tool {
                Tool::Raise => {
                    let nt = match t {
                        Terrain::DeepWater => Terrain::Water,
                        Terrain::Water => Terrain::Shallow,
                        Terrain::Shallow => Terrain::Sand,
                        Terrain::Sand => Terrain::Grass,
                        Terrain::Grass => Terrain::Hills,
                        Terrain::Hills => Terrain::Mountain,
                        Terrain::Mountain => Terrain::Snow,
                        Terrain::Snow => Terrain::Snow,
                        Terrain::Forest => Terrain::Hills,
                        Terrain::Ash => Terrain::Grass,
                        Terrain::Lava => Terrain::Mountain,
                        Terrain::Savanna
                        | Terrain::Jungle
                        | Terrain::Flower
                        | Terrain::Candy
                        | Terrain::Clover
                        | Terrain::Mushroom
                        | Terrain::Permafrost
                        | Terrain::Rocklands
                        | Terrain::Maple
                        | Terrain::Birch
                        | Terrain::Lemon
                        | Terrain::Celestial
                        | Terrain::ArcaneDesert
                        | Terrain::Garlic
                        | Terrain::Paradox
                        | Terrain::SingularitySwamp
                        | Terrain::Wasteland => Terrain::Hills,
                        Terrain::Swamp => Terrain::Sand,
                        Terrain::Corrupted => Terrain::Ash,
                        Terrain::Enchanted => Terrain::Grass,
                        Terrain::Infernal | Terrain::Crystal => Terrain::Mountain,
                    };
                    if nt != t {
                        self.set_terrain_raw(i, nt);
                    }
                }
                Tool::Lower => {
                    let nt = match t {
                        Terrain::Snow => Terrain::Mountain,
                        Terrain::Mountain => Terrain::Hills,
                        Terrain::Hills => Terrain::Grass,
                        Terrain::Forest => Terrain::Grass,
                        Terrain::Grass => Terrain::Sand,
                        Terrain::Sand => Terrain::Shallow,
                        Terrain::Shallow => Terrain::Water,
                        Terrain::Water => Terrain::DeepWater,
                        Terrain::DeepWater => Terrain::DeepWater,
                        Terrain::Ash => Terrain::Sand,
                        Terrain::Lava => Terrain::Ash,
                        Terrain::Savanna
                        | Terrain::Jungle
                        | Terrain::Enchanted
                        | Terrain::Crystal
                        | Terrain::Flower
                        | Terrain::Candy
                        | Terrain::Clover
                        | Terrain::Mushroom
                        | Terrain::Permafrost
                        | Terrain::Rocklands
                        | Terrain::Maple
                        | Terrain::Birch
                        | Terrain::Lemon
                        | Terrain::Celestial
                        | Terrain::ArcaneDesert
                        | Terrain::Garlic
                        | Terrain::Paradox
                        | Terrain::SingularitySwamp
                        | Terrain::Wasteland => Terrain::Grass,
                        Terrain::Swamp => Terrain::Shallow,
                        Terrain::Corrupted => Terrain::Sand,
                        Terrain::Infernal => Terrain::Ash,
                    };
                    if nt != t {
                        self.set_terrain_raw(i, nt);
                    }
                }
                Tool::Water => {
                    let nt = match t {
                        Terrain::DeepWater => Terrain::DeepWater,
                        Terrain::Water => Terrain::Water,
                        _ => Terrain::Shallow,
                    };
                    if nt != t {
                        self.set_terrain_raw(i, nt);
                    }
                    self.fire[i] = 0;
                    self.lava_ttl[i] = 0;
                }
                Tool::Sand => {
                    if t != Terrain::DeepWater {
                        if t != Terrain::Sand {
                            self.set_terrain_raw(i, Terrain::Sand);
                        }
                        self.fire[i] = 0;
                        self.lava_ttl[i] = 0;
                    }
                }
                Tool::Forest => {
                    if self.structure[i] == Structure::None
                        && self.fire[i] == 0
                        && matches!(
                            t,
                            Terrain::Grass | Terrain::Sand | Terrain::Hills | Terrain::Ash
                        )
                    {
                        self.terrain[i] = Terrain::Forest;
                        self.lava_ttl[i] = 0;
                        let stage: u8 = if h1_for_tree(i, self.seed) < 0.70 { 2 } else { 1 };
                        self.trees[i] = 1 | (stage << 6);
                        self.tree_grow[i] = if stage >= 2 {
                            255
                        } else {
                            (h1_for_tree(i, self.seed ^ 0x77) * 140.0) as u8 + 30
                        };
                    }
                }
                Tool::Mountain => {
                    let nt = if d <= (b * 0.38).max(0.55) {
                        Terrain::Snow
                    } else {
                        Terrain::Mountain
                    };
                    if self.terrain[i] != nt {
                        self.set_terrain_raw(i, nt);
                    }
                }
                _ => {}
            }
        });
    }

    fn flammable(&self, i: usize) -> bool {
        let t = self.terrain[i];
        let s = self.structure[i];
        // Crystal trees and dead trees do not burn.
        let tree_sp = self.trees[i] & 0x3F;
        (self.trees[i] != 0 && tree_sp != 9 && tree_sp != TREE_DEAD)
            || t == Terrain::Forest
            || t == Terrain::Grass
            || t == Terrain::Savanna
            || matches!(
                s,
                Structure::House
                    | Structure::Farm
                    | Structure::TownHall
                    | Structure::Bonfire
                    | Structure::Library
                    | Structure::Market
                    | Structure::School
                    | Structure::Windmill
                    | Structure::Temple
                    | Structure::Statue
                    | Structure::ConstructionSite
                    | Structure::Tent
                    | Structure::TrainingDummy
                    | Structure::Stockpile
                    | Structure::Abandoned
            )
    }

    fn ignite(&mut self, i: usize) -> bool {
        if self.fire[i] > 0 || !self.flammable(i) {
            return false;
        }
        self.fire[i] = self.rng.range(45, 85) as u8;
        true
    }

    pub fn spawn_species(&mut self, kind: CreatureKind, px: f32, py: f32, count: u32) -> u32 {
        let mut placed = 0;
        let tries = count * 4 + 6;
        for _ in 0..tries {
            if placed >= count || self.creatures.len() >= MAX_CREATURES {
                break;
            }
            let ang = self.rng.f32() * std::f32::consts::TAU;
            let rad = self.rng.f32().sqrt() * 2.2;
            let x = px + ang.cos() * rad;
            let y = py + ang.sin() * rad;
            let age = if kind.is_person() {
                0.0
            } else {
                10.0 + self.rng.f32() * 25.0
            };
            if self
                .add_creature(kind, x, y, 0, NO_CITY, Role::Civilian, age)
                .is_some()
            {
                placed += 1;
            }
        }
        placed
    }

    pub fn apply_item(&mut self, item_id: usize, wx: f32, wy: f32, pick: f32) -> ItemResult {
        let Some(item) = items::items().get(item_id) else {
            return ItemResult::NoTarget;
        };
        let mut target: Option<usize> = None;
        let mut best = pick * pick;
        for (j, c) in self.creatures.iter().enumerate() {
            if c.hp <= 0.0 {
                continue;
            }
            let dx = c.x - wx;
            let dy = c.y - wy;
            let d2 = dx * dx + dy * dy;
            if d2 <= best {
                best = d2;
                target = Some(j);
            }
        }
        if let Some(j) = target {
            if item.is_gear() {
                self.creatures[j].gear = item_id as u16;
                if item.is_weapon() {
                    self.creatures[j].weapon = weapon_from_item(item);
                }
                let (x, y) = (self.creatures[j].x, self.creatures[j].y);
                let name = item.name.clone();
                self.add_text(x, y - 0.6, name, 0xF2C14E);
                return ItemResult::Equipped;
            }
            let greedy = self.creatures[j].traits.has(TraitKind::Greedy);
            let heal = (item.food * 0.4 * if greedy { 1.5 } else { 1.0 }).clamp(4.0, 40.0);
            let max_hp = self.creatures[j].max_hp;
            self.creatures[j].hp = (self.creatures[j].hp + heal).min(max_hp);
            let city = self.creatures[j].city;
            if city != NO_CITY && city < self.cities.len() && self.cities[city].alive {
                let add = item.food * 0.02 * if greedy { 1.5 } else { 1.0 };
                self.cities[city].food = (self.cities[city].food + add).min(40.0);
            }
            let (x, y) = (self.creatures[j].x, self.creatures[j].y);
            let name = item.name.clone();
            self.add_text(x, y - 0.6, name, 0x8FE08F);
            return ItemResult::Consumed;
        }
        let ix = wx.floor() as i32;
        let iy = wy.floor() as i32;
        if in_bounds(ix, iy) {
            let ti = iy as usize * world_w() + ix as usize;
            let cg = self.city_grid[ti] as usize;
            if cg > 0 && cg <= self.cities.len() && self.cities[cg - 1].alive {
                let add = (item.value() * 0.5).clamp(1.0, 20.0);
                self.cities[cg - 1].food = (self.cities[cg - 1].food + add).min(40.0);
                let name = item.name.clone();
                self.add_text(ix as f32 + 0.5, iy as f32, name, 0xF2C14E);
                return ItemResult::Stored;
            }
        }
        ItemResult::NoTarget
    }

    fn random_trait(&mut self, mask: TraitMask) -> Option<TraitKind> {
        for _ in 0..32 {
            let k = traits::ALL_TRAITS[self.rng.index(traits::ALL_TRAITS.len())];
            let info = k.info();
            if !info.random || mask.has(k) || mask.conflicts(k) {
                continue;
            }
            let roll = self.rng.f32();
            let ok = match info.sign {
                1 => roll < 0.60,
                -1 => roll >= 0.78,
                _ => roll >= 0.55 && roll < 0.78,
            };
            if ok {
                return Some(k);
            }
        }
        None
    }

    fn trait_count(&mut self, is_person: bool) -> usize {
        let r = self.rng.f32();
        if is_person {
            if r < 0.20 {
                0
            } else if r < 0.65 {
                1
            } else if r < 0.93 {
                2
            } else {
                3
            }
        } else if r < 0.45 {
            0
        } else if r < 0.83 {
            1
        } else if r < 0.97 {
            2
        } else {
            3
        }
    }

    fn roll_traits(&mut self, is_person: bool) -> TraitMask {
        let n = self.trait_count(is_person);
        let mut m = TraitMask::default();
        for _ in 0..n {
            if let Some(k) = self.random_trait(m) {
                m.insert(k);
            }
        }
        m
    }

    fn breed_traits(&mut self, parents: &[TraitMask]) -> TraitMask {
        let mut m = TraitMask::default();
        for p in parents {
            for k in p.iter() {
                if !m.has(k) && !m.conflicts(k) && self.rng.chance(0.55) {
                    m.insert(k);
                }
            }
        }
        let extra = if m.is_empty() {
            self.rng.chance(0.45)
        } else {
            self.rng.chance(0.25)
        };
        if extra {
            if let Some(k) = self.random_trait(m) {
                m.insert(k);
            }
        }
        m
    }

    /// Replace a creature's traits and adjust health, lifespan and statuses.
    fn set_traits(&mut self, idx: usize, new: TraitMask) {
        let c = &mut self.creatures[idx];
        let old = c.traits;
        if old == new {
            return;
        }
        let old_hp_mul = old.hp_mul();
        let new_hp_mul = new.hp_mul();
        if (old_hp_mul - new_hp_mul).abs() > 1e-6 {
            let base = c.max_hp / old_hp_mul.max(0.01);
            let new_max = (base * new_hp_mul).max(1.0);
            c.hp = (c.hp + (new_max - c.max_hp)).clamp(1.0, new_max);
            c.max_hp = new_max;
        }
        let old_add = old.lifespan_add();
        let old_mul = old.lifespan_mul();
        let new_add = new.lifespan_add();
        let new_mul = new.lifespan_mul();
        c.lifespan = (((c.lifespan - old_add) / old_mul.max(0.01)) * new_mul + new_add).max(1.0);
        c.traits = new;
        if new.immune_fire() {
            c.burning = 0.0;
        }
        if new.immune_poison() {
            c.poisoned = 0.0;
        }
        if new.immune_stun() {
            c.stunned = 0.0;
        }
        if new.immune_plague() {
            c.infected = false;
        }
        if new.carrier() {
            c.infected = true;
        }
    }

    /// Add or remove one trait on every living creature inside the brush radius.
    pub fn toggle_trait_area(&mut self, wx: f32, wy: f32, radius: f32, kind: TraitKind) -> TraitResult {
        let r2 = radius.max(0.05) * radius.max(0.05);
        let mut added = 0u32;
        let mut removed = 0u32;
        for j in 0..self.creatures.len() {
            if self.creatures[j].hp <= 0.0 {
                continue;
            }
            let dx = self.creatures[j].x - wx;
            let dy = self.creatures[j].y - wy;
            if dx * dx + dy * dy > r2 {
                continue;
            }
            let mut m = self.creatures[j].traits;
            let was = m.has(kind);
            if was {
                m.remove(kind);
            } else {
                m.insert(kind);
            }
            self.set_traits(j, m);
            let (x, y) = (self.creatures[j].x, self.creatures[j].y);
            let text = format!("{}{}", if was { "-" } else { "+" }, kind.name());
            let color = if was { 0xF08A6A } else { 0xF2C14E };
            self.add_text(x, y - 0.7, text, color);
            if was {
                removed += 1;
            } else {
                added += 1;
            }
        }
        if added > 0 {
            TraitResult::Added
        } else if removed > 0 {
            TraitResult::Removed
        } else {
            TraitResult::NotFound
        }
    }

    fn apply_animals(&mut self, tool: Tool, px: f32, py: f32, brush: i32) {
        let target = match tool {
            Tool::Sheep => (2 + brush / 2).min(9),
            _ => (1 + brush / 3).min(4),
        };
        let kind = if tool == Tool::Sheep {
            CreatureKind::Sheep
        } else {
            CreatureKind::Wolf
        };
        let mut spawned = 0;
        for _ in 0..target * 4 {
            if spawned >= target || self.creatures.len() >= MAX_CREATURES {
                break;
            }
            let ang = self.rng.f32() * std::f32::consts::TAU;
            let rad = self.rng.f32().sqrt() * (brush as f32 + 0.6);
            let x = px + ang.cos() * rad;
            let y = py + ang.sin() * rad;
            let age = if tool == Tool::Sheep {
                20.0 + self.rng.f32() * 28.0
            } else {
                25.0 + self.rng.f32() * 28.0
            };
            if self
                .add_creature(kind, x, y, 0, NO_CITY, Role::Civilian, age)
                .is_some()
            {
                spawned += 1;
            }
        }
        if spawned == 0 {
            self.log.push(LogEntry {
                text: String::from("NO ROOM FOR ANIMALS HERE"),
                color: LOG_INFO,
            });
        }
    }

    fn apply_lightning(&mut self, px: f32, py: f32) {
        let tx = (px.floor() as i32).clamp(0, world_w() as i32 - 1) as f32 + 0.5;
        let ty = (py.floor() as i32).clamp(0, world_h() as i32 - 1) as f32 + 0.5;
        let ti = idx(tx as usize, ty as usize);
        let mut pts = Vec::with_capacity(10);
        let steps = 9;
        for s in 0..=steps {
            let f = s as f32 / steps as f32;
            let y = f * ty;
            let jitter = if s == 0 || s == steps {
                0.0
            } else {
                (self.rng.f32() * 2.0 - 1.0) * 2.6 * (1.0 - f * 0.6)
            };
            pts.push((tx + jitter, y));
        }
        self.bolts.push(LightningBolt {
            points: pts,
            life: 0.32,
            max_life: 0.32,
        });
        self.ignite(ti);
        for nb in neighbors4_of(tx as i32, ty as i32) {
            if self.rng.chance(0.55) {
                self.ignite(nb);
            }
        }
        for c in &mut self.creatures {
            let dx = c.x - tx;
            let dy = c.y - ty;
            if dx * dx + dy * dy <= 4.4 && c.hp > 0.0 {
                c.hp -= 15.0;
            }
        }
        for _ in 0..20 {
            let ang = self.rng.f32() * std::f32::consts::TAU;
            let speed = 1.5 + self.rng.f32() * 4.5;
            let vx = ang.cos() * speed;
            let vy = ang.sin() * speed - 1.0;
            let life = 0.35 + self.rng.f32() * 0.5;
            let color = [0xFFF3A6, 0xFFD45A, 0xFFFFFF][self.rng.index(3)];
            self.emit(tx, ty, vx, vy, life, 0.3, 0.3, color, 5.0);
        }
        for _ in 0..6 {
            let vx = self.rng.range_f32(-0.7, 0.7);
            let vy = self.rng.range_f32(-1.8, -0.4);
            let life = 0.7 + self.rng.f32() * 0.6;
            self.emit(tx, ty, vx, vy, life, 0.5, 0.5, 0x8C99A6, -0.4);
        }
        self.shake = self.shake.max(0.25);
    }

    fn apply_rain(&mut self, px: f32, py: f32, brush: i32) {
        let b = brush as f32;
        let r = b + 0.25;
        circle_cells(px, py, r, |i, x, y, _d| {
            if self.fire[i] > 0 {
                self.fire[i] = 0;
                for _ in 0..2 {
                    let vx = self.rng.range_f32(-0.5, 0.5);
                    let vy = self.rng.range_f32(-1.6, -0.5);
                    let life = 0.5 + self.rng.f32() * 0.5;
                    self.emit(
                        x as f32 + 0.5,
                        y as f32 + 0.5,
                        vx,
                        vy,
                        life,
                        0.5,
                        0.5,
                        0xD7DEE4,
                        -0.3,
                    );
                }
            }
            match self.terrain[i] {
                Terrain::Lava => {
                    if self.rng.chance(0.45) {
                        self.set_terrain_raw(i, Terrain::Ash);
                    } else {
                        self.lava_ttl[i] = self.lava_ttl[i].min(12);
                    }
                }
                Terrain::Ash => {
                    if self.rng.chance(0.35) {
                        self.set_terrain_raw(i, Terrain::Grass);
                    }
                }
                Terrain::Sand => {
                    if self.structure[i] == Structure::None && self.rng.chance(0.10) {
                        self.terrain[i] = Terrain::Grass;
                    }
                }
                _ => {}
            }
        });
        for _ in 0..36 {
            let angle = self.rng.f32() * std::f32::consts::TAU;
            let rad = self.rng.f32().sqrt() * r;
            let x = px + angle.cos() * rad;
            let y = py - (self.rng.f32() * r * 1.2 + 0.2) + angle.sin() * rad * 0.3;
            let vx = 1.2 + self.rng.range_f32(-0.15, 0.15);
            let vy = 8.5 + self.rng.f32() * 3.0;
            let life = 0.7 + self.rng.f32() * 0.35;
            self.emit(x, y, vx, vy, life, 0.16, 0.55, 0x86D7EE, 0.0);
        }
    }

    fn apply_fire(&mut self, px: f32, py: f32, brush: i32) {
        let r = brush as f32 + 0.25;
        let mut lit = 0;
        circle_cells(px, py, r, |i, _x, _y, _d| {
            if self.rng.chance(0.8) && self.ignite(i) {
                lit += 1;
            }
        });
        let burn_r = r + 0.3;
        for c in &mut self.creatures {
            if c.hp > 0.0 {
                let dx = c.x - px;
                let dy = c.y - py;
                if dx * dx + dy * dy <= burn_r * burn_r && c.burning < 3.0 {
                    c.burning = 3.0;
                }
            }
        }
        if lit > 0 {
            for _ in 0..10 {
                let x = px + self.rng.range_f32(-1.0, 1.0);
                let y = py + self.rng.range_f32(-1.0, 1.0);
                let vx = self.rng.range_f32(-0.6, 0.6);
                let vy = self.rng.range_f32(-2.0, -0.6);
                let life = 0.5 + self.rng.f32() * 0.6;
                let color = [0xFFB23E, 0xFF7A2E, 0xFFE27A][self.rng.index(3)];
                self.emit(x, y, vx, vy, life, 0.3, 0.3, color, -0.5);
            }
        }
    }

    fn apply_meteor(&mut self, px: f32, py: f32, brush: i32) {
        let r = (brush + 1) as f32;
        let rr = r + 0.5;
        let mut hit_any = false;
        circle_cells(px, py, rr, |i, x, y, d| {
            hit_any = true;
            let t = self.terrain[i];
            let old_s = self.structure[i];
            self.fire[i] = 0;
            self.owner[i] = 0;
            self.city_grid[i] = 0;
            if old_s != Structure::None && !t.is_water() {
                self.structure[i] = Structure::Ruin;
            }
            if !t.is_water() {
                let nt = if d <= r * 0.42 {
                    Terrain::Lava
                } else if d <= r * 0.82 {
                    Terrain::Ash
                } else {
                    t
                };
                if nt != t {
                    self.set_terrain_raw(i, nt);
                } else if self.structure[i] == Structure::Ruin && t.is_water() {
                    self.structure[i] = Structure::None;
                }
            }
            let _ = (x, y);
        });
        if !hit_any {
            return;
        }
        let cx = px;
        let cy = py;
        for c in &mut self.creatures {
            let dx = c.x - cx;
            let dy = c.y - cy;
            let d = (dx * dx + dy * dy).sqrt();
            if d <= rr + 0.5 && c.hp > 0.0 {
                c.hp -= (75.0 - 7.0 * d).max(25.0);
            }
        }
        for _ in 0..54 {
            let ang = self.rng.f32() * std::f32::consts::TAU;
            let rad = self.rng.f32().sqrt() * r * 0.7;
            let sx = cx + ang.cos() * rad;
            let sy = cy + ang.sin() * rad;
            let speed = 1.5 + self.rng.f32() * 5.0;
            let vx = ang.cos() * speed;
            let vy = ang.sin() * speed - 1.2;
            let life = 0.45 + self.rng.f32() * 0.9;
            let color = [0xFFE27A, 0xFFB23E, 0xF06A2A, 0xC7441E][self.rng.index(4)];
            self.emit(sx, sy, vx, vy, life, 0.55, 0.55, color, 3.0);
        }
        for _ in 0..26 {
            let ang = self.rng.f32() * std::f32::consts::TAU;
            let rad = self.rng.f32().sqrt() * r;
            let sx = cx + ang.cos() * rad;
            let sy = cy + ang.sin() * rad;
            let vx = ang.cos() * 0.9;
            let vy = ang.sin() * 0.9 - 0.9;
            let life = 1.0 + self.rng.f32() * 1.1;
            let shade = [0x3B3B42, 0x4D4A50, 0x6B6468][self.rng.index(3)];
            self.emit(sx, sy, vx, vy, life, 0.9, 0.9, shade, -0.4);
        }
        self.shake = 1.0;
        self.add_text(cx, cy - 1.0, "METEOR!", 0xFFB23E);
        self.log.push(LogEntry {
            text: String::from("A METEOR SMITES THE LAND!"),
            color: LOG_BAD,
        });
    }

    fn apply_plague(&mut self, px: f32, py: f32, brush: i32) {
        let r = brush as f32 + 0.3;
        let r2 = r * r;
        let mut newly = 0;
        let mut in_area = 0;
        for c in &mut self.creatures {
            if c.hp <= 0.0 {
                continue;
            }
            let dx = c.x - px;
            let dy = c.y - py;
            if dx * dx + dy * dy <= r2 {
                in_area += 1;
                if !c.infected && !c.traits.immune_plague() {
                    c.infected = true;
                    newly += 1;
                }
            }
        }
        for _ in 0..22 {
            let ang = self.rng.f32() * std::f32::consts::TAU;
            let rad = self.rng.f32().sqrt() * r;
            let x = px + ang.cos() * rad;
            let y = py + ang.sin() * rad;
            let vx = self.rng.range_f32(-0.4, 0.4);
            let vy = self.rng.range_f32(-0.9, 0.1);
            let life = 0.8 + self.rng.f32() * 1.0;
            let color = [0xB687F5, 0x8CD06A, 0x6D3A92, 0x9C5BC9][self.rng.index(4)];
            self.emit(x, y, vx, vy, life, 0.45, 0.45, color, -0.2);
        }
        if newly > 0 {
            self.add_text(px, py - 0.5, "PLAGUE", 0xCFA1FF);
            self.log.push(LogEntry {
                text: String::from("A PLAGUE SPREADS!"),
                color: LOG_BAD,
            });
        } else if in_area == 0 {
            self.log.push(LogEntry {
                text: String::from("THE PLAGUE FINDS NO HOST"),
                color: LOG_INFO,
            });
        }
    }

    fn apply_bless(&mut self, px: f32, py: f32, brush: i32) {
        let b = brush as f32;
        let r = b + 0.3;
        let r2 = r * r;
        for c in &mut self.creatures {
            if c.hp <= 0.0 {
                continue;
            }
            let dx = c.x - px;
            let dy = c.y - py;
            if dx * dx + dy * dy <= r2 {
                c.hp = (c.hp + 16.0).min(c.max_hp);
                c.infected = false;
                c.burning = 0.0;
                c.bleeding = 0.0;
                c.poisoned = 0.0;
                c.stunned = 0.0;
                c.blessed = 12.0;
            }
        }
        circle_cells(px, py, b + 0.15, |i, _x, _y, _d| {
            self.fire[i] = 0;
            match self.terrain[i] {
                Terrain::Ash => {
                    self.set_terrain_raw(i, Terrain::Grass);
                    self.lava_ttl[i] = 0;
                    self.plant_species_at(i, 1, 0.35);
                }
                Terrain::Lava => {
                    if self.rng.chance(0.35) {
                        self.set_terrain_raw(i, Terrain::Ash);
                    }
                }
                Terrain::Grass => {
                    if self.structure[i] == Structure::None && self.rng.chance(0.08) {
                        self.set_terrain_raw(i, Terrain::Forest);
                        self.plant_tree_at(i, 0.85);
                    }
                }
                Terrain::Sand => {
                    if self.structure[i] == Structure::None && self.rng.chance(0.14) {
                        self.set_terrain_raw(i, Terrain::Grass);
                    }
                }
                _ => {}
            }
        });
        for _ in 0..20 {
            let ang = self.rng.f32() * std::f32::consts::TAU;
            let rad = self.rng.f32().sqrt() * r;
            let x = px + ang.cos() * rad;
            let y = py + ang.sin() * rad;
            let vx = self.rng.range_f32(-0.3, 0.3);
            let vy = self.rng.range_f32(-1.2, -0.3);
            let life = 0.7 + self.rng.f32() * 0.8;
            let color = [0xFFE88A, 0xFFF3C4, 0xF2C14E][self.rng.index(3)];
            self.emit(x, y, vx, vy, life, 0.32, 0.32, color, -0.2);
        }
    }
}

impl Game {
    fn apply_ground_tool(&mut self, tool: Tool, px: f32, py: f32, brush: i32) {
        let r = brush as f32 + 0.15;
        if tool == Tool::Road {
            circle_cells(px, py, r, |i, _x, _y, _d| {
                if self.structure[i] == Structure::None
                    && self.terrain[i].is_buildable()
                    && self.fire[i] == 0
                {
                    self.structure[i] = Structure::Road;
                }
            });
            return;
        }
        let target = match tool {
            Tool::Deep => Terrain::DeepWater,
            Tool::Grass => Terrain::Grass,
            Tool::Snow => Terrain::Snow,
            Tool::Lava => Terrain::Lava,
            Tool::Jungle => Terrain::Jungle,
            Tool::Savanna => Terrain::Savanna,
            Tool::Swamp => Terrain::Swamp,
            Tool::Corrupted => Terrain::Corrupted,
            Tool::Enchanted => Terrain::Enchanted,
            Tool::Infernal => Terrain::Infernal,
            Tool::Crystal => Terrain::Crystal,
            _ => return,
        };
        self.print_terrain = target;
        circle_cells(px, py, r, |i, _x, _y, _d| {
            let t = self.terrain[i];
            if t == target {
                return;
            }
            if matches!(target, Terrain::DeepWater | Terrain::Lava) {
                self.set_terrain_raw(i, target);
            } else if !t.is_water() {
                self.set_terrain_raw(i, target);
                if target == Terrain::Grass {
                    self.plant_species_at(i, 1, 0.75);
                } else {
                    self.plant_tree_at(i, 0.75);
                }
            }
        });
    }

    fn apply_spawn_tool(&mut self, tool: Tool, px: f32, py: f32, brush: i32) {
        let Some(kind) = tool.spawn_kind() else {
            return;
        };
        let big = kind.info().size > 1.25;
        let count = if big {
            1
        } else {
            (1 + brush / 2).min(8) as u32
        };
        let mut placed = 0;
        for _ in 0..count * 4 + 8 {
            if placed >= count || self.creatures.len() >= MAX_CREATURES {
                break;
            }
            let ang = self.rng.f32() * std::f32::consts::TAU;
            let rad = self.rng.f32().sqrt() * (brush as f32 * 0.6 + 0.8);
            let x = px + ang.cos() * rad;
            let y = py + ang.sin() * rad;
            let age = if kind.is_person() {
                18.0 + self.rng.f32() * 30.0
            } else {
                4.0 + self.rng.f32() * 20.0
            };
            if self
                .add_creature(kind, x, y, 0, NO_CITY, Role::Civilian, age)
                .is_some()
            {
                placed += 1;
            }
        }
        if placed == 0 {
            self.log.push(LogEntry {
                text: String::from("NO ROOM FOR THIS CREATURE HERE"),
                color: LOG_INFO,
            });
        }
    }

    /// Area blast: hurts creatures, destroys buildings and changes land.
    /// mode 0 = no land change, 1 = scorched crater, 2 = antimatter sea.
    fn blast(&mut self, px: f32, py: f32, r: f32, dmg: f32, ignite_all: bool, mode: u8) {
        let px = px.clamp(0.001, world_w() as f32 - 0.001);
        let py = py.clamp(0.001, world_h() as f32 - 0.001);
        let r = r.clamp(1.0, 24.0);
        let gaia = self.laws.get(Law::GaiaCovenant);
        let rr = r + 0.5;
        if mode != 0 && !gaia {
            circle_cells(px, py, rr, |i, _x, _y, d| {
                let t = self.terrain[i];
                if mode == 2 {
                    self.set_terrain_raw(i, Terrain::DeepWater);
                    self.structure[i] = Structure::None;
                    return;
                }
                if t.is_water() {
                    return;
                }
                if self.structure[i] != Structure::None {
                    self.structure[i] = Structure::Ruin;
                }
                let nt = if d <= r * 0.40 {
                    Terrain::Lava
                } else if d <= r * 0.85 {
                    Terrain::Ash
                } else {
                    t
                };
                if nt != t {
                    self.set_terrain_raw(i, nt);
                }
            });
        }
        if mode == 0 && !gaia {
            circle_cells(px, py, rr * 0.9, |i, _x, _y, _d| {
                if self.structure[i] != Structure::None && !self.terrain[i].is_water() {
                    self.structure[i] = Structure::Ruin;
                }
            });
        }
        for c in &mut self.creatures {
            if c.hp <= 0.0 {
                continue;
            }
            let dx = c.x - px;
            let dy = c.y - py;
            let d = (dx * dx + dy * dy).sqrt();
            if d <= rr + 0.4 {
                let falloff = 1.0 - 0.55 * (d / (rr + 0.4)).min(1.0);
                c.hp -= dmg * falloff;
                if !c.traits.immune_stun() {
                    c.stunned = c.stunned.max(0.8 + r * 0.08);
                }
                if ignite_all && !c.traits.immune_fire() {
                    c.burning = c.burning.max(2.5 + r * 0.2);
                }
            }
        }
        if ignite_all && !gaia {
            let ir = (r * 0.8).max(1.0);
            circle_cells(px, py, ir, |i, _x, _y, _d| {
                if self.rng.chance(0.35) {
                    self.ignite(i);
                }
            });
        }
        let colors: [u32; 3] = if mode == 2 {
            [0xC7F0FF, 0x8FD4FF, 0xFFFFFF]
        } else {
            [0xFFE27A, 0xFFB23E, 0xF06A2A]
        };
        let n = (18.0 + r * 5.0).min(140.0) as u32;
        for _ in 0..n {
            let ang = self.rng.f32() * std::f32::consts::TAU;
            let rad = self.rng.f32().sqrt() * r * 0.7;
            let sx = px + ang.cos() * rad;
            let sy = py + ang.sin() * rad;
            let speed = 1.2 + self.rng.f32() * 4.0;
            let life = 0.4 + self.rng.f32() * 0.9;
            let color = colors[self.rng.index(3)];
            self.emit(sx, sy, ang.cos() * speed, ang.sin() * speed - 1.0, life, 0.5, 0.5, color, 1.5);
        }
        self.shake = self.shake.max((r / 10.0).min(1.0));
        if mode == 1 && !gaia && r >= 6.0 {
            self.log.push(LogEntry {
                text: String::from("A HUGE BLAST SHAKES THE WORLD!"),
                color: LOG_BAD,
            });
        }
    }

    fn apply_bomb_tool(&mut self, tool: Tool, px: f32, py: f32, brush: i32) {
        let b = brush as f32;
        match tool {
            Tool::TNT => {
                self.blast(px, py, 2.6, 24.0, true, 1);
                self.add_text(px, py - 0.8, "BOOM!", 0xFFB23E);
            }
            Tool::DelayedTNT => self.queue_bomb(px, py, 1.4, 0, 2.6 + b * 0.1),
            Tool::Grenade => self.queue_bomb(px, py, 0.5, 1, 2.4),
            Tool::Bomb => self.queue_bomb(px, py, 0.8, 2, 3.4 + b * 0.1),
            Tool::NapalmBomb => self.queue_bomb(px, py, 0.8, 3, 4.5 + b * 0.15),
            Tool::AtomicBomb => {
                self.queue_bomb(px, py, 1.2, 4, 8.0 + b * 0.2);
                self.log.push(LogEntry {
                    text: String::from("AN ATOMIC BOMB FALLS FROM THE SKY!"),
                    color: LOG_WAR,
                });
            }
            Tool::AntimatterBomb => {
                self.queue_bomb(px, py, 1.2, 5, 6.0 + b * 0.2);
                self.log.push(LogEntry {
                    text: String::from("AN ANTIMATTER BOMB FALLS!"),
                    color: LOG_WAR,
                });
            }
            Tool::TsarBomba => {
                self.queue_bomb(px, py, 1.8, 6, 16.0 + b * 0.5);
                self.log.push(LogEntry {
                    text: String::from("THE TSAR BOMBA IS COMING!"),
                    color: LOG_WAR,
                });
            }
            Tool::Landmine => self.queue_bomb(px, py, 12.0, 7, 2.0 + b * 0.1),
            Tool::WaterBomb => self.queue_bomb(px, py, 0.9, 8, 3.2 + b * 0.1),
            Tool::BowlingBall => self.queue_bomb(px, py, 0.3, 9, 2.4 + b * 0.1),
            _ => {}
        }
    }

    fn queue_bomb(&mut self, x: f32, y: f32, timer: f32, kind: u8, power: f32) {
        if self.bombs.len() >= 64 {
            self.detonate(kind, x, y, power);
            return;
        }
        self.bombs.push(PendingBomb {
            x,
            y,
            timer,
            kind,
            power,
        });
        self.add_text(x, y - 0.8, "!", 0xFFE27A);
    }

    fn detonate(&mut self, kind: u8, x: f32, y: f32, power: f32) {
        let r = power;
        match kind {
            0 | 1 => {
                self.blast(x, y, r, 20.0, true, 1);
                self.add_text(x, y - 0.8, "BOOM!", 0xFFB23E);
            }
            2 => {
                self.blast(x, y, r, 36.0, true, 1);
                self.add_text(x, y - 0.8, "BOOM!", 0xFFB23E);
            }
            3 => {
                self.blast(x, y, r, 26.0, true, 0);
                self.add_text(x, y - 0.8, "NAPALM!", 0xFF7A2E);
                self.log.push(LogEntry {
                    text: String::from("NAPALM BURNS THE LAND!"),
                    color: LOG_BAD,
                });
            }
            4 => {
                self.blast(x, y, r, 95.0, true, 1);
                self.add_text(x, y - 1.2, "ATOMIC BLAST!", 0xFFE27A);
            }
            5 => {
                self.blast(x, y, r, 85.0, false, 2);
                self.add_text(x, y - 1.2, "ANNIHILATED!", 0x9C5BC9);
                self.log.push(LogEntry {
                    text: String::from("ANTIMATTER ERASES THE LAND!"),
                    color: LOG_BAD,
                });
            }
            6 => {
                self.blast(x, y, r, 400.0, true, 1);
                self.blast(x, y, r * 0.6, 200.0, true, 1);
                self.add_text(x, y - 1.4, "TSAR BOMBA!", 0xFF7A6B);
            }
            7 => {
                self.blast(x, y, r.max(1.6), 30.0, true, 1);
                self.add_text(x, y - 0.8, "MINE!", 0xFFB23E);
            }
            8 => {
                self.blast(x, y, r, 30.0, false, 0);
                circle_cells(x, y, r + 0.6, |i, _x, _y, _d| {
                    self.fire[i] = 0;
                });
                for _ in 0..30 {
                    let ang = self.rng.f32() * std::f32::consts::TAU;
                    let rad = self.rng.f32().sqrt() * r;
                    let vx = self.rng.range_f32(-0.8, 0.8);
                    let vy = self.rng.range_f32(-2.2, -0.4);
                    let life = 0.6 + self.rng.f32() * 0.4;
                    self.emit(
                        x + ang.cos() * rad,
                        y + ang.sin() * rad,
                        vx,
                        vy,
                        life,
                        0.4,
                        0.4,
                        0x86D7EE,
                        3.0,
                    );
                }
                self.add_text(x, y - 0.8, "SPLASH!", 0x86D7EE);
            }
            _ => {
                self.blast(x, y, r, 30.0, true, 1);
                self.add_text(x, y - 0.8, "STRIKE!", 0xFFE27A);
            }
        }
    }

    fn apply_nature_tool(&mut self, tool: Tool, px: f32, py: f32, brush: i32) {
        match tool {
            Tool::Earthquake => self.p_earthquake(px, py, brush),
            Tool::Tornado => self.p_tornado(px, py, brush),
            Tool::Volcano => self.p_volcano(px, py, brush),
            Tool::AcidRain => self.p_acid_rain(px, py, brush),
            Tool::HeatRay => self.p_heat_ray(px, py, brush),
            Tool::WaterGeyser => self.p_geyser(px, py, brush, false),
            Tool::LavaGeyser => self.p_geyser(px, py, brush, true),
            Tool::RainCloud => {
                let r = (brush as f32 * 1.4 + 0.5).ceil() as i32;
                self.apply_rain(px, py, r);
                self.spawn_cloud(CloudKind::Rain, px, py, brush);
            }
            Tool::ThunderCloud => self.p_thunder_cloud(px, py, brush),
            Tool::HellCloud => self.p_element_cloud(px, py, brush, 1),
            Tool::AcidCloud => self.p_element_cloud(px, py, brush, 2),
            Tool::LavaCloud => self.p_element_cloud(px, py, brush, 3),
            Tool::SnowCloud => self.p_element_cloud(px, py, brush, 4),
            Tool::MagicCloud => self.p_element_cloud(px, py, brush, 5),
            Tool::AshCloud => self.p_element_cloud(px, py, brush, 6),
            Tool::RageCloud => self.p_element_cloud(px, py, brush, 7),
            Tool::Fertilize => self.p_fertilize(px, py, brush),
            _ => {}
        }
    }

    fn p_earthquake(&mut self, px: f32, py: f32, brush: i32) {
        let b = brush as f32;
        let r = b * 1.2 + 0.5;
        self.shake = 1.0;
        for c in &mut self.creatures {
            if c.hp <= 0.0 {
                continue;
            }
            let dx = c.x - px;
            let dy = c.y - py;
            if dx * dx + dy * dy <= (r + 0.5) * (r + 0.5) {
                c.hp -= 14.0;
                if !c.traits.immune_stun() {
                    c.stunned = c.stunned.max(1.0);
                }
            }
        }
        circle_cells(px, py, r + 0.4, |i, _x, _y, d| {
            if self.structure[i] != Structure::None
                && !self.terrain[i].is_water()
                && self.rng.chance(0.35 + d * 0.02)
            {
                self.structure[i] = Structure::Ruin;
            }
            if self.terrain[i].is_buildable()
                && self.structure[i] == Structure::None
                && self.rng.chance(0.06)
            {
                self.set_terrain_raw(i, Terrain::Ash);
            }
        });
        let n = 20 + brush as u32 * 3;
        for _ in 0..n {
            let ang = self.rng.f32() * std::f32::consts::TAU;
            let rad = self.rng.f32().sqrt() * r;
            let vx = self.rng.range_f32(-0.8, 0.8);
            let vy = self.rng.range_f32(-2.5, -0.5);
            let color = [0x8C7A66, 0x6B5A4A, 0xB0A49A][self.rng.index(3)];
            self.emit(px + ang.cos() * rad, py + ang.sin() * rad, vx, vy, 0.6, 0.4, 0.4, color, 2.0);
        }
        self.add_text(px, py - 0.8, "QUAKE!", 0xFFE27A);
        self.log.push(LogEntry {
            text: String::from("DRRR DRRR! THE GROUND IS SHAKING!"),
            color: LOG_BAD,
        });
    }

    fn p_tornado(&mut self, px: f32, py: f32, brush: i32) {
        let b = brush as f32;
        let r = b * 1.2 + 0.5;
        self.shake = self.shake.max(0.6);
        let n = self.creatures.len();
        for i in 0..n {
            if self.creatures[i].hp <= 0.0 {
                continue;
            }
            let dx = self.creatures[i].x - px;
            let dy = self.creatures[i].y - py;
            if dx * dx + dy * dy > (r + 0.5) * (r + 0.5) {
                continue;
            }
            let ang = self.rng.f32() * std::f32::consts::TAU;
            let rad = r + 1.0 + self.rng.f32() * 3.0;
            let nx = (px + ang.cos() * rad).clamp(0.5, world_w() as f32 - 0.5);
            let ny = (py + ang.sin() * rad).clamp(0.5, world_h() as f32 - 0.5);
            let kind = self.creatures[i].kind;
            let (fx, fy) = self.find_spawn_pos(kind, nx, ny).unwrap_or((nx, ny));
            self.creatures[i].x = fx;
            self.creatures[i].y = fy;
            self.creatures[i].hp -= 18.0;
            if !self.creatures[i].traits.immune_stun() {
                self.creatures[i].stunned = self.creatures[i].stunned.max(0.8);
            }
        }
        let gaia = self.laws.get(Law::GaiaCovenant);
        circle_cells(px, py, r + 0.3, |i, _x, _y, _d| {
            if self.structure[i] != Structure::None && !self.terrain[i].is_water() && !gaia {
                self.structure[i] = Structure::Ruin;
            }
        });
        let count = 60 + brush as usize * 8;
        for k in 0..count {
            let ang = k as f32 * 0.5 + self.rng.f32();
            let rad = (k as f32 / count as f32) * r;
            let vx = ang.cos() * 3.0;
            let vy = ang.sin() * 3.0 - 1.5;
            let color = [0xE8EEF0, 0xC7D0D8, 0x9AA2AC][self.rng.index(3)];
            self.emit(px + ang.cos() * rad, py + ang.sin() * rad, vx, vy, 0.7, 0.5, 0.5, color, -0.3);
        }
        self.add_text(px, py - 0.8, "TORNADO!", 0xC7D0D8);
        self.log.push(LogEntry {
            text: String::from("WHOOOOSH! A TORNADO HAS APPEARED!"),
            color: LOG_BAD,
        });
    }

    fn p_volcano(&mut self, px: f32, py: f32, brush: i32) {
        let b = brush as f32;
        let r = b + 0.5;
        circle_cells(px, py, r, |i, _x, _y, d| {
            if d <= 0.9 {
                self.set_terrain_raw(i, Terrain::Lava);
                self.lava_ttl[i] = 90;
            } else if d <= r * 0.55 {
                self.set_terrain_raw(i, Terrain::Mountain);
            } else if self.terrain[i].is_walkable() {
                self.set_terrain_raw(i, Terrain::Ash);
            }
        });
        let mut put = 0;
        for _ in 0..40 {
            if put >= 10 {
                break;
            }
            let ang = self.rng.f32() * std::f32::consts::TAU;
            let rad = r + self.rng.f32() * 2.5;
            let ix = (px + ang.cos() * rad) as i32;
            let iy = (py + ang.sin() * rad) as i32;
            if in_bounds(ix, iy) {
                let i = iy as usize * world_w() + ix as usize;
                if self.terrain[i].is_buildable() && self.structure[i] == Structure::None {
                    self.set_terrain_raw(i, Terrain::Lava);
                    put += 1;
                }
            }
        }
        for c in &mut self.creatures {
            if c.hp <= 0.0 {
                continue;
            }
            let dx = c.x - px;
            let dy = c.y - py;
            if dx * dx + dy * dy <= (r + 1.5) * (r + 1.5) {
                c.hp -= 35.0;
                if !c.traits.immune_fire() {
                    c.burning = c.burning.max(3.0);
                }
            }
        }
        self.shake = self.shake.max(0.7);
        self.add_text(px, py - 1.0, "VOLCANO!", 0xFF7A2E);
        self.log.push(LogEntry {
            text: String::from("A VOLCANO ERUPTS!"),
            color: LOG_BAD,
        });
    }

    fn p_acid_rain(&mut self, px: f32, py: f32, brush: i32) {
        let b = brush as f32;
        let r = b * 1.2 + 0.5;
        let gaia = self.laws.get(Law::GaiaCovenant);
        for c in &mut self.creatures {
            if c.hp <= 0.0 || c.traits.immune_poison() {
                continue;
            }
            let dx = c.x - px;
            let dy = c.y - py;
            if dx * dx + dy * dy <= (r + 0.3) * (r + 0.3) {
                c.hp -= 20.0;
                c.poisoned = c.poisoned.max(5.0);
            }
        }
        if !gaia {
            circle_cells(px, py, r + 0.3, |i, _x, _y, _d| {
                if self.terrain[i].is_buildable()
                    && self.structure[i] == Structure::None
                    && self.rng.chance(0.25)
                {
                    self.set_terrain_raw(i, Terrain::Ash);
                } else if self.structure[i] != Structure::None
                    && self.structure[i] != Structure::AcidproofStockpile
                    && !self.terrain[i].is_water()
                    && self.rng.chance(0.2)
                {
                    self.structure[i] = Structure::Ruin;
                    self.tier[i] = 0;
                    self.site_target[i] = 0;
                    self.site_progress[i] = 0;
                    self.decay[i] = 0;
                }
                self.fire[i] = 0;
            });
        }
        let n = 40 + brush as u32 * 6;
        for _ in 0..n {
            let ang = self.rng.f32() * std::f32::consts::TAU;
            let rad = self.rng.f32().sqrt() * r;
            let x = px + ang.cos() * rad;
            let y = py - (self.rng.f32() * r * 1.2 + 0.2) + ang.sin() * rad * 0.3;
            let vx = self.rng.range_f32(-0.3, 0.3);
            let vy = 8.5 + self.rng.f32() * 3.0;
            let color = [0x9BE06A, 0x6FB84A, 0xC6F07A][self.rng.index(3)];
            self.emit(x, y, vx, vy, 0.8, 0.16, 0.55, color, 0.0);
        }
        self.add_text(px, py - 0.8, "ACID RAIN!", 0x9BE06A);
        self.log.push(LogEntry {
            text: String::from("ACID RAIN BURNS THE LAND!"),
            color: LOG_BAD,
        });
    }

    fn p_heat_ray(&mut self, px: f32, py: f32, brush: i32) {
        let b = brush as f32;
        let r = b + 0.25;
        for c in &mut self.creatures {
            if c.hp <= 0.0 {
                continue;
            }
            let dx = c.x - px;
            let dy = c.y - py;
            if dx * dx + dy * dy <= (r + 0.3) * (r + 0.3) {
                c.hp -= 16.0;
                if !c.traits.immune_fire() {
                    c.burning = c.burning.max(3.0);
                }
            }
        }
        circle_cells(px, py, r, |i, _x, _y, d| {
            let t = self.terrain[i];
            if t.is_water() {
                if t != Terrain::DeepWater {
                    self.set_terrain_raw(i, Terrain::Shallow);
                }
                return;
            }
            if d <= r * 0.45 {
                self.set_terrain_raw(i, Terrain::Lava);
            } else if t.is_buildable() {
                if self.rng.chance(0.5) {
                    self.set_terrain_raw(i, Terrain::Ash);
                }
                let _ = self.ignite(i);
            }
        });
        for _ in 0..(30 + brush as u32 * 4) {
            let ang = self.rng.f32() * std::f32::consts::TAU;
            let rad = self.rng.f32().sqrt() * r;
            let vx = self.rng.range_f32(-0.4, 0.4);
            let vy = self.rng.range_f32(-1.8, -0.4);
            let color = [0xFFE27A, 0xFF9A2E, 0xFF5A2E][self.rng.index(3)];
            self.emit(px + ang.cos() * rad, py + ang.sin() * rad, vx, vy, 0.6, 0.34, 0.34, color, -0.4);
        }
    }

    fn p_geyser(&mut self, px: f32, py: f32, brush: i32, lava: bool) {
        let b = brush as f32;
        let r = b + 0.5;
        for c in &mut self.creatures {
            if c.hp <= 0.0 {
                continue;
            }
            let dx = c.x - px;
            let dy = c.y - py;
            if dx * dx + dy * dy <= (r + 0.3) * (r + 0.3) {
                c.x = (c.x + self.rng.range_f32(-1.5, 1.5)).clamp(0.5, world_w() as f32 - 0.5);
                c.y = (c.y + self.rng.range_f32(-1.5, 1.5)).clamp(0.5, world_h() as f32 - 0.5);
                if !c.traits.immune_stun() {
                    c.stunned = c.stunned.max(0.5);
                }
                if lava && !c.traits.immune_fire() {
                    c.hp -= 22.0;
                    c.burning = c.burning.max(2.5);
                }
            }
        }
        if lava {
            circle_cells(px, py, r * 0.6, |i, _x, _y, d| {
                if d <= 0.8 || self.rng.chance(0.35) {
                    if !self.terrain[i].is_water() {
                        self.set_terrain_raw(i, Terrain::Lava);
                    }
                }
            });
        } else {
            circle_cells(px, py, r, |i, _x, _y, _d| {
                self.fire[i] = 0;
                if self.terrain[i] == Terrain::Sand && self.rng.chance(0.15) {
                    self.terrain[i] = Terrain::Grass;
                }
            });
        }
        let colors: [u32; 3] = if lava {
            [0xFFB23E, 0xFF7A2E, 0xFFE27A]
        } else {
            [0x86D7EE, 0xC7F0FF, 0x4FC3D9]
        };
        for _ in 0..(50 + brush as usize * 6) {
            let ang = self.rng.f32() * std::f32::consts::TAU;
            let rad = self.rng.f32() * r * 0.5;
            let vx = self.rng.range_f32(-0.5, 0.5);
            let vy = -(4.0 + self.rng.f32() * 4.0);
            let color = colors[self.rng.index(3)];
            self.emit(px + ang.cos() * rad, py + ang.sin() * rad, vx, vy, 0.8, 0.35, 0.35, color, 4.0);
        }
        self.add_text(px, py - 0.8, if lava { "LAVA GEYSER!" } else { "WATER GEYSER!" }, colors[0]);
    }

    /// A large cloud body that drifts from left to right above the effect.
    fn emit_cloud_top(&mut self, px: f32, py: f32, r: f32, colors: [u32; 2]) {
        let count = 10 + ((r as usize) / 2).min(8);
        for k in 0..count {
            let spread = r * 0.85 + 1.5;
            let oxr = self.rng.range_f32(-spread, spread);
            let oyr = self.rng.range_f32(-0.8, 0.8) - oxr.abs() * 0.25;
            let (w, h) = if k < count / 2 { (4.6, 1.5) } else { (2.8, 1.0) };
            let col = if k % 2 == 0 { colors[0] } else { colors[1] };
            self.emit(px + oxr, py - 4.2 + oyr, 1.2, 0.0, 4.0, w, h, col, 0.0);
        }
    }

    /// Place a big cloud that crosses the whole map and affects the land below.
    fn spawn_cloud(&mut self, kind: CloudKind, px: f32, py: f32, brush: i32) {
        if self.clouds.len() >= 24 {
            return;
        }
        let r = brush.clamp(1, 10) as f32 * 1.6 + 3.0;
        self.clouds.push(Cloud {
            kind,
            x: px,
            y: py,
            r,
            vx: 3.0,
            acc: 0.0,
        });
        self.emit_cloud_top(px, py, r, cloud_palette(kind));
    }

    fn update_clouds(&mut self, dt: f32) {
        if self.clouds.is_empty() {
            return;
        }
        let ww = world_w() as f32;
        let mut i = 0;
        while i < self.clouds.len() {
            self.clouds[i].x += self.clouds[i].vx * dt;
            self.clouds[i].acc += dt;
            if self.clouds[i].acc >= 0.25 {
                self.clouds[i].acc -= 0.25;
                let kind = self.clouds[i].kind;
                let cx = self.clouds[i].x;
                let cy = self.clouds[i].y;
                let r = self.clouds[i].r;
                self.apply_cloud_pulse(kind, cx, cy, r);
            }
            if self.clouds[i].x - self.clouds[i].r > ww + 2.0 {
                self.clouds.remove(i);
            } else {
                i += 1;
            }
        }
    }

    fn apply_cloud_pulse(&mut self, kind: CloudKind, cx: f32, cy: f32, r: f32) {
        let gaia = self.laws.get(Law::GaiaCovenant);
        circle_cells(cx, cy, r, |i, _x, _y, d| {
            match kind {
                CloudKind::Rain => {
                    if self.fire[i] > 0 {
                        self.fire[i] = 0;
                    }
                    match self.terrain[i] {
                        Terrain::Lava => {
                            if self.rng.chance(0.45) {
                                self.set_terrain_raw(i, Terrain::Ash);
                            } else {
                                self.lava_ttl[i] = self.lava_ttl[i].min(12);
                            }
                        }
                        Terrain::Ash => {
                            if self.rng.chance(0.35) {
                                self.set_terrain_raw(i, Terrain::Grass);
                            }
                        }
                        Terrain::Sand => {
                            if self.structure[i] == Structure::None && self.rng.chance(0.10) {
                                self.set_terrain_raw(i, Terrain::Grass);
                            }
                        }
                        _ => {}
                    }
                }
                CloudKind::Thunder => {
                    if self.fire[i] > 0 {
                        self.fire[i] = 0;
                    }
                }
                CloudKind::Hell if !gaia => {
                    if self.rng.chance(0.08) {
                        self.ignite(i);
                    }
                }
                CloudKind::Acid if !gaia => {
                    self.fire[i] = 0;
                    if self.terrain[i].is_buildable()
                        && self.structure[i] == Structure::None
                        && self.rng.chance(0.08)
                    {
                        self.set_terrain_raw(i, Terrain::Ash);
                    } else if self.structure[i] != Structure::None
                        && self.structure[i] != Structure::AcidproofStockpile
                        && !self.terrain[i].is_water()
                        && self.rng.chance(0.05)
                    {
                        self.structure[i] = Structure::Ruin;
                        self.tier[i] = 0;
                        self.site_target[i] = 0;
                        self.site_progress[i] = 0;
                        self.decay[i] = 0;
                    }
                }
                CloudKind::Lava if !gaia => {
                    if self.terrain[i].is_buildable()
                        && self.structure[i] == Structure::None
                        && self.rng.chance(0.04)
                    {
                        self.set_terrain_raw(i, Terrain::Lava);
                    }
                }
                CloudKind::Snow => {
                    if !self.terrain[i].is_water()
                        && self.terrain[i] != Terrain::Snow
                        && self.rng.chance(0.18)
                    {
                        self.set_terrain_raw(i, Terrain::Snow);
                    }
                }
                CloudKind::Magic if !gaia => {
                    self.fire[i] = 0;
                    if self.terrain[i].is_buildable()
                        && self.structure[i] == Structure::None
                        && self.rng.chance(0.12)
                    {
                        self.set_terrain_raw(i, Terrain::Enchanted);
                    }
                }
                CloudKind::Ash if !gaia => {
                    if self.terrain[i].is_buildable()
                        && self.structure[i] == Structure::None
                        && self.rng.chance(0.08)
                    {
                        self.set_terrain_raw(i, Terrain::Ash);
                    }
                }
                CloudKind::Life => {
                    if self.terrain[i] == Terrain::Grass
                        && self.structure[i] == Structure::None
                        && d <= r * 0.85
                        && self.rng.chance(0.10)
                    {
                        self.set_terrain_raw(i, Terrain::Forest);
                        self.plant_tree_at(i, 0.8);
                    } else if self.laws.get(Law::RandomSeeds)
                        && self.terrain[i].is_walkable()
                        && self.structure[i] == Structure::None
                        && self.trees[i] == 0
                        && self.rng.chance(0.06)
                    {
                        self.plant_tree_at(i, 0.8);
                    }
                }
                _ => {}
            }
        });
        for c in &mut self.creatures {
            if c.hp <= 0.0 {
                continue;
            }
            let dx = c.x - cx;
            let dy = c.y - cy;
            if dx * dx + dy * dy > (r + 0.3) * (r + 0.3) {
                continue;
            }
            match kind {
                CloudKind::Thunder => {
                    c.hp -= 1.0;
                }
                CloudKind::Hell => {
                    c.hp -= 4.0;
                    if !c.traits.immune_fire() {
                        c.burning = c.burning.max(3.0);
                    }
                }
                CloudKind::Acid => {
                    if !c.traits.immune_poison() {
                        c.hp -= 2.5;
                        c.poisoned = c.poisoned.max(3.0);
                    }
                }
                CloudKind::Lava => {
                    c.hp -= 5.0;
                    if !c.traits.immune_fire() {
                        c.burning = c.burning.max(3.5);
                    }
                }
                CloudKind::Snow => {
                    if !c.traits.immune_stun() {
                        c.stunned = c.stunned.max(0.5);
                    }
                }
                CloudKind::Magic => {
                    c.hp = (c.hp + 1.5).min(c.max_hp);
                    c.blessed = c.blessed.max(4.0);
                    c.infected = false;
                    c.burning = 0.0;
                    c.poisoned = 0.0;
                }
                CloudKind::Ash => {
                    if !c.traits.immune_poison() {
                        c.hp -= 1.5;
                        c.poisoned = c.poisoned.max(2.5);
                    }
                }
                CloudKind::Rage => {
                    if !c.traits.has(TraitKind::Madness) {
                        c.traits.insert(TraitKind::Madness);
                    }
                }
                CloudKind::Life => {
                    c.hp = (c.hp + 1.2).min(c.max_hp);
                    c.blessed = c.blessed.max(3.0);
                    c.infected = false;
                    c.burning = 0.0;
                    c.poisoned = 0.0;
                }
                CloudKind::Rain => {}
            }
        }
        if kind == CloudKind::Thunder && self.rng.chance(0.35) {
            let ang = self.rng.f32() * std::f32::consts::TAU;
            let rad = self.rng.f32().sqrt() * r;
            let lx = (cx + ang.cos() * rad).clamp(1.0, world_w() as f32 - 1.0);
            let ly = (cy + ang.sin() * rad).clamp(1.0, world_h() as f32 - 1.0);
            self.apply_lightning(lx, ly);
        }
    }

    fn p_thunder_cloud(&mut self, px: f32, py: f32, brush: i32) {
        let b = brush as f32;
        let r = b * 1.4 + 0.5;
        self.spawn_cloud(CloudKind::Thunder, px, py, brush);
        let strikes = 3 + (b / 2.0) as u32;
        for _ in 0..strikes {
            let ang = self.rng.f32() * std::f32::consts::TAU;
            let rad = self.rng.f32().sqrt() * r;
            self.apply_lightning(px + ang.cos() * rad, py + ang.sin() * rad);
        }
        self.log.push(LogEntry {
            text: String::from("THUNDER ROLLS ACROSS THE LAND!"),
            color: LOG_BAD,
        });
    }

    fn p_element_cloud(&mut self, px: f32, py: f32, brush: i32, mode: u8) {
        let b = brush as f32;
        let r = b * 1.4 + 0.5;
        let mut mad: Vec<usize> = Vec::new();
        let r2 = (r + 0.3) * (r + 0.3);
        for i in 0..self.creatures.len() {
            let c = &mut self.creatures[i];
            if c.hp <= 0.0 {
                continue;
            }
            let dx = c.x - px;
            let dy = c.y - py;
            if dx * dx + dy * dy > r2 {
                continue;
            }
            match mode {
                1 => {
                    c.hp -= 18.0;
                    if !c.traits.immune_fire() {
                        c.burning = c.burning.max(3.0);
                    }
                }
                2 => {
                    if !c.traits.immune_poison() {
                        c.hp -= 12.0;
                        c.poisoned = c.poisoned.max(4.0);
                    }
                }
                3 => {
                    c.hp -= 22.0;
                    if !c.traits.immune_fire() {
                        c.burning = c.burning.max(3.5);
                    }
                }
                4 => {
                    if !c.traits.immune_stun() {
                        c.stunned = c.stunned.max(0.5);
                    }
                }
                5 => {
                    c.hp = (c.hp + 22.0).min(c.max_hp);
                    c.infected = false;
                    c.burning = 0.0;
                    c.poisoned = 0.0;
                    c.bleeding = 0.0;
                    c.blessed = c.blessed.max(8.0);
                }
                6 => {
                    if !c.traits.immune_poison() {
                        c.hp -= 8.0;
                        c.poisoned = c.poisoned.max(3.0);
                    }
                }
                7 => {
                    if !c.traits.has(TraitKind::Madness) {
                        mad.push(i);
                    }
                }
                _ => {}
            }
        }
        for i in mad {
            let mut m = self.creatures[i].traits;
            m.insert(TraitKind::Madness);
            self.set_traits(i, m);
        }
        let gaia = self.laws.get(Law::GaiaCovenant);
        if !gaia {
            circle_cells(px, py, r, |i, _x, _y, _d| match mode {
                1 => {
                    if self.rng.chance(0.3) {
                        self.ignite(i);
                    }
                }
                2 => {
                    self.fire[i] = 0;
                    if self.terrain[i].is_buildable()
                        && self.structure[i] == Structure::None
                        && self.rng.chance(0.18)
                    {
                        self.set_terrain_raw(i, Terrain::Ash);
                    } else if self.structure[i] != Structure::None
                        && self.structure[i] != Structure::AcidproofStockpile
                        && !self.terrain[i].is_water()
                        && self.rng.chance(0.12)
                    {
                        self.structure[i] = Structure::Ruin;
                        self.tier[i] = 0;
                        self.site_target[i] = 0;
                        self.site_progress[i] = 0;
                        self.decay[i] = 0;
                    }
                }
                3 => {
                    if self.terrain[i].is_buildable()
                        && self.structure[i] == Structure::None
                        && self.rng.chance(0.10)
                    {
                        self.set_terrain_raw(i, Terrain::Lava);
                    }
                }
                4 => {
                    if !self.terrain[i].is_water() && self.terrain[i] != Terrain::Snow {
                        self.set_terrain_raw(i, Terrain::Snow);
                    }
                }
                5 => {
                    self.fire[i] = 0;
                    if self.terrain[i].is_buildable()
                        && self.structure[i] == Structure::None
                        && self.rng.chance(0.4)
                    {
                        self.set_terrain_raw(i, Terrain::Enchanted);
                    }
                }
                6 => {
                    if self.terrain[i].is_buildable()
                        && self.structure[i] == Structure::None
                        && self.rng.chance(0.25)
                    {
                        self.set_terrain_raw(i, Terrain::Ash);
                    }
                }
                _ => {}
            });
        }
        let colors: [u32; 3] = match mode {
            1 => [0xFF9A2E, 0xFF5A2E, 0xFFE27A],
            2 => [0x9BE06A, 0x6FB84A, 0xC6F07A],
            3 => [0xFF7A2E, 0xFFB23E, 0xFFE27A],
            4 => [0xFFFFFF, 0xE8EEF0, 0xBFEAF5],
            5 => [0xE08AF0, 0x74D2E6, 0xFFE88A],
            6 => [0x6B6468, 0x4D4A50, 0x9AA2AC],
            _ => [0xFF5A5A, 0xC85E22, 0xFF9A6A],
        };
        let kind = match mode {
            1 => CloudKind::Hell,
            2 => CloudKind::Acid,
            3 => CloudKind::Lava,
            4 => CloudKind::Snow,
            5 => CloudKind::Magic,
            6 => CloudKind::Ash,
            _ => CloudKind::Rage,
        };
        self.spawn_cloud(kind, px, py, brush);
        let n = 50 + brush as u32 * 4;
        for _ in 0..n {
            let ang = self.rng.f32() * std::f32::consts::TAU;
            let rad = self.rng.f32().sqrt() * r;
            let x = px + ang.cos() * rad;
            let y = py - (self.rng.f32() * r * 0.9 + 0.2) + ang.sin() * rad * 0.25;
            let vx = 1.2 + self.rng.range_f32(-0.15, 0.15);
            let vy = if mode == 4 { 2.5 + self.rng.f32() * 1.5 } else { 7.0 + self.rng.f32() * 3.0 };
            let color = colors[self.rng.index(3)];
            self.emit(x, y, vx, vy, 0.8, 0.3, 0.42, color, 0.0);
        }
        let (text, log) = match mode {
            1 => ("HELL CLOUD!", "A HELL CLOUD RAINS FIRE!"),
            2 => ("ACID CLOUD!", "AN ACID CLOUD BURNS THE LAND!"),
            3 => ("LAVA CLOUD!", "A LAVA CLOUD RAINS FIRE AND ROCK!"),
            4 => ("SNOW CLOUD!", "SNOW FALLS OVER THE LAND!"),
            5 => ("MAGIC CLOUD!", "MAGIC RAIN HEALS THE LAND!"),
            6 => ("ASH CLOUD!", "AN ASH CLOUD CHOKES THE LAND!"),
            _ => ("RAGE CLOUD!", "A RAGE CLOUD SPREADS MADNESS!"),
        };
        self.add_text(px, py - 0.8, text, colors[0]);
        self.log.push(LogEntry {
            text: String::from(log),
            color: if mode == 4 || mode == 5 { LOG_GOOD } else { LOG_BAD },
        });
    }

    fn p_fertilize(&mut self, px: f32, py: f32, brush: i32) {
        let r = brush as f32 + 0.25;
        circle_cells(px, py, r, |i, _x, _y, _d| {
            if self.structure[i] != Structure::None {
                return;
            }
            // Trees Fertilizer grows the trees of the current biome and
            // leaves the ground unchanged.
            match self.terrain[i] {
                Terrain::Grass => {
                    self.plant_species_at(i, 1, 0.55);
                }
                Terrain::Sand => {
                    self.plant_tree_at(i, 0.45);
                }
                t if terrain_tree_species(t) != 0 => {
                    self.plant_tree_at(i, 0.55);
                }
                _ => {}
            }
        });
        for _ in 0..(24 + brush as u32 * 4) {
            let ang = self.rng.f32() * std::f32::consts::TAU;
            let rad = self.rng.f32().sqrt() * r;
            let vx = self.rng.range_f32(-0.3, 0.3);
            let vy = self.rng.range_f32(-1.4, -0.3);
            let color = [0x7BC660, 0x9BD46B, 0x4D9B52][self.rng.index(3)];
            self.emit(px + ang.cos() * rad, py + ang.sin() * rad, vx, vy, 0.8, 0.3, 0.3, color, -0.3);
        }
    }

    fn apply_chaos_tool(&mut self, tool: Tool, px: f32, py: f32, brush: i32) {
        match tool {
            Tool::Fireworks => self.p_fireworks(px, py, brush),
            Tool::Fuse => self.p_fuse(px, py, brush),
            Tool::Force => self.p_push(px, py, brush, true),
            Tool::Magnet => self.p_push(px, py, brush, false),
            Tool::GreyGoo => self.p_grey_goo(px, py, brush),
            Tool::Tumor => self.p_tumor(px, py, brush),
            Tool::ZombieInfection => self.p_zombie(px, py, brush),
            Tool::Madness => self.p_madness(px, py, brush),
            Tool::Curse => self.p_curse(px, py, brush),
            Tool::DivineLight => self.p_divine_light(px, py, brush),
            Tool::BloodRain => self.p_blood_rain(px, py, brush),
            Tool::CloneRain => self.p_clone_rain(px, py, brush),
            Tool::Dispel => self.p_dispel(px, py, brush),
            Tool::InfinityCoin => self.p_infinity_coin(px, py),
            Tool::LivingPlants => self.p_living_plants(px, py, brush),
            Tool::LivingHouses => self.p_living_houses(px, py, brush),
            _ => {}
        }
    }

    /// Add or remove one trait on every creature inside the radius.
    fn trait_circle(&mut self, px: f32, py: f32, r: f32, kind: TraitKind, add: bool) -> u32 {
        let r2 = r * r;
        let mut idxs: Vec<usize> = Vec::new();
        for (i, c) in self.creatures.iter().enumerate() {
            if c.hp <= 0.0 || c.traits.has(kind) == add {
                continue;
            }
            let dx = c.x - px;
            let dy = c.y - py;
            if dx * dx + dy * dy <= r2 {
                idxs.push(i);
            }
        }
        for &i in &idxs {
            let mut m = self.creatures[i].traits;
            if add {
                m.insert(kind);
            } else {
                m.remove(kind);
            }
            self.set_traits(i, m);
        }
        idxs.len() as u32
    }

    fn p_fireworks(&mut self, px: f32, py: f32, brush: i32) {
        let palette = [
            0xFF6A5A, 0xFFE27A, 0x74D2E6, 0xE08AF0, 0x8FE08F, 0xFFFFFF,
        ];
        for burst in 0..3 {
            let x = px + self.rng.range_f32(-1.5, 1.5);
            let y = py + self.rng.range_f32(-1.5, 1.5);
            let col = palette[self.rng.index(palette.len())];
            for k in 0..24 {
                let ang = k as f32 / 24.0 * std::f32::consts::TAU;
                let speed = 1.5 + self.rng.f32() * 2.5;
                let life = 0.7 + self.rng.f32() * 0.6;
                self.emit(
                    x,
                    y,
                    ang.cos() * speed,
                    ang.sin() * speed - 1.0,
                    life,
                    0.34,
                    0.34,
                    if k % 3 == 0 { 0xFFFFFF } else { col },
                    1.2,
                );
            }
            let _ = burst;
        }
        self.add_text(px, py - 0.8, "FIREWORKS!", 0xFFE27A);
        self.log.push(LogEntry {
            text: String::from("FIREWORKS LIGHT THE SKY!"),
            color: LOG_GOLD,
        });
        let _ = brush;
    }

    fn p_fuse(&mut self, px: f32, py: f32, brush: i32) {
        let r = brush as f32 + 0.25;
        circle_cells(px, py, r, |i, x, y, _d| {
            if self.ignite(i) {
                for _ in 0..2 {
                    let vx = self.rng.range_f32(-0.6, 0.6);
                    let vy = self.rng.range_f32(-2.0, -0.4);
                    let life = 0.5 + self.rng.f32() * 0.4;
                    let color = [0xFFE27A, 0xFF9A2E][self.rng.index(2)];
                    self.emit(
                        x as f32 + 0.5,
                        y as f32 + 0.5,
                        vx,
                        vy,
                        life,
                        0.28,
                        0.28,
                        color,
                        -0.4,
                    );
                }
            }
        });
        self.add_text(px, py - 0.8, "FSSS...", 0xFFE27A);
    }

    fn p_push(&mut self, px: f32, py: f32, brush: i32, outward: bool) {
        let r = brush as f32 + 0.25;
        let n = self.creatures.len();
        for i in 0..n {
            if self.creatures[i].hp <= 0.0 {
                continue;
            }
            let dx = self.creatures[i].x - px;
            let dy = self.creatures[i].y - py;
            let d = (dx * dx + dy * dy).sqrt();
            if d > r + 0.3 {
                continue;
            }
            if outward {
                let (nx, ny) = if d < 0.01 {
                    let a = self.rng.f32() * std::f32::consts::TAU;
                    (px + a.cos() * (r + 1.5), py + a.sin() * (r + 1.5))
                } else {
                    (px + dx / d * (r + 1.5), py + dy / d * (r + 1.5))
                };
                self.creatures[i].x = nx.clamp(0.5, world_w() as f32 - 0.5);
                self.creatures[i].y = ny.clamp(0.5, world_h() as f32 - 0.5);
                if !self.creatures[i].traits.immune_stun() {
                    self.creatures[i].stunned = self.creatures[i].stunned.max(0.4);
                }
            } else {
                let f = 0.55;
                self.creatures[i].x = px + dx * (1.0 - f);
                self.creatures[i].y = py + dy * (1.0 - f);
            }
        }
        let ring = 36;
        for k in 0..ring {
            let ang = k as f32 / ring as f32 * std::f32::consts::TAU;
            let rad = r + 0.6;
            self.emit(
                px + ang.cos() * rad,
                py + ang.sin() * rad,
                if outward { ang.cos() * 2.0 } else { -ang.cos() * 2.0 },
                if outward { ang.sin() * 2.0 } else { -ang.sin() * 2.0 },
                0.5,
                0.4,
                0.4,
                if outward { 0xE8EEF0 } else { 0xB687F5 },
                0.0,
            );
        }
        self.add_text(
            px,
            py - 0.8,
            if outward { "FORCE!" } else { "MAGNET!" },
            if outward { 0xE8EEF0 } else { 0xB687F5 },
        );
    }

    fn p_grey_goo(&mut self, px: f32, py: f32, brush: i32) {
        let r = brush as f32 + 0.5;
        let gaia = self.laws.get(Law::GaiaCovenant);
        if !gaia {
            circle_cells(px, py, r + 0.3, |i, _x, _y, d| {
                let t = self.terrain[i];
                if t == Terrain::DeepWater {
                    return;
                }
                if d <= r * 0.7 {
                    self.set_terrain_raw(i, Terrain::DeepWater);
                    self.structure[i] = Structure::None;
                } else if t.is_walkable() {
                    self.set_terrain_raw(i, Terrain::Water);
                    self.structure[i] = Structure::None;
                }
            });
        }
        let r2 = (r + 0.4) * (r + 0.4);
        for c in &mut self.creatures {
            if c.hp <= 0.0 {
                continue;
            }
            let dx = c.x - px;
            let dy = c.y - py;
            if dx * dx + dy * dy <= r2 {
                c.hp -= 60.0;
            }
        }
        for _ in 0..(40 + brush as u32 * 4) {
            let ang = self.rng.f32() * std::f32::consts::TAU;
            let rad = self.rng.f32().sqrt() * r;
            let vx = self.rng.range_f32(-0.8, 0.8);
            let vy = self.rng.range_f32(-1.4, 0.2);
            let color = [0x9AA2AC, 0x6B7480, 0xC7D0D8][self.rng.index(3)];
            self.emit(px + ang.cos() * rad, py + ang.sin() * rad, vx, vy, 0.8, 0.45, 0.45, color, 0.5);
        }
        self.add_text(px, py - 0.8, "GREY GOO!", 0xC7D0D8);
        self.log.push(LogEntry {
            text: String::from("GREY GOO DEVOURS THE LAND!"),
            color: LOG_BAD,
        });
    }

    fn p_tumor(&mut self, px: f32, py: f32, brush: i32) {
        let r = brush as f32 + 0.5;
        let gaia = self.laws.get(Law::GaiaCovenant);
        if !gaia {
            circle_cells(px, py, r, |i, _x, _y, _d| {
                if self.terrain[i].is_walkable()
                    && self.structure[i] == Structure::None
                    && self.rng.chance(0.7)
                {
                    self.set_terrain_raw(i, Terrain::Corrupted);
                }
            });
        }
        let count = (1 + brush / 3).min(5) as u32;
        let mut spawned = 0;
        for _ in 0..count * 4 {
            if spawned >= count || self.creatures.len() + 4 >= MAX_CREATURES {
                break;
            }
            let ang = self.rng.f32() * std::f32::consts::TAU;
            let rad = self.rng.f32().sqrt() * r * 0.7;
            if self
                .add_creature(
                    CreatureKind::TumorMonster,
                    px + ang.cos() * rad,
                    py + ang.sin() * rad,
                    0,
                    NO_CITY,
                    Role::Civilian,
                    0.0,
                )
                .is_some()
            {
                spawned += 1;
            }
        }
        for _ in 0..26 {
            let ang = self.rng.f32() * std::f32::consts::TAU;
            let rad = self.rng.f32().sqrt() * r;
            let vx = self.rng.range_f32(-0.4, 0.4);
            let vy = self.rng.range_f32(-1.4, -0.2);
            let color = [0xE67EB5, 0xC2558F, 0xF2A6CC][self.rng.index(3)];
            self.emit(px + ang.cos() * rad, py + ang.sin() * rad, vx, vy, 0.8, 0.42, 0.42, color, -0.2);
        }
        self.add_text(px, py - 0.8, "TUMOR!", 0xE67EB5);
        self.log.push(LogEntry {
            text: String::from("A TUMOR GROWS ON THE LAND!"),
            color: LOG_BAD,
        });
    }

    fn p_zombie(&mut self, px: f32, py: f32, brush: i32) {
        let r = brush as f32 + 0.5;
        let r2 = r * r;
        let mut dead: Vec<(f32, f32)> = Vec::new();
        for c in &mut self.creatures {
            if c.hp <= 0.0 || c.infected || c.traits.immune_plague() {
                continue;
            }
            let dx = c.x - px;
            let dy = c.y - py;
            if dx * dx + dy * dy <= r2 {
                c.infected = true;
                if c.kind.is_person() && self.rng.chance(0.3) {
                    dead.push((c.x, c.y));
                }
            }
        }
        let mut raised = 0;
        for (x, y) in dead {
            if self.creatures.len() + 4 >= MAX_CREATURES || raised >= 6 {
                break;
            }
            if self
                .add_creature(CreatureKind::Zombie, x, y, 0, NO_CITY, Role::Civilian, 0.0)
                .is_some()
            {
                raised += 1;
            }
        }
        for _ in 0..22 {
            let ang = self.rng.f32() * std::f32::consts::TAU;
            let rad = self.rng.f32().sqrt() * r;
            let vx = self.rng.range_f32(-0.4, 0.4);
            let vy = self.rng.range_f32(-1.2, -0.2);
            let color = [0xB687F5, 0x8CD06A, 0x6D3A92][self.rng.index(3)];
            self.emit(px + ang.cos() * rad, py + ang.sin() * rad, vx, vy, 0.8, 0.4, 0.4, color, -0.2);
        }
        self.add_text(px, py - 0.8, "ZOMBIES!", 0x8CD06A);
        self.log.push(LogEntry {
            text: String::from("THE DEAD WALK THE LAND!"),
            color: LOG_BAD,
        });
    }

    fn p_madness(&mut self, px: f32, py: f32, brush: i32) {
        let r = brush as f32 + 0.25;
        let n = self.trait_circle(px, py, r, TraitKind::Madness, true);
        for _ in 0..(20 + brush as u32 * 2) {
            let ang = self.rng.f32() * std::f32::consts::TAU;
            let rad = self.rng.f32().sqrt() * r;
            let vx = self.rng.range_f32(-0.5, 0.5);
            let vy = self.rng.range_f32(-1.2, -0.2);
            let color = [0xB687F5, 0x8C5BC9, 0xE08AF0][self.rng.index(3)];
            self.emit(px + ang.cos() * rad, py + ang.sin() * rad, vx, vy, 0.8, 0.34, 0.34, color, -0.2);
        }
        self.add_text(px, py - 0.8, "MADNESS!", 0xB687F5);
        if n > 0 {
            self.log.push(LogEntry {
                text: String::from("MADNESS TAKES THE LAND!"),
                color: LOG_BAD,
            });
        }
    }

    fn p_curse(&mut self, px: f32, py: f32, brush: i32) {
        let r = brush as f32 + 0.25;
        let _ = self.trait_circle(px, py, r, TraitKind::Blessed, false);
        let n = self.trait_circle(px, py, r, TraitKind::Cursed, true);
        for _ in 0..(18 + brush as u32 * 2) {
            let ang = self.rng.f32() * std::f32::consts::TAU;
            let rad = self.rng.f32().sqrt() * r;
            let vx = self.rng.range_f32(-0.3, 0.3);
            let vy = self.rng.range_f32(-1.0, -0.2);
            let color = [0x6D3A92, 0x3B2358, 0x9C5BC9][self.rng.index(3)];
            self.emit(px + ang.cos() * rad, py + ang.sin() * rad, vx, vy, 0.9, 0.36, 0.36, color, -0.2);
        }
        self.add_text(px, py - 0.8, "CURSED!", 0x9C5BC9);
        if n > 0 {
            self.log.push(LogEntry {
                text: String::from("A CURSE FALLS ON THE LAND!"),
                color: LOG_BAD,
            });
        }
    }

    fn p_divine_light(&mut self, px: f32, py: f32, brush: i32) {
        let r = brush as f32 + 0.5;
        let r2 = r * r;
        for c in &mut self.creatures {
            if c.hp <= 0.0 {
                continue;
            }
            let dx = c.x - px;
            let dy = c.y - py;
            if dx * dx + dy * dy <= r2 {
                c.hp = c.max_hp;
                c.infected = false;
                c.burning = 0.0;
                c.bleeding = 0.0;
                c.poisoned = 0.0;
                c.stunned = 0.0;
                c.blessed = c.blessed.max(10.0);
            }
        }
        let _ = self.trait_circle(px, py, r, TraitKind::Cursed, false);
        let _ = self.trait_circle(px, py, r, TraitKind::Madness, false);
        let gaia = self.laws.get(Law::GaiaCovenant);
        if !gaia {
            circle_cells(px, py, r, |i, _x, _y, _d| {
                self.fire[i] = 0;
                match self.terrain[i] {
                    Terrain::Ash | Terrain::Corrupted => {
                        self.set_terrain_raw(i, Terrain::Grass);
                        self.plant_species_at(i, 1, 0.3);
                    }
                    Terrain::Lava => {
                        if self.rng.chance(0.5) {
                            self.set_terrain_raw(i, Terrain::Ash);
                        }
                    }
                    Terrain::Sand => {
                        if self.structure[i] == Structure::None && self.rng.chance(0.2) {
                            self.set_terrain_raw(i, Terrain::Grass);
                        }
                    }
                    Terrain::Grass => {
                        if self.structure[i] == Structure::None && self.rng.chance(0.15) {
                            self.set_terrain_raw(i, Terrain::Forest);
                            self.plant_tree_at(i, 0.85);
                        }
                    }
                    _ => {}
                }
            });
        }
        for _ in 0..(30 + brush as u32 * 3) {
            let ang = self.rng.f32() * std::f32::consts::TAU;
            let rad = self.rng.f32().sqrt() * r;
            let vx = self.rng.range_f32(-0.3, 0.3);
            let vy = self.rng.range_f32(-1.6, -0.4);
            let color = [0xFFFFFF, 0xFFF3C4, 0xFFE88A][self.rng.index(3)];
            self.emit(px + ang.cos() * rad, py + ang.sin() * rad, vx, vy, 0.9, 0.36, 0.36, color, -0.3);
        }
        self.add_text(px, py - 0.8, "DIVINE LIGHT!", 0xFFF3C4);
        self.log.push(LogEntry {
            text: String::from("DIVINE LIGHT HEALS THE LAND!"),
            color: LOG_GOOD,
        });
    }

    fn p_blood_rain(&mut self, px: f32, py: f32, brush: i32) {
        let r = brush as f32 + 0.5;
        let r2 = r * r;
        for c in &mut self.creatures {
            if c.hp <= 0.0 {
                continue;
            }
            let dx = c.x - px;
            let dy = c.y - py;
            if dx * dx + dy * dy <= r2 {
                c.hp = (c.hp + 14.0).min(c.max_hp);
                c.infected = false;
            }
        }
        for _ in 0..(44 + brush as u32 * 4) {
            let ang = self.rng.f32() * std::f32::consts::TAU;
            let rad = self.rng.f32().sqrt() * r;
            let x = px + ang.cos() * rad;
            let y = py - (self.rng.f32() * r * 1.1 + 0.2) + ang.sin() * rad * 0.3;
            let vy = 8.0 + self.rng.f32() * 3.0;
            let vx = self.rng.range_f32(-0.3, 0.3);
            let color = [0xE05D5D, 0xB03A3A, 0xF08A8A][self.rng.index(3)];
            self.emit(x, y, vx, vy, 0.8, 0.18, 0.5, color, 0.0);
        }
        self.add_text(px, py - 0.8, "BLOOD RAIN!", 0xE05D5D);
    }

    fn p_clone_rain(&mut self, px: f32, py: f32, brush: i32) {
        let r = brush as f32 + 0.6;
        let r2 = r * r;
        let mut picks: Vec<(CreatureKind, f32, f32, TraitMask)> = Vec::new();
        for c in &self.creatures {
            if c.hp <= 0.0 || picks.len() >= 6 {
                continue;
            }
            let dx = c.x - px;
            let dy = c.y - py;
            if dx * dx + dy * dy <= r2 {
                picks.push((c.kind, c.x, c.y, c.traits));
            }
        }
        let mut made = 0;
        for (kind, x, y, traits) in picks {
            if self.creatures.len() + 6 >= MAX_CREATURES {
                break;
            }
            let ox = x + self.rng.range_f32(-1.5, 1.5);
            let oy = y + self.rng.range_f32(-1.5, 1.5);
            if let Some(ci) = self.add_creature(kind, ox, oy, 0, NO_CITY, Role::Civilian, 0.0) {
                self.set_traits(ci, traits);
                made += 1;
            }
        }
        for _ in 0..20 {
            let ang = self.rng.f32() * std::f32::consts::TAU;
            let rad = self.rng.f32().sqrt() * r;
            let vx = self.rng.range_f32(-0.4, 0.4);
            let vy = self.rng.range_f32(-1.4, -0.3);
            let color = [0x74D2E6, 0xE08AF0, 0xFFFFFF][self.rng.index(3)];
            self.emit(px + ang.cos() * rad, py + ang.sin() * rad, vx, vy, 0.8, 0.34, 0.34, color, -0.2);
        }
        self.add_text(px, py - 0.8, "CLONE RAIN!", 0x74D2E6);
        if made > 0 {
            self.log.push(LogEntry {
                text: String::from("CLONES FALL FROM THE SKY!"),
                color: LOG_INFO,
            });
        }
    }

    fn p_dispel(&mut self, px: f32, py: f32, brush: i32) {
        let r = brush as f32 + 0.25;
        for c in &mut self.creatures {
            if c.hp <= 0.0 {
                continue;
            }
            let dx = c.x - px;
            let dy = c.y - py;
            if dx * dx + dy * dy <= r * r {
                c.burning = 0.0;
                c.bleeding = 0.0;
                c.poisoned = 0.0;
                c.stunned = 0.0;
                c.blessed = 0.0;
                c.infected = false;
            }
        }
        let _ = self.trait_circle(px, py, r, TraitKind::Madness, false);
        let _ = self.trait_circle(px, py, r, TraitKind::Cursed, false);
        let _ = self.trait_circle(px, py, r, TraitKind::Blessed, false);
        for _ in 0..(26 + brush as u32 * 2) {
            let ang = self.rng.f32() * std::f32::consts::TAU;
            let rad = self.rng.f32().sqrt() * r;
            let vx = self.rng.range_f32(-0.6, 0.6);
            let vy = self.rng.range_f32(-1.6, -0.4);
            let color = [0x74D2E6, 0xC7F0FF, 0xFFFFFF][self.rng.index(3)];
            self.emit(px + ang.cos() * rad, py + ang.sin() * rad, vx, vy, 0.7, 0.3, 0.3, color, -0.2);
        }
        self.add_text(px, py - 0.8, "DISPEL!", 0x74D2E6);
    }

    fn p_infinity_coin(&mut self, px: f32, py: f32) {
        let mut erased = 0u32;
        for c in &mut self.creatures {
            if c.hp > 0.0 && !c.favorite && self.rng.chance(0.5) {
                c.hp = 0.0;
                erased += 1;
            }
        }
        for _ in 0..40 {
            let ang = self.rng.f32() * std::f32::consts::TAU;
            let rad = self.rng.f32().sqrt() * 5.0;
            let vx = self.rng.range_f32(-0.5, 0.5);
            let vy = self.rng.range_f32(-1.5, -0.3);
            self.emit(px + ang.cos() * rad, py + ang.sin() * rad, vx, vy, 1.0, 0.4, 0.4, 0xF2C14E, -0.2);
        }
        self.shake = 1.0;
        self.add_text(px, py - 1.0, "HALF GONE", 0xF2C14E);
        if erased > 0 {
            self.log.push(LogEntry {
                text: String::from("THE INFINITY COIN ERASES HALF OF ALL LIFE!"),
                color: LOG_BAD,
            });
        }
    }

    fn p_living_plants(&mut self, px: f32, py: f32, brush: i32) {
        let r = brush as f32 + 0.5;
        let mut cells: Vec<usize> = Vec::new();
        circle_cells(px, py, r, |i, _x, _y, _d| {
            // Celestial trees cannot come to life.
            let code = self.trees[i];
            if code != 0 && (code & 0x3F) != 13 && (code & 0x3F) != TREE_DEAD {
                cells.push(i);
            }
        });
        let mut spawned = 0;
        for i in cells {
            if spawned >= 8 || self.creatures.len() + 4 >= MAX_CREATURES {
                break;
            }
            if !self.rng.chance(0.45) {
                continue;
            }
            let x = (i % world_w()) as f32 + 0.5;
            let y = (i / world_w()) as f32 + 0.5;
            if self
                .add_creature(CreatureKind::LivingPlant, x, y, 0, NO_CITY, Role::Civilian, 0.0)
                .is_some()
            {
                self.trees[i] = 0;
                self.tree_grow[i] = 0;
                spawned += 1;
            }
        }
        for _ in 0..24 {
            let ang = self.rng.f32() * std::f32::consts::TAU;
            let rad = self.rng.f32().sqrt() * r;
            let vx = self.rng.range_f32(-0.3, 0.3);
            let vy = self.rng.range_f32(-1.4, -0.2);
            let color = [0x7BC660, 0x4D9B52, 0x9BD46B][self.rng.index(3)];
            self.emit(px + ang.cos() * rad, py + ang.sin() * rad, vx, vy, 0.9, 0.36, 0.36, color, -0.2);
        }
        self.add_text(px, py - 0.8, "LIVING PLANTS!", 0x7BC660);
        if spawned > 0 {
            self.log.push(LogEntry {
                text: String::from("THE PLANTS COME ALIVE!"),
                color: LOG_BAD,
            });
        }
    }

    fn p_living_houses(&mut self, px: f32, py: f32, brush: i32) {
        let r = brush as f32 + 0.5;
        let mut cells: Vec<usize> = Vec::new();
        circle_cells(px, py, r, |i, _x, _y, _d| {
            if matches!(
                self.structure[i],
                Structure::House
                    | Structure::Farm
                    | Structure::Bonfire
                    | Structure::Well
                    | Structure::Temple
                    | Structure::Library
                    | Structure::Barracks
                    | Structure::Watchtower
                    | Structure::Market
                    | Structure::Mine
                    | Structure::Dock
                    | Structure::Windmill
                    | Structure::Statue
                    | Structure::School
                    | Structure::Tent
                    | Structure::TrainingDummy
                    | Structure::Stockpile
                    | Structure::FireproofStockpile
                    | Structure::AcidproofStockpile
                    | Structure::Abandoned
            ) {
                cells.push(i);
            }
        });
        let mut spawned = 0;
        for i in cells {
            if spawned >= 6 || self.creatures.len() + 4 >= MAX_CREATURES {
                break;
            }
            let x = (i % world_w()) as f32 + 0.5;
            let y = (i / world_w()) as f32 + 0.5;
            if self
                .add_creature(CreatureKind::LivingHouse, x, y, 0, NO_CITY, Role::Civilian, 0.0)
                .is_some()
            {
                self.structure[i] = Structure::None;
                spawned += 1;
            }
        }
        for _ in 0..24 {
            let ang = self.rng.f32() * std::f32::consts::TAU;
            let rad = self.rng.f32().sqrt() * r;
            let vx = self.rng.range_f32(-0.3, 0.3);
            let vy = self.rng.range_f32(-1.4, -0.2);
            let color = [0xC9B081, 0x8C99A6, 0xEAD9B5][self.rng.index(3)];
            self.emit(px + ang.cos() * rad, py + ang.sin() * rad, vx, vy, 0.9, 0.36, 0.36, color, -0.2);
        }
        self.add_text(px, py - 0.8, "LIVING HOUSES!", 0xC9B081);
        if spawned > 0 {
            self.log.push(LogEntry {
                text: String::from("THE HOUSES COME ALIVE!"),
                color: LOG_BAD,
            });
        }
    }

    fn xp_need(level: u8) -> f32 {
        30.0 + level as f32 * 25.0
    }

    fn apply_other_tool(&mut self, tool: Tool, px: f32, py: f32, brush: i32) {
        let r = brush as f32 + 0.5;
        let r2 = r * r;
        match tool {
            Tool::Peace => {
                let _ = self.trait_circle(px, py, r, TraitKind::Madness, false);
                let _ = self.trait_circle(px, py, r, TraitKind::Bloodlust, false);
                let mut n = 0;
                for c in &mut self.creatures {
                    if c.hp <= 0.0 {
                        continue;
                    }
                    let dx = c.x - px;
                    let dy = c.y - py;
                    if dx * dx + dy * dy <= r2 {
                        c.hp = (c.hp + 8.0).min(c.max_hp);
                        c.infected = false;
                        c.burning = 0.0;
                        c.poisoned = 0.0;
                        c.bleeding = 0.0;
                        c.stunned = 0.0;
                        c.blessed = c.blessed.max(10.0);
                        n += 1;
                    }
                }
                for _ in 0..(24 + brush as u32 * 3) {
                    let ang = self.rng.f32() * std::f32::consts::TAU;
                    let rad = self.rng.f32().sqrt() * r;
                    let vx = self.rng.range_f32(-0.3, 0.3);
                    let vy = self.rng.range_f32(-1.4, -0.3);
                    let color = [0xFFFFFF, 0xC7F0FF, 0xFFF3C4][self.rng.index(3)];
                    self.emit(px + ang.cos() * rad, py + ang.sin() * rad, vx, vy, 0.9, 0.36, 0.36, color, -0.3);
                }
                self.add_text(px, py - 0.8, "PEACE!", 0xFFFFFF);
                if n > 0 {
                    self.log.push(LogEntry {
                        text: String::from("PEACE SPREADS OVER THE LAND!"),
                        color: LOG_GOOD,
                    });
                }
                let _ = self.trait_circle(px, py, r, TraitKind::Energized, false);
            }
            Tool::War => {
                let n = self.trait_circle(px, py, r, TraitKind::Madness, true);
                if let Some((a, b)) = self.nearest_two_kingdoms(px, py, r + 6.0) {
                    if self.laws.get(Law::Diplomacy) {
                        self.start_war(a, b);
                    }
                }
                for _ in 0..(24 + brush as u32 * 3) {
                    let ang = self.rng.f32() * std::f32::consts::TAU;
                    let rad = self.rng.f32().sqrt() * r;
                    let vx = self.rng.range_f32(-0.4, 0.4);
                    let vy = self.rng.range_f32(-1.4, -0.3);
                    let color = [0xFF5A5A, 0xE05D5D, 0xFF9A6A][self.rng.index(3)];
                    self.emit(px + ang.cos() * rad, py + ang.sin() * rad, vx, vy, 0.9, 0.34, 0.34, color, -0.3);
                }
                self.add_text(px, py - 0.8, "WAR!", 0xFF5A5A);
                if n > 0 {
                    self.log.push(LogEntry {
                        text: String::from("WAR FEVER SPREADS!"),
                        color: LOG_WAR,
                    });
                }
            }
            Tool::Unity => {
                let _ = self.trait_circle(px, py, r, TraitKind::Madness, false);
                let _ = self.trait_circle(px, py, r, TraitKind::Bloodlust, false);
                let _ = self.trait_circle(px, py, r, TraitKind::Cursed, false);
                if self.laws.get(Law::Diplomacy) {
                    if let Some((a, b)) = self.nearest_two_kingdoms(px, py, r + 8.0) {
                        if !Self::is_at_war(&self.wars, a, b) {
                            self.form_alliance(a, b);
                        }
                    }
                }
                let mut n = 0;
                for c in &mut self.creatures {
                    if c.hp <= 0.0 {
                        continue;
                    }
                    let dx = c.x - px;
                    let dy = c.y - py;
                    if dx * dx + dy * dy <= r2 {
                        c.blessed = c.blessed.max(14.0);
                        n += 1;
                    }
                }
                for _ in 0..(24 + brush as u32 * 3) {
                    let ang = self.rng.f32() * std::f32::consts::TAU;
                    let rad = self.rng.f32().sqrt() * r;
                    let vx = self.rng.range_f32(-0.3, 0.3);
                    let vy = self.rng.range_f32(-1.5, -0.3);
                    let color = [0xFFE88A, 0x8FE08F, 0xFFFFFF][self.rng.index(3)];
                    self.emit(px + ang.cos() * rad, py + ang.sin() * rad, vx, vy, 0.9, 0.36, 0.36, color, -0.3);
                }
                self.add_text(px, py - 0.8, "UNITY!", 0x8FE08F);
                if n > 0 {
                    self.log.push(LogEntry {
                        text: String::from("UNITY AND HARMONY GROW!"),
                        color: LOG_GOOD,
                    });
                }
            }
            Tool::Inspire => {
                let _ = self.trait_circle(px, py, r, TraitKind::Energized, true);
                let mut n = 0;
                for c in &mut self.creatures {
                    if c.hp <= 0.0 || !c.kind.is_person() {
                        continue;
                    }
                    let dx = c.x - px;
                    let dy = c.y - py;
                    if dx * dx + dy * dy <= r2 {
                        c.xp += 45.0;
                        c.blessed = c.blessed.max(8.0);
                        while c.level < 30 && c.xp >= Self::xp_need(c.level) {
                            c.xp -= Self::xp_need(c.level);
                            c.level += 1;
                            c.max_hp *= 1.08;
                            c.hp = (c.hp + 10.0).min(c.max_hp);
                        }
                        n += 1;
                    }
                }
                for _ in 0..(24 + brush as u32 * 3) {
                    let ang = self.rng.f32() * std::f32::consts::TAU;
                    let rad = self.rng.f32().sqrt() * r;
                    let vx = self.rng.range_f32(-0.3, 0.3);
                    let vy = self.rng.range_f32(-1.5, -0.3);
                    let color = [0xF2C14E, 0xFFE88A, 0xFFFFFF][self.rng.index(3)];
                    self.emit(px + ang.cos() * rad, py + ang.sin() * rad, vx, vy, 0.9, 0.34, 0.34, color, -0.3);
                }
                self.add_text(px, py - 0.8, "INSPIRED!", 0xF2C14E);
                if n > 0 {
                    self.log.push(LogEntry {
                        text: String::from("THE PEOPLE ARE INSPIRED!"),
                        color: LOG_GOOD,
                    });
                }
            }
            Tool::Crown => {
                let k = self.nearest_kingdom(px, py, r + 10.0);
                let Some(k) = k else {
                    self.log.push(LogEntry {
                        text: String::from("NO KINGDOM NEARBY TO CROWN"),
                        color: LOG_INFO,
                    });
                    return;
                };
                let old = self.kingdoms[k as usize].king;
                let alive_old = old != 0
                    && self
                        .creatures
                        .iter()
                        .any(|c| c.id == old && c.hp > 0.0 && c.kingdom == k);
                if !alive_old {
                    self.crown_king(k);
                }
                let king_id = self.kingdoms[k as usize].king;
                let crowned = self.creatures.iter_mut().find(|c| c.id == king_id).map(|c| {
                    c.hp = c.max_hp;
                    c.blessed = c.blessed.max(20.0);
                    (c.x, c.y, c.name.clone())
                });
                if let Some((kx, ky, cname)) = crowned {
                    let kname = self.kingdoms[k as usize].name.clone();
                    self.add_text(kx, ky - 0.8, "LONG LIVE THE KING!", 0xF2C14E);
                    self.log.push(LogEntry {
                        text: format!("{} RULES {}", cname, kname),
                        color: LOG_GOLD,
                    });
                }
                for _ in 0..30 {
                    let ang = self.rng.f32() * std::f32::consts::TAU;
                    let rad = self.rng.f32().sqrt() * (r + 2.0);
                    let vx = self.rng.range_f32(-0.3, 0.3);
                    let vy = self.rng.range_f32(-1.6, -0.4);
                    let color = [0xF2C14E, 0xFFE88A, 0xFFFFFF][self.rng.index(3)];
                    self.emit(px + ang.cos() * rad, py + ang.sin() * rad, vx, vy, 0.9, 0.36, 0.36, color, -0.3);
                }
            }
            Tool::Coffee => {
                let _ = self.trait_circle(px, py, r, TraitKind::Energized, true);
                let mut n = 0;
                for c in &mut self.creatures {
                    if c.hp <= 0.0 {
                        continue;
                    }
                    let dx = c.x - px;
                    let dy = c.y - py;
                    if dx * dx + dy * dy <= r2 {
                        c.stunned = 0.0;
                        c.hp = (c.hp + 4.0).min(c.max_hp);
                        n += 1;
                    }
                }
                for _ in 0..(20 + brush as u32 * 2) {
                    let ang = self.rng.f32() * std::f32::consts::TAU;
                    let rad = self.rng.f32().sqrt() * r;
                    let vx = self.rng.range_f32(-0.3, 0.3);
                    let vy = self.rng.range_f32(-1.4, -0.3);
                    let color = [0x8A5A32, 0xC9935B, 0xEAD9B5][self.rng.index(3)];
                    self.emit(px + ang.cos() * rad, py + ang.sin() * rad, vx, vy, 0.9, 0.34, 0.34, color, -0.3);
                }
                self.add_text(px, py - 0.8, "COFFEE!", 0xC9935B);
                if n > 0 {
                    self.log.push(LogEntry {
                        text: String::from("COFFEE TIME!"),
                        color: LOG_INFO,
                    });
                }
            }
            _ => {}
        }
    }

    fn cities_in_radius(&self, px: f32, py: f32, r: f32) -> Vec<usize> {
        let r2 = r * r;
        let mut out = Vec::new();
        for (i, c) in self.cities.iter().enumerate() {
            if !c.alive {
                continue;
            }
            let dx = c.cx as f32 + 0.5 - px;
            let dy = c.cy as f32 + 0.5 - py;
            if dx * dx + dy * dy <= r2 {
                out.push(i);
            }
        }
        out
    }

    fn apply_extra_tool(&mut self, tool: Tool, px: f32, py: f32, brush: i32) {
        let b = brush as f32;
        let r = b + 0.15;
        let rr = b + 0.5;
        let rr2 = rr * rr;
        if let Some(target) = extra_biome_target(tool) {
            self.print_terrain = target;
            circle_cells(px, py, r, |i, _x, _y, _d| {
                let t = self.terrain[i];
                if t != target && !t.is_water() {
                    self.set_terrain_raw(i, target);
                    self.fire[i] = 0;
                    self.lava_ttl[i] = 0;
                    self.plant_tree_at(i, 0.75);
                }
            });
            return;
        }
        match tool {
            Tool::Axe => circle_cells(px, py, r, |i, x, y, _d| {
                if self.trees[i] != 0 {
                    let sp = self.trees[i] & 0x3F;
                    self.trees[i] = 0;
                    self.tree_grow[i] = 0;
                    self.harvest_tree(i, sp);
                    for k in 0..3 {
                        let vx = ((k as f32) - 1.0) * 0.6 + self.rng.range_f32(-0.2, 0.2);
                        let col = if k == 0 { 0x8A5A32 } else { 0x5AA34A };
                        self.emit(
                            x as f32 + 0.5,
                            y as f32 + 0.4,
                            vx,
                            -0.8 - k as f32 * 0.3,
                            0.5 + k as f32 * 0.1,
                            0.3,
                            0.3,
                            col,
                            1.5,
                        );
                    }
                }
            }),
            Tool::Sickle => circle_cells(px, py, r, |i, _x, _y, _d| {
                if self.structure[i] == Structure::Bush {
                    self.structure[i] = Structure::None;
                }
                if self.fire[i] > 0 && self.terrain[i] != Terrain::Lava {
                    self.fire[i] = 0;
                }
            }),
            Tool::Bucket => circle_cells(px, py, r, |i, _x, _y, _d| {
                let nt = match self.terrain[i] {
                    Terrain::DeepWater => Some(Terrain::Water),
                    Terrain::Water => Some(Terrain::Shallow),
                    Terrain::Shallow => Some(Terrain::Sand),
                    Terrain::Lava => Some(Terrain::Ash),
                    _ => None,
                };
                if let Some(nt) = nt {
                    self.set_terrain_raw(i, nt);
                    self.fire[i] = 0;
                    self.lava_ttl[i] = 0;
                }
            }),
            Tool::Spade => circle_cells(px, py, r, |i, _x, _y, _d| {
                let t = self.terrain[i];
                if t.is_biome() || t == Terrain::Forest {
                    self.set_terrain_raw(i, Terrain::Grass);
                }
            }),
            Tool::Demolish => circle_cells(px, py, r, |i, _x, _y, _d| {
                let s = self.structure[i];
                if s == Structure::None || s == Structure::TownHall {
                    return;
                }
                if let Some(ai) = s.amenity_index() {
                    let g = self.city_grid[i];
                    if g != 0 && (g as usize) <= self.cities.len() {
                        let c = &mut self.cities[g as usize - 1];
                        if c.amenities[ai] > 0 {
                            c.amenities[ai] -= 1;
                        }
                    }
                }
                self.structure[i] = Structure::None;
                self.tier[i] = 0;
                self.site_target[i] = 0;
                self.site_progress[i] = 0;
                self.decay[i] = 0;
            }),
            Tool::PrintHeart
            | Tool::PrintStar
            | Tool::PrintSkull
            | Tool::PrintHex
            | Tool::PrintDiamond
            | Tool::PrintYinYang
            | Tool::PrintSquares
            | Tool::PrintIsland
            | Tool::PrintAlien
            | Tool::PrintCrater
            | Tool::PrintLabyrinth
            | Tool::PrintSpiral
            | Tool::PrintStarFort
            | Tool::PrintCode => {
                let k = b.clamp(2.0, 6.0);
                let target = self.print_terrain;
                let cx = px.floor() as i32;
                let cy = py.floor() as i32;
                let lim = (k + 1.0).ceil() as i32;
                for dy in -lim..=lim {
                    for dx in -lim..=lim {
                        if !print_shape(tool, dx as f32, dy as f32, k) {
                            continue;
                        }
                        let x = cx + dx;
                        let y = cy + dy;
                        if !in_bounds(x, y) {
                            continue;
                        }
                        let i = y as usize * world_w() + x as usize;
                        let t = self.terrain[i];
                        if target.is_water() || !t.is_water() {
                            self.set_terrain_raw(i, target);
                        }
                    }
                }
                self.add_text(px, py - k * 0.6, tool.label(), 0xF2C14E);
            }
            Tool::Wall
            | Tool::EvilWall
            | Tool::AncientWall
            | Tool::WoodedWall
            | Tool::GreenWall
            | Tool::IronWall
            | Tool::LightWall => {
                let s = if tool == Tool::EvilWall {
                    Structure::EvilWall
                } else {
                    Structure::Wall
                };
                let rw = (b * 0.7).max(0.8);
                circle_cells(px, py, rw, |i, _x, _y, _d| {
                    if self.terrain[i].is_buildable() && self.structure[i] == Structure::None {
                        self.structure[i] = s;
                    }
                });
            }
            Tool::Heat => {
                circle_cells(px, py, r, |i, _x, _y, _d| {
                    let nt = match self.terrain[i] {
                        Terrain::Snow | Terrain::Permafrost => Some(Terrain::Grass),
                        Terrain::Swamp => Some(Terrain::Savanna),
                        Terrain::Shallow => Some(Terrain::Sand),
                        _ => None,
                    };
                    if let Some(nt) = nt {
                        self.set_terrain_raw(i, nt);
                        self.fire[i] = 0;
                    }
                });
                for _ in 0..12 {
                    let x = px + self.rng.range_f32(-r, r);
                    let y = py + self.rng.range_f32(-r, r);
                    self.emit(x, y, 0.0, -0.8, 0.7, 0.3, 0.3, 0xFF9A3E, -0.2);
                }
            }
            Tool::Cold => {
                circle_cells(px, py, r, |i, _x, _y, d| {
                    let t = self.terrain[i];
                    let nt = match t {
                        Terrain::Grass
                        | Terrain::Forest
                        | Terrain::Savanna
                        | Terrain::Jungle
                        | Terrain::Flower
                        | Terrain::Clover
                        | Terrain::Maple
                        | Terrain::Birch
                        | Terrain::Lemon
                        | Terrain::Garlic
                        | Terrain::Candy
                            if d <= b * 0.8 =>
                        {
                            Some(Terrain::Snow)
                        }
                        Terrain::Swamp | Terrain::Mushroom | Terrain::Wasteland => {
                            Some(Terrain::Permafrost)
                        }
                        Terrain::Shallow | Terrain::Water => Some(Terrain::Shallow),
                        _ => None,
                    };
                    if let Some(nt) = nt {
                        self.set_terrain_raw(i, nt);
                        self.fire[i] = 0;
                    }
                });
                for _ in 0..14 {
                    let x = px + self.rng.range_f32(-r, r);
                    let y = py + self.rng.range_f32(-r, r);
                    self.emit_burst(x, y, (-0.2, 0.2), (0.4, 0.4), 0.9, 0.2, 0.2, 0xE8F4FF, -0.1);
                }
            }
            Tool::Pickaxe => circle_cells(px, py, r, |i, _x, _y, _d| {
                self.ore[i] = 0;
                let nt = match self.terrain[i] {
                    Terrain::Mountain => Some(Terrain::Hills),
                    Terrain::Hills | Terrain::Snow => Some(Terrain::Grass),
                    _ => None,
                };
                if let Some(nt) = nt {
                    self.set_terrain_raw(i, nt);
                }
            }),
            Tool::Finger => circle_cells(px, py, (b * 0.5).max(0.8), |i, _x, _y, _d| {
                let nt = match self.terrain[i] {
                    Terrain::DeepWater => Some(Terrain::Water),
                    Terrain::Water => Some(Terrain::Shallow),
                    Terrain::Shallow => Some(Terrain::Sand),
                    Terrain::Sand | Terrain::Grass | Terrain::Forest => Some(Terrain::Hills),
                    _ => None,
                };
                if let Some(nt) = nt {
                    self.set_terrain_raw(i, nt);
                    self.fire[i] = 0;
                }
            }),
            Tool::Vortex => {
                self.p_push(px, py, brush, false);
                for _ in 0..(20 + brush as u32 * 2) {
                    let ang = self.rng.f32() * std::f32::consts::TAU;
                    let rad = self.rng.f32().sqrt() * r;
                    let vx = -ang.sin() * 1.1;
                    let vy = ang.cos() * 1.1 - 0.3;
                    self.emit(px + ang.cos() * rad, py + ang.sin() * rad, vx, vy, 0.8, 0.3, 0.3, 0x9FD8E8, 0.0);
                }
                self.add_text(px, py - 0.8, "VORTEX!", 0x9FD8E8);
            }
            Tool::Paint => {
                let target = self.print_terrain;
                circle_cells(px, py, r, |i, _x, _y, _d| {
                    if !self.terrain[i].is_water() && self.terrain[i] != target {
                        self.set_terrain_raw(i, target);
                        self.fire[i] = 0;
                        self.lava_ttl[i] = 0;
                    }
                });
            }
            Tool::BorderBrush => {
                let mut best: Option<(u16, usize, f32)> = None;
                for (ci, c) in self.cities.iter().enumerate() {
                    if !c.alive {
                        continue;
                    }
                    let dx = c.cx as f32 + 0.5 - px;
                    let dy = c.cy as f32 + 0.5 - py;
                    let d2 = dx * dx + dy * dy;
                    if !self.kingdoms.get(c.kingdom as usize).map_or(false, |k| k.alive) {
                        continue;
                    }
                    if best.map_or(true, |b| d2 < b.2) {
                        best = Some((c.kingdom, ci, d2));
                    }
                }
                if let Some((k, ci, _)) = best {
                    circle_cells(px, py, r, |i, _x, _y, _d| {
                        if self.terrain[i].is_buildable()
                            && self.fire[i] == 0
                            && self.city_grid[i] == 0
                        {
                            self.owner[i] = k;
                            self.city_grid[i] = (ci + 1) as u16;
                        }
                    });
                }
            }
            Tool::Acid => {
                circle_cells(px, py, r, |i, _x, _y, _d| {
                    self.trees[i] = 0;
                    self.tree_grow[i] = 0;
                    if self.structure[i] == Structure::Bush {
                        self.structure[i] = Structure::None;
                    }
                    if matches!(
                        self.terrain[i],
                        Terrain::Grass | Terrain::Forest | Terrain::Flower | Terrain::Clover
                    ) {
                        self.set_terrain_raw(i, Terrain::Wasteland);
                    }
                });
                for c in &mut self.creatures {
                    if c.hp <= 0.0 {
                        continue;
                    }
                    let dx = c.x - px;
                    let dy = c.y - py;
                    if dx * dx + dy * dy <= rr2 {
                        c.hp -= 6.0;
                        if !c.traits.immune_poison() {
                            c.poisoned = c.poisoned.max(4.0);
                        }
                    }
                }
                for _ in 0..(18 + brush as u32 * 2) {
                    let ang = self.rng.f32() * std::f32::consts::TAU;
                    let rad = self.rng.f32().sqrt() * r;
                    let vx = self.rng.range_f32(-0.3, 0.3);
                    let vy = self.rng.range_f32(-1.2, -0.2);
                    self.emit(px + ang.cos() * rad, py + ang.sin() * rad, vx, vy, 0.8, 0.3, 0.3, 0x9BE06A, -0.2);
                }
                self.add_text(px, py - 0.8, "ACID!", 0x9BE06A);
            }
            Tool::AcidGeyser => {
                self.p_geyser(px, py, brush, false);
                for c in &mut self.creatures {
                    if c.hp <= 0.0 {
                        continue;
                    }
                    let dx = c.x - px;
                    let dy = c.y - py;
                    if dx * dx + dy * dy <= rr2 {
                        c.hp -= 4.0;
                        if !c.traits.immune_poison() {
                            c.poisoned = c.poisoned.max(4.0);
                        }
                    }
                }
                for _ in 0..18 {
                    let ang = self.rng.f32() * std::f32::consts::TAU;
                    let rad = self.rng.f32().sqrt() * r;
                    let vx = self.rng.range_f32(-0.3, 0.3);
                    let vy = self.rng.range_f32(-1.8, -0.5);
                    self.emit(px + ang.cos() * rad, py + ang.sin() * rad, vx, vy, 0.9, 0.3, 0.3, 0x9BE06A, -0.2);
                }
                self.add_text(px, py - 0.8, "ACID GEYSER!", 0x9BE06A);
            }
            Tool::CloudOfLife => {
                for c in &mut self.creatures {
                    if c.hp <= 0.0 {
                        continue;
                    }
                    let dx = c.x - px;
                    let dy = c.y - py;
                    if dx * dx + dy * dy <= rr2 {
                        c.hp = (c.hp + 4.0).min(c.max_hp);
                        c.blessed = c.blessed.max(6.0);
                    }
                }
                for _ in 0..18 {
                    let ang = self.rng.f32() * std::f32::consts::TAU;
                    let rad = self.rng.f32().sqrt() * r;
                    let col = if self.rng.chance(0.5) { 0xDDF6E2 } else { 0xC4ECCD };
                    // Cloud puffs drift from left to right.
                    self.emit(px + ang.cos() * rad, py + ang.sin() * rad, 1.2, -0.4, 1.6, 1.4, 0.7, col, 0.0);
                }
                self.spawn_cloud(CloudKind::Life, px, py, brush);
                self.add_text(px, py - 0.8, "CLOUD OF LIFE", 0x8FE08F);
            }
            Tool::Flick => {
                self.p_push(px, py, brush, true);
                for c in &mut self.creatures {
                    if c.hp <= 0.0 {
                        continue;
                    }
                    let dx = c.x - px;
                    let dy = c.y - py;
                    if dx * dx + dy * dy <= (b + 1.2) * (b + 1.2) {
                        c.hp -= 1.0;
                        c.stunned = c.stunned.max(0.6);
                    }
                }
                self.add_text(px, py - 0.8, "FLICK!", 0xF4E8D0);
            }
            Tool::ComputerChip => {
                circle_cells(px, py, r, |i, _x, _y, _d| {
                    if !self.terrain[i].is_water() && self.terrain[i] != Terrain::Crystal {
                        self.set_terrain_raw(i, Terrain::Crystal);
                        self.fire[i] = 0;
                        self.lava_ttl[i] = 0;
                    }
                });
                let _ = self.trait_circle(px, py, r, TraitKind::Energized, true);
                for _ in 0..14 {
                    let ang = self.rng.f32() * std::f32::consts::TAU;
                    let rad = self.rng.f32().sqrt() * r;
                    let col = if self.rng.chance(0.5) { 0x74D2E6 } else { 0xE8F8FF };
                    self.emit(px + ang.cos() * rad, py + ang.sin() * rad, 0.1, -0.8, 0.7, 0.3, 0.3, col, 0.0);
                }
                self.add_text(px, py - 0.8, "COMPUTER CHIP", 0x74D2E6);
            }
            Tool::Spite => {
                let _ = self.trait_circle(px, py, r, TraitKind::Cursed, true);
                let mut n = 0;
                for c in &mut self.cities {
                    if c.alive && (c.cx as f32 + 0.5 - px).abs() <= r + 6.0 && (c.cy as f32 + 0.5 - py).abs() <= r + 6.0 {
                        c.loyalty = (c.loyalty - 12.0).max(0.0);
                        n += 1;
                    }
                }
                self.add_text(px, py - 0.8, "SPITE!", 0xB687F5);
                if n > 0 {
                    self.log.push(LogEntry {
                        text: String::from("SPITE SPREADS AMONG THE CITIES"),
                        color: LOG_BAD,
                    });
                }
            }
            Tool::Friendship => {
                let _ = self.trait_circle(px, py, r, TraitKind::Cursed, false);
                let _ = self.trait_circle(px, py, r, TraitKind::Bloodlust, false);
                if self.laws.get(Law::Diplomacy) {
                    if let Some((a, b)) = self.nearest_two_kingdoms(px, py, r + 8.0) {
                        if !Self::is_at_war(&self.wars, a, b) {
                            self.form_alliance(a, b);
                        }
                    }
                }
                for c in &mut self.creatures {
                    if c.hp > 0.0 && (c.x - px).abs() <= r && (c.y - py).abs() <= r {
                        c.blessed = c.blessed.max(10.0);
                    }
                }
                self.add_text(px, py - 0.8, "FRIENDSHIP!", 0xF2C14E);
            }
            Tool::WhisperOfWar => {
                let _ = self.trait_circle(px, py, r, TraitKind::Madness, true);
                if self.laws.get(Law::Diplomacy) {
                    if let Some((a, b)) = self.nearest_two_kingdoms(px, py, r + 6.0) {
                        self.start_war(a, b);
                    }
                }
                self.add_text(px, py - 0.8, "WAR WHISPERED!", 0xFF5A5A);
            }
            Tool::Discord => {
                let _ = self.trait_circle(px, py, r, TraitKind::Madness, true);
                let mut best: Option<(usize, f32)> = None;
                for (ci, c) in self.cities.iter().enumerate() {
                    if !c.alive {
                        continue;
                    }
                    let dx = c.cx as f32 + 0.5 - px;
                    let dy = c.cy as f32 + 0.5 - py;
                    let d2 = dx * dx + dy * dy;
                    if best.map_or(true, |b| d2 < b.1) {
                        best = Some((ci, d2));
                    }
                }
                if let Some((ci, _)) = best {
                    self.cities[ci].loyalty = (self.cities[ci].loyalty - 25.0).max(0.0);
                }
                for _ in 0..18 {
                    let ang = self.rng.f32() * std::f32::consts::TAU;
                    let rad = self.rng.f32().sqrt() * r;
                    let col = if self.rng.chance(0.5) { 0xB687F5 } else { 0xE05D5D };
                    self.emit(px + ang.cos() * rad, py + ang.sin() * rad, 0.1, -1.0, 0.8, 0.3, 0.3, col, -0.2);
                }
                self.add_text(px, py - 0.8, "DISCORD!", 0xE05D5D);
            }
            Tool::IceTower
            | Tool::FlameTower
            | Tool::AngleTower
            | Tool::Beehive
            | Tool::Biomass
            | Tool::Cybercore
            | Tool::SuperPumpkin => {
                let kind = match tool {
                    Tool::IceTower => 8u8,
                    Tool::FlameTower => 9,
                    Tool::AngleTower => 10,
                    Tool::Beehive => 11,
                    Tool::Biomass => 12,
                    Tool::Cybercore => 13,
                    _ => 14,
                };
                let (sx, sy) = self.find_walkable_f32(px, py, 3).unwrap_or((px, py));
                let ti = idx(
                    (sx.floor() as usize).min(world_w() - 1),
                    (sy.floor() as usize).min(world_h() - 1),
                );
                if self.terrain[ti].is_walkable() {
                    self.relic[ti] = kind;
                    self.structure[ti] = Structure::None;
                    let color = match kind {
                        8 => 0xA8E4FF,
                        9 => 0xFF7A3E,
                        10 => 0xFFF2B0,
                        11 => 0xFFD23E,
                        12 => 0xE67EB5,
                        13 => 0x7FFFD4,
                        _ => 0xFF9A3E,
                    };
                    self.add_text(sx, sy - 0.8, RELIC_NAMES[kind as usize], color);
                    self.log.push(LogEntry {
                        text: format!("{} APPEARS", RELIC_NAMES[kind as usize]),
                        color: LOG_GOLD,
                    });
                }
            }
            Tool::LilPumpkin => {
                let n = self.spawn_species(CreatureKind::LilPumpkin, px, py, 2);
                if n > 0 {
                    self.add_text(px, py - 0.8, "LIL PUMPKIN!", 0xFF9A3E);
                    self.log.push(LogEntry {
                        text: String::from("LIL PUMPKINS APPEAR"),
                        color: LOG_BAD,
                    });
                }
            }
            Tool::Sponge => circle_cells(px, py, r, |i, _x, _y, _d| {
                self.fire[i] = 0;
                if matches!(self.structure[i], Structure::Ruin | Structure::Abandoned) {
                    self.structure[i] = Structure::None;
                    self.tier[i] = 0;
                    self.decay[i] = 0;
                }
                if self.terrain[i] == Terrain::Ash {
                    self.set_terrain_raw(i, Terrain::Grass);
                }
                // Sponge also clears burnt dead trees.
                if (self.trees[i] & 0x3F) == TREE_DEAD {
                    self.trees[i] = 0;
                    self.tree_grow[i] = 0;
                }
                if self.lava_ttl[i] > 0 && self.terrain[i] != Terrain::Lava {
                    self.lava_ttl[i] = 0;
                }
            }),
            Tool::LifeEraser => {
                circle_cells(px, py, r, |i, _x, _y, _d| {
                    self.trees[i] = 0;
                    self.tree_grow[i] = 0;
                    if self.structure[i] == Structure::Bush {
                        self.structure[i] = Structure::None;
                    }
                });
                for c in &mut self.creatures {
                    if c.hp <= 0.0 {
                        continue;
                    }
                    let dx = c.x - px;
                    let dy = c.y - py;
                    if dx * dx + dy * dy <= r * r {
                        c.hp = 0.0;
                    }
                }
                self.add_text(px, py - 0.8, "LIFE ERASED", 0xF06A5A);
            }
            Tool::OreStone
            | Tool::OreOre
            | Tool::OreSilver
            | Tool::OreMythril
            | Tool::OreAdamant
            | Tool::OreGold => {
                let kind = 1 + (tool as usize - Tool::OreStone as usize) as u8;
                circle_cells(px, py, r * 0.8, |i, _x, _y, _d| {
                    if (self.terrain[i].is_walkable() || self.terrain[i] == Terrain::Mountain)
                        && self.structure[i] == Structure::None
                    {
                        self.ore[i] = kind;
                    }
                });
                self.add_text(px, py - 0.6, ORE_NAMES[kind as usize], 0xD9E2E8);
            }
            Tool::FruitBush => circle_cells(px, py, r, |i, _x, _y, _d| {
                if self.terrain[i].is_buildable()
                    && self.structure[i] == Structure::None
                    && self.rng.chance(0.6)
                {
                    self.structure[i] = Structure::Bush;
                }
            }),
            Tool::GoldenEgg
            | Tool::EtherealHarp
            | Tool::AlienMold
            | Tool::EvilComputer
            | Tool::Monolith
            | Tool::GoldenBrain
            | Tool::CorruptedBrain => {
                let kind = match tool {
                    Tool::GoldenEgg => 1u8,
                    Tool::EtherealHarp => 2,
                    Tool::AlienMold => 3,
                    Tool::EvilComputer => 4,
                    Tool::Monolith => 5,
                    Tool::GoldenBrain => 6,
                    _ => 7,
                };
                let (sx, sy) = self.find_walkable_f32(px, py, 3).unwrap_or((px, py));
                let ti = idx(
                    (sx.floor() as usize).min(world_w() - 1),
                    (sy.floor() as usize).min(world_h() - 1),
                );
                if self.terrain[ti].is_walkable() {
                    self.relic[ti] = kind;
                    self.structure[ti] = Structure::None;
                    let color = match kind {
                        1 => 0xF2C14E,
                        2 => 0xC7F0FF,
                        3 => 0x8FE08F,
                        4 => 0xB687F5,
                        5 => 0xE8EEF0,
                        6 => 0xFFE27A,
                        _ => 0xE05D5D,
                    };
                    self.add_text(sx, sy - 0.8, RELIC_NAMES[kind as usize], color);
                    self.log.push(LogEntry {
                        text: format!("{} APPEARS", RELIC_NAMES[kind as usize]),
                        color: LOG_GOLD,
                    });
                }
            }
            Tool::RobotSanta => {
                let mut n = 0;
                for c in &mut self.creatures {
                    if c.hp <= 0.0 {
                        continue;
                    }
                    let dx = c.x - px;
                    let dy = c.y - py;
                    if dx * dx + dy * dy <= rr2 {
                        c.blessed = c.blessed.max(18.0);
                        c.hp = (c.hp + 10.0).min(c.max_hp);
                        n += 1;
                    }
                }
                for ci in self.cities_in_radius(px, py, rr + 3.0) {
                    self.cities[ci].gold += 25.0;
                }
                for _ in 0..(24 + brush as u32 * 2) {
                    let ang = self.rng.f32() * std::f32::consts::TAU;
                    let rad = self.rng.f32().sqrt() * rr;
                    let color = [0xFFFFFF, 0xE05D5D, 0x8FE08F][self.rng.index(3)];
                    self.emit_burst(
                        px + ang.cos() * rad,
                        py + ang.sin() * rad,
                        (-0.3, 0.3),
                        (-1.5, -0.3),
                        1.0,
                        0.34,
                        0.34,
                        color,
                        -0.2,
                    );
                }
                self.add_text(px, py - 0.8, "SANTA!", 0xE05D5D);
                if n > 0 {
                    self.log.push(LogEntry {
                        text: String::from("ROBOT SANTA BRINGS GIFTS!"),
                        color: LOG_GOOD,
                    });
                }
            }
            Tool::CrabBomb => {
                self.blast(px, py, 2.5, 18.0, true, 0);
                self.spawn_species(CreatureKind::Crabzilla, px, py, 1);
                self.add_text(px, py - 0.8, "CRABZILLA!", 0xE05D5D);
                self.log.push(LogEntry {
                    text: String::from("A CRAB BOMB WAKES CRABZILLA!"),
                    color: LOG_WAR,
                });
            }
            Tool::MushSpores => {
                circle_cells(px, py, rr, |i, _x, _y, d| {
                    if d <= b
                        && self.terrain[i].is_walkable()
                        && self.fire[i] == 0
                        && self.structure[i] == Structure::None
                        && self.rng.chance(0.45)
                    {
                        self.set_terrain_raw(i, Terrain::Mushroom);
                    }
                });
                for c in &mut self.creatures {
                    if c.hp <= 0.0 {
                        continue;
                    }
                    let dx = c.x - px;
                    let dy = c.y - py;
                    if dx * dx + dy * dy <= rr2 && self.rng.chance(0.25) {
                        c.stunned = c.stunned.max(4.0);
                        c.poisoned = c.poisoned.max(4.0);
                    }
                }
                for _ in 0..(20 + brush as u32 * 2) {
                    let ang = self.rng.f32() * std::f32::consts::TAU;
                    let rad = self.rng.f32().sqrt() * rr;
                    let color = [0xB687F5, 0xE67EB5, 0x8FE08F][self.rng.index(3)];
                    self.emit_burst(
                        px + ang.cos() * rad,
                        py + ang.sin() * rad,
                        (-0.5, 0.5),
                        (-1.2, -0.2),
                        1.0,
                        0.3,
                        0.3,
                        color,
                        -0.1,
                    );
                }
                self.add_text(px, py - 0.8, "SPORES!", 0xB687F5);
            }
            Tool::Conway => {
                let k = b.clamp(2.0, 5.0) as i32;
                let cx = px.floor() as i32;
                let cy = py.floor() as i32;
                let mut old: Vec<(usize, bool)> = Vec::new();
                for dy in -k..=k {
                    for dx in -k..=k {
                        let x = cx + dx;
                        let y = cy + dy;
                        if !in_bounds(x, y) {
                            continue;
                        }
                        let i = y as usize * world_w() + x as usize;
                        if self.terrain[i].is_walkable()
                            && self.structure[i] == Structure::None
                            && self.fire[i] == 0
                        {
                            old.push((i, self.terrain[i] == Terrain::Forest));
                        }
                    }
                }
                let alive: Vec<usize> = old.iter().filter(|(_, a)| *a).map(|(i, _)| *i).collect();
                for &(i, a) in &old {
                    let x = (i % world_w()) as i32;
                    let y = (i / world_w()) as i32;
                    let mut cnt = 0;
                    for ny in -1..=1 {
                        for nx in -1..=1 {
                            if nx == 0 && ny == 0 {
                                continue;
                            }
                            if !in_bounds(x + nx, y + ny) {
                                continue;
                            }
                            let ni = (y + ny) as usize * world_w() + (x + nx) as usize;
                            if alive.contains(&ni) {
                                cnt += 1;
                            }
                        }
                    }
                    let next = cnt == 3 || (a && cnt == 2);
                    if next && self.terrain[i] == Terrain::Grass {
                        self.set_terrain_raw(i, Terrain::Forest);
                        self.plant_tree_at(i, 1.0);
                    } else if !next && self.terrain[i] == Terrain::Forest {
                        self.set_terrain_raw(i, Terrain::Grass);
                    }
                }
                self.add_text(px, py - 0.8, "LIFE FINDS A WAY", 0x8FE08F);
            }
            Tool::Shield => {
                let mut n = 0;
                for c in &mut self.creatures {
                    if c.hp <= 0.0 {
                        continue;
                    }
                    let dx = c.x - px;
                    let dy = c.y - py;
                    if dx * dx + dy * dy <= rr2 {
                        c.blessed = c.blessed.max(20.0);
                        c.hp = (c.hp + 6.0).min(c.max_hp);
                        n += 1;
                    }
                }
                for _ in 0..(16 + brush as u32 * 2) {
                    let ang = self.rng.f32() * std::f32::consts::TAU;
                    let rad = rr * (0.75 + self.rng.f32() * 0.25);
                    let color = [0x74D2E6, 0xC7F0FF, 0xFFFFFF][self.rng.index(3)];
                    self.emit(
                        px + ang.cos() * rad,
                        py + ang.sin() * rad,
                        ang.cos() * 0.4,
                        ang.sin() * 0.4 - 0.4,
                        0.8,
                        0.3,
                        0.3,
                        color,
                        -0.2,
                    );
                }
                self.add_text(px, py - 0.8, "SHIELDED", 0x74D2E6);
                let _ = n;
            }
            Tool::Sleep => {
                let mut n = 0;
                for c in &mut self.creatures {
                    if c.hp <= 0.0 {
                        continue;
                    }
                    let dx = c.x - px;
                    let dy = c.y - py;
                    if dx * dx + dy * dy <= rr2 {
                        c.stunned = c.stunned.max(22.0);
                        n += 1;
                    }
                }
                self.add_text(px, py - 0.8, "SLEEP", 0xA7B8FF);
                if n > 0 {
                    self.log.push(LogEntry {
                        text: String::from("A DEEP SLEEP FALLS OVER THE LAND"),
                        color: LOG_INFO,
                    });
                }
            }
            Tool::SmoothJazz => {
                let _ = self.trait_circle(px, py, rr, TraitKind::Madness, false);
                let _ = self.trait_circle(px, py, rr, TraitKind::Bloodlust, false);
                for c in &mut self.creatures {
                    if c.hp <= 0.0 {
                        continue;
                    }
                    let dx = c.x - px;
                    let dy = c.y - py;
                    if dx * dx + dy * dy <= rr2 {
                        c.blessed = c.blessed.max(12.0);
                        c.hp = (c.hp + 4.0).min(c.max_hp);
                        c.stunned = 1.5;
                    }
                }
                for _ in 0..18 {
                    let x = px + self.rng.range_f32(-rr, rr);
                    let y = py + self.rng.range_f32(-rr, rr);
                    let color = [0xB687F5, 0x74D2E6, 0xF2C14E][self.rng.index(3)];
                    self.emit_burst(x, y, (-0.4, 0.4), (-0.7, -0.7), 1.0, 0.3, 0.16, color, -0.1);
                }
                self.add_text(px, py - 0.8, "SMOOTH JAZZ", 0xB687F5);
            }
            Tool::Powerup => {
                let mut n = 0;
                for c in &mut self.creatures {
                    if c.hp <= 0.0 {
                        continue;
                    }
                    let dx = c.x - px;
                    let dy = c.y - py;
                    if dx * dx + dy * dy <= rr2 {
                        if c.kind.is_person() {
                            c.xp += 80.0;
                            while c.level < 30 && c.xp >= Self::xp_need(c.level) {
                                c.xp -= Self::xp_need(c.level);
                                c.level += 1;
                                c.max_hp *= 1.08;
                            }
                        }
                        c.max_hp *= 1.05;
                        c.hp = c.max_hp;
                        c.blessed = c.blessed.max(12.0);
                        n += 1;
                    }
                }
                for _ in 0..(18 + brush as u32 * 2) {
                    let ang = self.rng.f32() * std::f32::consts::TAU;
                    let rad = self.rng.f32().sqrt() * rr;
                    let color = [0xFFE27A, 0xFFFFFF, 0xF2C14E][self.rng.index(3)];
                    self.emit_burst(
                        px + ang.cos() * rad,
                        py + ang.sin() * rad,
                        (-0.3, 0.3),
                        (-1.6, -0.4),
                        0.9,
                        0.32,
                        0.32,
                        color,
                        -0.2,
                    );
                }
                self.add_text(px, py - 0.8, "POWER UP!", 0xFFE27A);
                let _ = n;
            }
            Tool::DustBlack => {
                let r_d = b + 2.0;
                for c in &mut self.creatures {
                    if c.hp <= 0.0 {
                        continue;
                    }
                    let dx = c.x - px;
                    let dy = c.y - py;
                    if dx * dx + dy * dy <= r_d * r_d {
                        c.parent_a = 0;
                        c.parent_b = 0;
                        c.partner = 0;
                        c.favorite = false;
                        c.xp = 0.0;
                        if c.kind.is_person() {
                            c.diplo = 1 + self.rng.index(10) as u8;
                            c.warfare = 1 + self.rng.index(10) as u8;
                            c.steward = 1 + self.rng.index(10) as u8;
                            c.intel = 1 + self.rng.index(10) as u8;
                        }
                    }
                }
                if let Some(k) = self.nearest_kingdom(px, py, r_d + 4.0) {
                    let ids: Vec<u16> = self.kingdoms.iter().skip(1).filter(|kd| kd.alive && kd.id != k).map(|kd| kd.id).collect();
                    for other in ids {
                        let op = self.opinion(k, other);
                        self.add_opinion(k, other, -op);
                    }
                }
                self.dust_puff(px, py, rr, 0x2A2A32, 0x555566);
                self.add_text(px, py - 0.8, "MEMORY WIPED", 0x8888AA);
            }
            Tool::DustWhite => {
                let k = self.nearest_kingdom(px, py, rr + 6.0);
                let race = k.map(|k| self.kingdoms[k as usize].race).unwrap_or(Race::Human);
                let lang = self.create_language(race);
                let name = self.languages[lang as usize].name.clone();
                for c in &mut self.creatures {
                    if c.hp > 0.0 && c.kind.is_person() {
                        let dx = c.x - px;
                        let dy = c.y - py;
                        if dx * dx + dy * dy <= (rr + 2.0) * (rr + 2.0) {
                            c.language = lang;
                        }
                    }
                }
                for ci in self.cities_in_radius(px, py, rr + 4.0) {
                    self.cities[ci].language = lang;
                }
                if let Some(k) = k {
                    self.kingdoms[k as usize].language = lang;
                }
                self.dust_puff(px, py, rr, 0xF4F4F4, 0xC7D8E8);
                self.add_text(px, py - 0.8, format!("TONGUE: {}", name), 0xFFFFFF);
            }
            Tool::DustRed => {
                let k = self.nearest_kingdom(px, py, rr + 6.0);
                let race = k.map(|k| self.kingdoms[k as usize].race).unwrap_or(Race::Human);
                let clan = self.create_clan(race);
                let name = self.clans[clan as usize].name.clone();
                for c in &mut self.creatures {
                    if c.hp > 0.0 && c.kind.is_person() {
                        let dx = c.x - px;
                        let dy = c.y - py;
                        if dx * dx + dy * dy <= (rr + 2.0) * (rr + 2.0) {
                            c.clan = clan;
                        }
                    }
                }
                if let Some(k) = k {
                    self.kingdoms[k as usize].clan = clan;
                    self.clans[clan as usize].king = k;
                }
                self.dust_puff(px, py, rr, 0xE05D5D, 0xFF9A8A);
                self.add_text(px, py - 0.8, format!("CLAN: {}", name), 0xE05D5D);
            }
            Tool::DustGold => {
                let Some(k) = self.nearest_kingdom(px, py, rr + 8.0) else {
                    self.add_text(px, py - 0.8, "NO KINGDOM NEARBY", LOG_INFO);
                    return;
                };
                let ci = self
                    .cities
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| c.alive && c.kingdom == k)
                    .min_by(|(_, a), (_, b)| {
                        let da = (a.cx as f32 - px).powi(2) + (a.cy as f32 - py).powi(2);
                        let db = (b.cx as f32 - px).powi(2) + (b.cy as f32 - py).powi(2);
                        da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
                    })
                    .map(|(i, _)| i);
                circle_cells(px, py, rr, |i, _x, _y, _d| {
                    let t = self.terrain[i];
                    if t.is_buildable()
                        && self.structure[i] == Structure::None
                        && self.fire[i] == 0
                        && (self.owner[i] == 0 || self.owner[i] == k)
                    {
                        self.owner[i] = k;
                        if let Some(ci) = ci {
                            self.city_grid[i] = (ci + 1) as u16;
                        }
                    }
                });
                for c in &mut self.creatures {
                    if c.hp > 0.0 && c.kind.is_person() {
                        let dx = c.x - px;
                        let dy = c.y - py;
                        if dx * dx + dy * dy <= (rr + 2.0) * (rr + 2.0) {
                            c.kingdom = k;
                            if let Some(ci) = ci {
                                c.city = ci;
                            }
                            let kd = &self.kingdoms[k as usize];
                            c.culture = kd.culture;
                            c.religion = kd.religion;
                            c.language = kd.language;
                        }
                    }
                }
                self.dust_puff(px, py, rr, 0xF2C14E, 0xFFE27A);
                self.add_text(px, py - 0.8, "GOLD DUST", 0xF2C14E);
            }
            Tool::DustBlue => {
                let k = self.nearest_kingdom(px, py, rr + 6.0);
                let race = k.map(|k| self.kingdoms[k as usize].race).unwrap_or(Race::Human);
                let cul = self.create_culture(race);
                let name = self.cultures[cul as usize].name.clone();
                for c in &mut self.creatures {
                    if c.hp > 0.0 && c.kind.is_person() {
                        let dx = c.x - px;
                        let dy = c.y - py;
                        if dx * dx + dy * dy <= (rr + 2.0) * (rr + 2.0) {
                            c.culture = cul;
                        }
                    }
                }
                for ci in self.cities_in_radius(px, py, rr + 2.0) {
                    self.cities[ci].culture = cul;
                }
                if let Some(k) = k {
                    self.kingdoms[k as usize].culture = cul;
                }
                self.dust_puff(px, py, rr, 0x5AA7F5, 0xA7D8FF);
                self.add_text(px, py - 0.8, format!("CULTURE: {}", name), 0x5AA7F5);
            }
            Tool::DustPurple => {
                let k = self.nearest_kingdom(px, py, rr + 6.0);
                let race = k.map(|k| self.kingdoms[k as usize].race).unwrap_or(Race::Human);
                let rel = self.create_religion(race);
                let name = self.religions[rel as usize].name.clone();
                for c in &mut self.creatures {
                    if c.hp > 0.0 && c.kind.is_person() {
                        let dx = c.x - px;
                        let dy = c.y - py;
                        if dx * dx + dy * dy <= (rr + 2.0) * (rr + 2.0) {
                            c.religion = rel;
                        }
                    }
                }
                for ci in self.cities_in_radius(px, py, rr + 2.0) {
                    self.cities[ci].religion = rel;
                }
                if let Some(k) = k {
                    self.kingdoms[k as usize].religion = rel;
                }
                self.dust_puff(px, py, rr, 0xB687F5, 0xD8BFFF);
                self.add_text(px, py - 0.8, format!("FAITH: {}", name), 0xB687F5);
            }
            Tool::RainGamma => {
                let rl = b * 1.5 + 1.0;
                let rl2 = rl * rl;
                let mut n = 0;
                for c in &mut self.creatures {
                    if c.hp <= 0.0 {
                        continue;
                    }
                    let dx = c.x - px;
                    let dy = c.y - py;
                    if dx * dx + dy * dy <= rl2 && self.rng.chance(0.35) {
                        let pool = [
                            TraitKind::Agile,
                            TraitKind::Fast,
                            TraitKind::Fat,
                            TraitKind::Fertile,
                            TraitKind::Madness,
                            TraitKind::Blessed,
                            TraitKind::Energized,
                        ];
                        let k = pool[self.rng.index(pool.len())];
                        if !c.traits.conflicts(k) {
                            c.traits.insert(k);
                        }
                        c.max_hp *= 1.04;
                        c.hp = c.hp.max(c.max_hp * 0.6);
                        n += 1;
                    }
                }
                for _ in 0..(40 + brush as u32 * 4) {
                    let x = px + self.rng.range_f32(-rl, rl);
                    let y = py + self.rng.range_f32(-rl, rl);
                    let color = [0x8FE08F, 0x55D0D8, 0xD8FF7A][self.rng.index(3)];
                    self.emit_burst(x, y, (-0.2, 0.2), (1.2, 1.2), 0.8, 0.12, 0.5, color, 0.2);
                }
                self.add_text(px, py - 0.8, "GAMMA RAIN", 0x8FE08F);
                if n > 0 {
                    self.log.push(LogEntry {
                        text: String::from("GAMMA RAIN MUTATES LIFE!"),
                        color: LOG_GOOD,
                    });
                }
            }
            Tool::RainOmega => {
                let rl = b * 1.5 + 1.0;
                let rl2 = rl * rl;
                for c in &mut self.creatures {
                    if c.hp <= 0.0 {
                        continue;
                    }
                    let dx = c.x - px;
                    let dy = c.y - py;
                    if dx * dx + dy * dy <= rl2 {
                        c.hp -= 6.0;
                        c.burning = c.burning.max(2.0);
                        if self.rng.chance(0.15) && !c.traits.has(TraitKind::Madness) {
                            c.traits.insert(TraitKind::Madness);
                        }
                    }
                }
                circle_cells(px, py, rl * 0.7, |i, _x, _y, _d| {
                    if self.terrain[i].is_walkable()
                        && self.structure[i] == Structure::None
                        && self.rng.chance(0.10)
                    {
                        self.set_terrain_raw(i, Terrain::Ash);
                    }
                });
                for _ in 0..(40 + brush as u32 * 4) {
                    let x = px + self.rng.range_f32(-rl, rl);
                    let y = py + self.rng.range_f32(-rl, rl);
                    let color = [0xE05D5D, 0xFF7A6B, 0x8A1F1F][self.rng.index(3)];
                    self.emit_burst(x, y, (-0.2, 0.2), (1.2, 1.2), 0.8, 0.12, 0.5, color, 0.2);
                }
                self.add_text(px, py - 0.8, "OMEGA RAIN", 0xE05D5D);
                self.log.push(LogEntry {
                    text: String::from("OMEGA RAIN BURNS THE LAND!"),
                    color: LOG_WAR,
                });
            }
            Tool::RainDelta => {
                let rl = b * 1.5 + 1.0;
                let rl2 = rl * rl;
                for c in &mut self.creatures {
                    if c.hp <= 0.0 {
                        continue;
                    }
                    let dx = c.x - px;
                    let dy = c.y - py;
                    if dx * dx + dy * dy <= rl2 {
                        c.hp = (c.hp + 8.0).min(c.max_hp);
                        c.blessed = c.blessed.max(12.0);
                        c.poisoned = 0.0;
                        c.bleeding = 0.0;
                        c.infected = false;
                    }
                }
                circle_cells(px, py, rl * 0.8, |i, _x, _y, _d| {
                    if self.terrain[i] == Terrain::Grass
                        && self.structure[i] == Structure::None
                        && self.rng.chance(0.18)
                    {
                        self.set_terrain_raw(i, Terrain::Forest);
                    }
                });
                for ci in self.cities_in_radius(px, py, rl) {
                    self.cities[ci].food = (self.cities[ci].food + 4.0).min(40.0);
                    self.cities[ci].gold += 5.0;
                }
                for _ in 0..(36 + brush as u32 * 4) {
                    let x = px + self.rng.range_f32(-rl, rl);
                    let y = py + self.rng.range_f32(-rl, rl);
                    let color = [0x74D2E6, 0xFFFFFF, 0xA7D8FF][self.rng.index(3)];
                    self.emit_burst(x, y, (-0.2, 0.2), (1.2, 1.2), 0.8, 0.12, 0.5, color, 0.2);
                }
                self.add_text(px, py - 0.8, "DELTA RAIN", 0x74D2E6);
            }
            Tool::RainLoot => {
                let rl = b * 1.5 + 1.0;
                for ci in self.cities_in_radius(px, py, rl) {
                    self.cities[ci].gold += 15.0;
                }
                let n_items = items::items().len();
                if n_items > 0 {
                    for _ in 0..(4 + brush as u32) {
                        let x = px + self.rng.range_f32(-rl, rl);
                        let y = py + self.rng.range_f32(-rl, rl);
                        let item = self.rng.index(n_items);
                        self.apply_item(item, x, y, 2.5);
                    }
                }
                for _ in 0..(30 + brush as u32 * 4) {
                    let x = px + self.rng.range_f32(-rl, rl);
                    let y = py + self.rng.range_f32(-rl, rl);
                    let color = [0xF2C14E, 0xFFE27A, 0xFFFFFF][self.rng.index(3)];
                    self.emit_burst(x, y, (-0.2, 0.2), (1.1, 1.1), 0.9, 0.16, 0.16, color, 0.2);
                }
                self.add_text(px, py - 0.8, "LOOT RAIN", 0xF2C14E);
            }
            _ => {}
        }
    }

    fn emit_burst(
        &mut self,
        x: f32,
        y: f32,
        vx: (f32, f32),
        vy: (f32, f32),
        life: f32,
        w: f32,
        h: f32,
        color: u32,
        gravity: f32,
    ) {
        let vx = self.rng.range_f32(vx.0, vx.1);
        let vy = self.rng.range_f32(vy.0, vy.1);
        self.emit(x, y, vx, vy, life, w, h, color, gravity);
    }

    fn dust_puff(&mut self, px: f32, py: f32, r: f32, color_a: u32, color_b: u32) {
        for _ in 0..24 {
            let ang = self.rng.f32() * std::f32::consts::TAU;
            let rad = self.rng.f32().sqrt() * r;
            let color = if self.rng.chance(0.5) { color_a } else { color_b };
            self.emit(
                px + ang.cos() * rad,
                py + ang.sin() * rad,
                ang.cos() * 0.5,
                ang.sin() * 0.5 - 0.3,
                0.9,
                0.3,
                0.3,
                color,
                -0.1,
            );
        }
    }

    pub fn kingdom_alive(&self, k: u16) -> bool {
        k != 0 && self.kingdoms.get(k as usize).map_or(false, |kd| kd.alive)
    }

    pub fn nearest_city(&self, px: f32, py: f32, max_dist: f32) -> Option<usize> {
        let md = max_dist * max_dist;
        let mut best: Option<(usize, f32)> = None;
        for (i, c) in self.cities.iter().enumerate() {
            if !c.alive {
                continue;
            }
            let dx = c.cx as f32 + 0.5 - px;
            let dy = c.cy as f32 + 0.5 - py;
            let d = dx * dx + dy * dy;
            if d <= md && best.map_or(true, |(_, bd)| d < bd) {
                best = Some((i, d));
            }
        }
        best.map(|(i, _)| i)
    }

    pub fn nearest_kingdom(&self, px: f32, py: f32, max_dist: f32) -> Option<u16> {
        self.nearest_city(px, py, max_dist)
            .map(|ci| self.cities[ci].kingdom)
    }

    pub fn nearest_two_kingdoms(&self, px: f32, py: f32, max_dist: f32) -> Option<(u16, u16)> {
        let mut list: Vec<(f32, u16)> = Vec::new();
        for c in &self.cities {
            if !c.alive || !self.kingdom_alive(c.kingdom) {
                continue;
            }
            let dx = c.cx as f32 + 0.5 - px;
            let dy = c.cy as f32 + 0.5 - py;
            let d = (dx * dx + dy * dy).sqrt();
            if d <= max_dist && !list.iter().any(|(_, k)| *k == c.kingdom) {
                list.push((d, c.kingdom));
            }
        }
        list.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        if list.len() >= 2 {
            Some((list[0].1, list[1].1))
        } else {
            None
        }
    }

    pub fn are_allied(&self, a: u16, b: u16) -> bool {
        self.alliances
            .iter()
            .any(|al| al.alive && al.members.contains(&a) && al.members.contains(&b))
    }

    pub fn opinion(&self, a: u16, b: u16) -> f32 {
        self.relations
            .iter()
            .find(|r| (r.a == a && r.b == b) || (r.a == b && r.b == a))
            .map_or(0.0, |r| r.value)
    }

    pub fn add_opinion(&mut self, a: u16, b: u16, delta: f32) {
        if a == b || a == 0 || b == 0 {
            return;
        }
        if let Some(r) = self
            .relations
            .iter_mut()
            .find(|r| (r.a == a && r.b == b) || (r.a == b && r.b == a))
        {
            r.value = (r.value + delta).clamp(-100.0, 100.0);
            return;
        }
        if self.relations.len() < 256 {
            self.relations.push(Relation {
                a,
                b,
                value: delta.clamp(-100.0, 100.0),
            });
        }
    }

    pub fn start_war(&mut self, a: u16, b: u16) {
        if !self.kingdom_alive(a) || !self.kingdom_alive(b) || a == b {
            return;
        }
        self.sfx(SFX_WAR);
        if Self::is_at_war(&self.wars, a, b) {
            return;
        }
        if self.wars.len() >= 12 {
            return;
        }
        let length = 30.0 + self.rng.f32() * 30.0;
        self.wars.push(War {
            a,
            b,
            time: 0.0,
            length,
        });
        self.add_opinion(a, b, -35.0);
        for al in &mut self.alliances {
            if al.members.contains(&a) || al.members.contains(&b) {
                al.members.retain(|m| *m != a && *m != b);
                if al.members.len() < 2 {
                    al.alive = false;
                }
            }
        }
        let an = self.kingdoms[a as usize].name.clone();
        let bn = self.kingdoms[b as usize].name.clone();
        self.log.push(LogEntry {
            text: format!("WAR! {} ATTACKS {}!", an, bn),
            color: LOG_WAR,
        });
        let pa = self
            .cities
            .iter()
            .find(|c| c.alive && c.kingdom == a)
            .map(|c| (c.cx as f32 + 0.5, c.cy as f32 + 0.5));
        let pb = self
            .cities
            .iter()
            .find(|c| c.alive && c.kingdom == b)
            .map(|c| (c.cx as f32 + 0.5, c.cy as f32 + 0.5));
        if let (Some(pa), Some(pb)) = (pa, pb) {
            self.add_text(
                (pa.0 + pb.0) * 0.5,
                (pa.1 + pb.1) * 0.5,
                "WAR!",
                LOG_WAR,
            );
        }
        self.shake = self.shake.max(0.2);
    }

    pub fn form_alliance(&mut self, a: u16, b: u16) {
        if !self.kingdom_alive(a) || !self.kingdom_alive(b) || a == b || self.are_allied(a, b) {
            return;
        }
        if Self::is_at_war(&self.wars, a, b) {
            return;
        }
        let ea = self.alliances.iter().position(|al| al.alive && al.members.contains(&a));
        let eb = self.alliances.iter().position(|al| al.alive && al.members.contains(&b));
        match (ea, eb) {
            (Some(ia), Some(ib)) if ia != ib => {
                let members_b: Vec<u16> = self.alliances[ib].members.clone();
                for m in members_b {
                    if !self.alliances[ia].members.contains(&m) {
                        self.alliances[ia].members.push(m);
                    }
                }
                self.alliances[ib].alive = false;
            }
            (Some(ia), None) => {
                self.alliances[ia].members.push(b);
            }
            (None, Some(ib)) => {
                self.alliances[ib].members.push(a);
            }
            (None, None) => {
                let id = (self.alliances.len() + 1) as u16;
                let an = self.kingdoms[a as usize].name.clone();
                let name = format!("{} LEAGUE", an);
                self.alliances.push(Alliance {
                    id,
                    alive: true,
                    name,
                    members: vec![a, b],
                });
            }
            _ => return,
        }
        self.add_opinion(a, b, 40.0);
        let an = self.kingdoms[a as usize].name.clone();
        let bn = self.kingdoms[b as usize].name.clone();
        self.log.push(LogEntry {
            text: format!("{} AND {} FORM AN ALLIANCE!", an, bn),
            color: LOG_GOOD,
        });
    }

    /// A disloyal city breaks away and founds its own kingdom.
    pub fn rebel_city(&mut self, ci: usize) {
        if ci >= self.cities.len() || !self.cities[ci].alive {
            return;
        }
        let old_k = self.cities[ci].kingdom;
        if !self.kingdom_alive(old_k) {
            return;
        }
        let alive_k = self.kingdoms.iter().filter(|k| k.alive).count();
        if alive_k >= MAX_KINGDOMS {
            return;
        }
        let race = self.kingdoms[old_k as usize].race;
        let old_name = self.kingdoms[old_k as usize].name.clone();
        let city_name = self.cities[ci].name.clone();
        let cx = self.cities[ci].cx;
        let cy = self.cities[ci].cy;
        let (cul, rel, lang) = {
            let kd = &self.kingdoms[old_k as usize];
            (kd.culture, kd.religion, kd.language)
        };
        let new_k = self.create_kingdom(race);
        {
            let kd = &mut self.kingdoms[new_k as usize];
            let fresh_cul = kd.culture;
            let fresh_rel = kd.religion;
            let fresh_lang = kd.language;
            kd.culture = cul;
            kd.religion = rel;
            kd.language = lang;
            if let Some(c) = self.cultures.get_mut(fresh_cul as usize) {
                c.alive = false;
            }
            if let Some(r) = self.religions.get_mut(fresh_rel as usize) {
                r.alive = false;
            }
            if let Some(l) = self.languages.get_mut(fresh_lang as usize) {
                l.alive = false;
            }
        }
        for pos in 0..world_n() {
            if self.city_grid[pos] == (ci + 1) as u16 {
                self.owner[pos] = new_k;
            }
        }
        {
            let c = &mut self.cities[ci];
            c.kingdom = new_k;
            c.capital = true;
            c.loyalty = 70.0;
            c.capture_progress = 0.0;
            c.capture_by = 0;
        }
        for c in &mut self.creatures {
            if c.city == ci {
                c.kingdom = new_k;
                c.think = 0.0;
                c.attack_cd = 0.0;
            }
        }
        self.crown_king(new_k);
        let new_name = self.kingdoms[new_k as usize].name.clone();
        let color = self.kingdoms[new_k as usize].color;
        self.log.push(LogEntry {
            text: format!("{} REBELS AGAINST {}!", city_name, old_name),
            color: LOG_GOLD,
        });
        self.add_text(cx as f32 + 0.5, cy as f32 + 0.5, "REBELLION!", color);
        self.shake = self.shake.max(0.3);
        // The old kingdom keeps going from its other cities, or falls.
        let old_alive = self.cities.iter().any(|c| c.alive && c.kingdom == old_k);
        if !old_alive {
            self.destroy_kingdom(old_k);
        } else if !self.cities.iter().any(|c| c.alive && c.kingdom == old_k && c.capital) {
            if let Some(oc) = self
                .cities
                .iter_mut()
                .find(|c| c.alive && c.kingdom == old_k)
            {
                oc.capital = true;
            }
            let _ = new_name;
        }
    }

    // MORE_POWERS

    // MORE_POWERS

    pub fn tick(&mut self, dt: f32) {
        if dt <= 0.0 {
            return;
        }
        self.time += dt;
        self.tick_count += 1;
        if self.shake > 0.0 {
            self.shake = (self.shake - dt * 3.0).max(0.0);
        }
        let season = self.season_index();
        self.update_fire();
        self.update_lava();
        self.update_bombs(dt);
        self.update_age(dt);
        self.update_creatures(dt);
        self.apply_plant_laws();
        self.update_war_diplomacy(dt);
        self.update_kings(dt);
        self.update_disasters(dt);
        self.update_other_disasters(dt);
        self.update_biomes(dt);
        self.update_trees(dt);
        self.update_weather(dt);
        self.update_clouds(dt);
        self.update_armies(dt);
        self.update_bandits(dt);
        self.update_damage(dt);
        self.update_rebels(dt);
        self.update_boats(dt);
        self.update_plots(dt);
        self.update_relics();
        self.meta_timer += dt;
        if self.meta_timer >= 0.5 {
            let step = self.meta_timer;
            self.meta_timer = 0.0;
            self.update_meta(step);
        }
        self.extra_timer += dt;
        if self.extra_timer >= 1.0 {
            let step = self.extra_timer;
            self.extra_timer = 0.0;
            self.update_extra_laws(step);
        }
        self.econ_timer += dt;
        if self.econ_timer >= 0.5 {
            let step = self.econ_timer;
            self.econ_timer = 0.0;
            self.update_economy(step, season);
        }
        self.update_thoughts(dt);
        self.update_history(dt);
        self.update_particles(dt);
        self.cleanup_world();
    }

    pub fn culture_bits(&self, id: u16) -> u16 {
        self.cultures
            .get(id as usize)
            .map_or(0, |c| if c.alive { c.traits } else { 0 })
    }

    pub fn religion_bits(&self, id: u16) -> u16 {
        self.religions
            .get(id as usize)
            .map_or(0, |c| if c.alive { c.traits } else { 0 })
    }

    pub fn language_bits(&self, id: u16) -> u16 {
        self.languages
            .get(id as usize)
            .map_or(0, |c| if c.alive { c.traits } else { 0 })
    }

    /// Toggle the favorite mark on a living creature. Favorite creatures get a buff.
    pub fn toggle_favorite(&mut self, id: u64) -> bool {
        let mut now = false;
        for c in &mut self.creatures {
            if c.id == id && c.hp > 0.0 {
                c.favorite = !c.favorite;
                if c.favorite {
                    c.max_hp *= 1.15;
                    c.hp = (c.hp * 1.15).min(c.max_hp);
                    c.lifespan *= 1.25;
                } else {
                    c.max_hp /= 1.15;
                    c.hp = c.hp.min(c.max_hp);
                    c.lifespan /= 1.25;
                }
                now = c.favorite;
                break;
            }
        }
        now
    }

    pub fn is_fav_item(&self, idx: usize) -> bool {
        self.fav_items.contains(&(idx as u16))
    }

    pub fn toggle_fav_item(&mut self, idx: usize) -> bool {
        if idx >= items::items().len() {
            return false;
        }
        let v = idx as u16;
        if let Some(pos) = self.fav_items.iter().position(|&x| x == v) {
            self.fav_items.remove(pos);
            false
        } else {
            self.fav_items.push(v);
            true
        }
    }

    pub fn fav_items_clean(&mut self) {
        let n = items::items().len() as u16;
        self.fav_items.retain(|&x| x < n);
    }

    fn update_meta(&mut self, dt: f32) {
        let forbid = if self.laws.get(Law::ForbiddenKnowledge) {
            2.5
        } else {
            1.0
        };
        let mut cg = vec![0.0f32; self.cultures.len()];
        let mut rg = vec![0.0f32; self.religions.len()];
        let mut lg = vec![0.0f32; self.languages.len()];
        for c in &self.cities {
            if !c.alive {
                continue;
            }
            let schools = c.amenities[AMEN_SCHOOL] as f32
                + c.amenities[AMEN_LIBRARY] as f32
                + c.amenities[AMEN_TEMPLE] as f32 * 0.5;
            let g = (0.06 + schools * 0.06 + c.pop as f32 * 0.004) * dt * forbid;
            if let Some(x) = cg.get_mut(c.culture as usize) {
                *x += g;
            }
            if let Some(x) = rg.get_mut(c.religion as usize) {
                *x += g;
            }
            if let Some(x) = lg.get_mut(c.language as usize) {
                *x += g;
            }
        }
        // Trait effects on cities: ore seekers, rebel hearts and diplomats.
        let nc = self.cities.len();
        let mut seek = vec![0.0f32; nc];
        let mut rebel = vec![0.0f32; nc];
        let mut diplo = vec![0.0f32; nc];
        for cr in &self.creatures {
            if cr.hp <= 0.0 || !cr.kind.is_person() || cr.city >= nc {
                continue;
            }
            if cr.traits.has(TraitKind::OreSeeker) {
                seek[cr.city] += 1.0;
            }
            if cr.traits.has(TraitKind::RebelHeart) {
                rebel[cr.city] += 1.0;
            }
            if cr.traits.has(TraitKind::Diplomat) {
                diplo[cr.city] += 1.0;
            }
        }
        for ci in 0..nc {
            if !self.cities[ci].alive {
                continue;
            }
            if seek[ci] > 0.0 {
                self.cities[ci].gold = (self.cities[ci].gold + seek[ci] * 0.25 * dt).min(300.0);
            }
            if rebel[ci] > 0.0 {
                self.cities[ci].loyalty = (self.cities[ci].loyalty - rebel[ci] * 0.18 * dt).max(0.0);
            }
            if diplo[ci] > 0.0 {
                self.cities[ci].loyalty = (self.cities[ci].loyalty + diplo[ci] * 0.12 * dt).min(100.0);
                let cul = self.cities[ci].culture as usize;
                if let Some(c) = self.cultures.get_mut(cul) {
                    if c.alive {
                        c.knowledge += diplo[ci] * 0.25 * dt;
                    }
                }
            }
        }
        for i in 1..self.cultures.len() {
            if !self.cultures[i].alive {
                continue;
            }
            let pick = {
                let m = &self.cultures[i];
                let missing: Vec<u32> = (0..8).filter(|b| m.traits & (1 << *b) == 0).collect();
                if missing.is_empty() {
                    None
                } else {
                    Some(missing[self.rng.index(missing.len())])
                }
            };
            let m = &mut self.cultures[i];
            m.knowledge += cg[i];
            let need = 10.0 * m.level as f32;
            if m.knowledge >= need {
                m.knowledge -= need;
                m.level = (m.level + 1).min(20);
                if let Some(b) = pick {
                    m.traits |= 1 << b;
                }
                let nm = m.name.clone();
                self.log.push(LogEntry {
                    text: format!("CULTURE {} GROWS WISER", nm),
                    color: LOG_GOOD,
                });
            }
        }
        for i in 1..self.religions.len() {
            if !self.religions[i].alive {
                continue;
            }
            let pick = {
                let m = &self.religions[i];
                let missing: Vec<u32> = (0..8).filter(|b| m.traits & (1 << *b) == 0).collect();
                if missing.is_empty() {
                    None
                } else {
                    Some(missing[self.rng.index(missing.len())])
                }
            };
            let m = &mut self.religions[i];
            m.knowledge += rg[i];
            let need = 10.0 * m.level as f32;
            if m.knowledge >= need {
                m.knowledge -= need;
                m.level = (m.level + 1).min(20);
                if let Some(b) = pick {
                    m.traits |= 1 << b;
                }
                let nm = m.name.clone();
                self.log.push(LogEntry {
                    text: format!("FAITH {} GROWS STRONGER", nm),
                    color: LOG_GOOD,
                });
            }
        }
        for i in 1..self.languages.len() {
            if !self.languages[i].alive {
                continue;
            }
            let pick = {
                let m = &self.languages[i];
                let missing: Vec<u32> = (0..8).filter(|b| m.traits & (1 << *b) == 0).collect();
                if missing.is_empty() {
                    None
                } else {
                    Some(missing[self.rng.index(missing.len())])
                }
            };
            let m = &mut self.languages[i];
            m.knowledge += lg[i];
            let need = 10.0 * m.level as f32;
            if m.knowledge >= need {
                m.knowledge -= need;
                m.level = (m.level + 1).min(20);
                if let Some(b) = pick {
                    m.traits |= 1 << b;
                }
                let nm = m.name.clone();
                self.log.push(LogEntry {
                    text: format!("TONGUE {} GROWS RICHER", nm),
                    color: LOG_GOOD,
                });
            }
        }
        // Mark families and subspecies that still have living members.
        if !self.families.is_empty() || !self.subspecies.is_empty() {
            let mut fc = vec![0u32; self.families.len()];
            let mut sc = vec![0u32; self.subspecies.len()];
            for c in &self.creatures {
                if c.hp <= 0.0 {
                    continue;
                }
                if c.family != 0 {
                    if let Some(k) = fc.get_mut(c.family as usize - 1) {
                        *k += 1;
                    }
                }
                if c.subspecies != 0 {
                    if let Some(k) = sc.get_mut(c.subspecies as usize - 1) {
                        *k += 1;
                    }
                }
            }
            for (i, f) in self.families.iter_mut().enumerate() {
                f.alive = fc[i] > 0;
            }
            for (i, s) in self.subspecies.iter_mut().enumerate() {
                s.alive = sc[i] > 0;
            }
        }
    }

    fn update_relics(&mut self) {
        if self.tick_count % 30 != 0 {
            return;
        }
        let mut tiles: Vec<(usize, u8)> = Vec::new();
        for i in 0..world_n() {
            if self.relic[i] != 0 {
                tiles.push((i, self.relic[i]));
            }
        }
        if tiles.is_empty() {
            return;
        }
        let slow = self.tick_count % 90 == 0;
        for (i, kind) in tiles {
            let x = (i % world_w()) as f32 + 0.5;
            let y = (i / world_w()) as f32 + 0.5;
            match kind {
                1 => {
                    if slow {
                        for ci in self.cities_in_radius(x, y, 8.0) {
                            self.cities[ci].gold = (self.cities[ci].gold + 2.0).min(300.0);
                        }
                        self.emit(x, y, 0.0, -0.4, 0.6, 0.25, 0.25, 0xF2C14E, 0.0);
                    }
                }
                2 => {
                    for c in &mut self.creatures {
                        if c.hp > 0.0 && (c.x - x).abs() < 6.0 && (c.y - y).abs() < 6.0 {
                            c.hp = (c.hp + 1.5).min(c.max_hp);
                            c.blessed = c.blessed.max(3.0);
                        }
                    }
                }
                3 => {
                    for _ in 0..3 {
                        let dx = self.rng.range(-3, 4);
                        let dy = self.rng.range(-3, 4);
                        let nx = i as i32 % world_w() as i32 + dx;
                        let ny = i as i32 / world_w() as i32 + dy;
                        if in_bounds(nx, ny) {
                            let j = ny as usize * world_w() + nx as usize;
                            if self.terrain[j].is_walkable()
                                && self.structure[j] == Structure::None
                                && self.owner[j] == 0
                                && self.fire[j] == 0
                            {
                                self.set_terrain_raw(j, Terrain::Corrupted);
                            }
                        }
                    }
                }
                4 => {
                    for c in &mut self.creatures {
                        if c.hp > 0.0
                            && c.kind.is_person()
                            && (c.x - x).abs() < 6.0
                            && (c.y - y).abs() < 6.0
                            && self.rng.chance(0.04)
                            && !c.traits.has(TraitKind::Madness)
                        {
                            c.traits.insert(TraitKind::Madness);
                        }
                    }
                }
                5 => {
                    if slow {
                        for ci in self.cities_in_radius(x, y, 8.0) {
                            self.cities[ci].loyalty = (self.cities[ci].loyalty + 2.0).min(100.0);
                        }
                        self.monolith_evolve(x, y);
                    }
                }
                6 => {
                    for c in &mut self.creatures {
                        if c.hp > 0.0
                            && c.kind.is_person()
                            && (c.x - x).abs() < 6.0
                            && (c.y - y).abs() < 6.0
                            && self.rng.chance(0.08)
                        {
                            c.xp += 10.0;
                            while c.level < 30 && c.xp >= Self::xp_need(c.level) {
                                c.xp -= Self::xp_need(c.level);
                                c.level += 1;
                                c.max_hp *= 1.05;
                            }
                        }
                    }
                }
                7 => {
                    for _ in 0..2 {
                        let dx = self.rng.range(-3, 4);
                        let dy = self.rng.range(-3, 4);
                        let nx = i as i32 % world_w() as i32 + dx;
                        let ny = i as i32 / world_w() as i32 + dy;
                        if in_bounds(nx, ny) {
                            let j = ny as usize * world_w() + nx as usize;
                            if self.terrain[j].is_walkable()
                                && self.structure[j] == Structure::None
                                && self.owner[j] == 0
                                && self.fire[j] == 0
                            {
                                self.set_terrain_raw(j, Terrain::Corrupted);
                            }
                        }
                    }
                    for c in &mut self.creatures {
                        if c.hp > 0.0
                            && c.kind.is_person()
                            && (c.x - x).abs() < 6.0
                            && (c.y - y).abs() < 6.0
                            && self.rng.chance(0.05)
                            && !c.traits.has(TraitKind::Madness)
                        {
                            c.traits.insert(TraitKind::Madness);
                        }
                    }
                }
                8 => {
                    // Ice Tower: freezes the ground around it and spawns cold ones.
                    circle_cells(x, y, 2.5, |j, _x, _y, _d| {
                        if self.terrain[j].is_walkable()
                            && self.structure[j] == Structure::None
                            && self.terrain[j] != Terrain::Permafrost
                            && self.fire[j] == 0
                        {
                            self.set_terrain_raw(j, Terrain::Permafrost);
                        }
                    });
                    for _ in 0..3 {
                        let ang = self.rng.f32() * std::f32::consts::TAU;
                        let rad = self.rng.f32().sqrt() * 2.5;
                        self.emit(x + ang.cos() * rad, y + ang.sin() * rad, 0.0, -0.3, 0.8, 0.25, 0.25, 0xC7F0FF, -0.1);
                    }
                    if slow && self.creatures.len() + 8 < MAX_CREATURES {
                        self.spawn_species(CreatureKind::ColdOne, x, y, 1);
                    }
                }
                9 => {
                    // Flame Tower: shoots fireballs at nearby creatures that are not demons.
                    let mut best: Option<(usize, f32)> = None;
                    for (ci, c) in self.creatures.iter().enumerate() {
                        if c.hp <= 0.0 || c.kind == CreatureKind::Demon || c.kind == CreatureKind::FireElemental {
                            continue;
                        }
                        let d2 = (c.x - x) * (c.x - x) + (c.y - y) * (c.y - y);
                        if d2 <= 81.0 && best.map_or(true, |b| d2 < b.1) {
                            best = Some((ci, d2));
                        }
                    }
                    if let Some((ci, _)) = best {
                        let tx = self.creatures[ci].x;
                        let ty = self.creatures[ci].y;
                        for k in 0..6 {
                            let t = (k as f32 + 1.0) / 7.0;
                            let fx = x + (tx - x) * t;
                            let fy = y + (ty - y) * t;
                            self.emit(fx, fy, 0.0, 0.0, 0.5, 0.26, 0.26, 0xFF7A3E, 0.0);
                        }
                        self.creatures[ci].hp -= 8.0;
                        if !self.creatures[ci].traits.immune_fire() {
                            self.creatures[ci].burning = self.creatures[ci].burning.max(3.0);
                        }
                    }
                    for _ in 0..2 {
                        self.emit(x, y, 0.0, -0.5, 0.7, 0.24, 0.24, 0xFFB23E, 0.0);
                    }
                    if slow && self.creatures.len() + 8 < MAX_CREATURES {
                        self.spawn_species(CreatureKind::Demon, x, y, 1);
                    }
                }
                10 => {
                    // Angle Tower: spawns angles and strikes nearby non-angles.
                    let mut best: Option<(usize, f32)> = None;
                    for (ci, c) in self.creatures.iter().enumerate() {
                        if c.hp <= 0.0 || c.kind == CreatureKind::Angle {
                            continue;
                        }
                        let d2 = (c.x - x) * (c.x - x) + (c.y - y) * (c.y - y);
                        if d2 <= 81.0 && best.map_or(true, |b| d2 < b.1) {
                            best = Some((ci, d2));
                        }
                    }
                    if let Some((ci, _)) = best {
                        let tx = self.creatures[ci].x;
                        let ty = self.creatures[ci].y;
                        for k in 0..5 {
                            let t = (k as f32 + 1.0) / 6.0;
                            self.emit(x + (tx - x) * t, y + (ty - y) * t, 0.0, 0.0, 0.5, 0.22, 0.22, 0xFFF2B0, 0.0);
                        }
                        self.creatures[ci].hp -= 7.0;
                        if !self.creatures[ci].traits.immune_stun() {
                            self.creatures[ci].stunned = self.creatures[ci].stunned.max(1.0);
                        }
                    }
                    if slow && self.creatures.len() + 8 < MAX_CREATURES {
                        self.spawn_species(CreatureKind::Angle, x, y, 1);
                    }
                }
                11 => {
                    // Beehive: spawns bees.
                    for _ in 0..2 {
                        let ang = self.rng.f32() * std::f32::consts::TAU;
                        let rad = self.rng.f32().sqrt() * 1.5;
                        self.emit(x + ang.cos() * rad, y + ang.sin() * rad, 0.0, -0.5, 0.6, 0.2, 0.2, 0xFFD23E, -0.1);
                    }
                    if slow && self.creatures.len() + 10 < MAX_CREATURES {
                        self.spawn_species(CreatureKind::Bee, x, y, 3);
                    }
                }
                12 => {
                    // Biomass: infects the ground and makes bioblobs.
                    circle_cells(x, y, 2.5, |j, _x, _y, _d| {
                        if self.terrain[j].is_walkable()
                            && self.structure[j] == Structure::None
                            && self.terrain[j] != Terrain::Corrupted
                            && self.fire[j] == 0
                        {
                            self.set_terrain_raw(j, Terrain::Corrupted);
                        }
                    });
                    for _ in 0..3 {
                        let ang = self.rng.f32() * std::f32::consts::TAU;
                        let rad = self.rng.f32().sqrt() * 2.5;
                        self.emit(x + ang.cos() * rad, y + ang.sin() * rad, 0.0, -0.3, 0.7, 0.24, 0.24, 0xE67EB5, -0.1);
                    }
                    if slow && self.creatures.len() + 8 < MAX_CREATURES {
                        self.spawn_species(CreatureKind::Bioblob, x, y, 1);
                    }
                }
                13 => {
                    // Cybercore: spreads crystal ground and makes assimilators.
                    circle_cells(x, y, 2.5, |j, _x, _y, _d| {
                        if self.terrain[j].is_walkable()
                            && self.structure[j] == Structure::None
                            && self.terrain[j] != Terrain::Crystal
                            && self.fire[j] == 0
                        {
                            self.set_terrain_raw(j, Terrain::Crystal);
                        }
                    });
                    for _ in 0..3 {
                        let ang = self.rng.f32() * std::f32::consts::TAU;
                        let rad = self.rng.f32().sqrt() * 2.5;
                        self.emit(x + ang.cos() * rad, y + ang.sin() * rad, 0.0, -0.3, 0.7, 0.24, 0.24, 0x7FFFD4, -0.1);
                    }
                    if slow && self.creatures.len() + 8 < MAX_CREATURES {
                        self.spawn_species(CreatureKind::Assimilator, x, y, 1);
                    }
                }
                14 => {
                    // Super Pumpkin: makes smaller pumpkins.
                    for _ in 0..3 {
                        let ang = self.rng.f32() * std::f32::consts::TAU;
                        let rad = self.rng.f32().sqrt() * 1.8;
                        self.emit(x + ang.cos() * rad, y + ang.sin() * rad, 0.0, -0.4, 0.7, 0.24, 0.24, 0xFF9A3E, -0.1);
                    }
                    if slow && self.creatures.len() + 10 < MAX_CREATURES {
                        self.spawn_species(CreatureKind::LilPumpkin, x, y, 2);
                    }
                }
                _ => {}
            }
        }
        if slow {
            self.found_evolved_civs();
        }
    }

    /// A monolith pulse: up to 3 nearby animals with an evolved form may
    /// become evolved people. They start with no kingdom.
    fn monolith_evolve(&mut self, x: f32, y: f32) {
        let r = 10.0;
        let mut cands: Vec<usize> = Vec::new();
        for (i, c) in self.creatures.iter().enumerate() {
            if c.hp > 0.0
                && !c.kind.is_person()
                && c.kind.evolved_form().is_some()
                && (c.x - x).abs() <= r
                && (c.y - y).abs() <= r
            {
                cands.push(i);
            }
        }
        if cands.is_empty() {
            return;
        }
        let mut done: Vec<(CreatureKind, CreatureKind, f32, f32)> = Vec::new();
        for _ in 0..3 {
            if cands.is_empty() {
                break;
            }
            let pick = self.rng.index(cands.len());
            let ci = cands.swap_remove(pick);
            if self.creatures[ci].hp <= 0.0 || self.creatures[ci].kind.is_person() {
                continue;
            }
            let from = self.creatures[ci].kind;
            let Some(to) = from.evolved_form() else {
                continue;
            };
            if !self.rng.chance(0.5) {
                continue;
            }
            let race = Race::Evolved(to);
            let name = self.gen_person_name(race);
            let traits = self.roll_traits(true);
            let max_hp = 10.0 * traits.hp_mul();
            let lifespan = ((130.0 + self.rng.f32() * 70.0) * traits.lifespan_mul()
                + traits.lifespan_add())
            .max(1.0);
            let diplo = 1 + self.rng.index(10) as u8;
            let warfare = 1 + self.rng.index(10) as u8;
            let steward = 1 + self.rng.index(10) as u8;
            let intel = 1 + self.rng.index(10) as u8;
            let (cx, cy, cid) = (
                self.creatures[ci].x,
                self.creatures[ci].y,
                self.creatures[ci].id,
            );
            let age = self.creatures[ci].age.max(16.0).min(lifespan * 0.5);
            {
                let c = &mut self.creatures[ci];
                c.kind = to;
                c.name = name;
                c.traits = traits;
                c.max_hp = max_hp;
                c.hp = max_hp;
                c.lifespan = lifespan;
                c.age = age;
                c.role = Role::Civilian;
                c.weapon = Weapon::Fists;
                c.kingdom = 0;
                c.city = NO_CITY;
                c.clan = 0;
                c.culture = 0;
                c.religion = 0;
                c.language = 0;
                c.family = 0;
                c.subspecies = 0;
                c.phenotype = 0;
                c.generation = 0;
                c.parent_a = 0;
                c.parent_b = 0;
                c.partner = 0;
                c.gear = u16::MAX;
                c.diplo = diplo;
                c.warfare = warfare;
                c.steward = steward;
                c.intel = intel;
            }
            let sub = self.assign_subspecies(to, cx, cy);
            let ph = self.pick_spawn_phenotype(sub, to, cid);
            let c = &mut self.creatures[ci];
            c.subspecies = sub;
            c.phenotype = ph;
            done.push((from, to, cx, cy));
        }
        for (from, to, ex, ey) in done {
            self.add_text(ex, ey - 0.8, format!("{}!", to.info().name), 0xF2C14E);
            self.log.push(LogEntry {
                text: format!(
                    "MONOLITH EVOLVES {} INTO {}",
                    from.info().name,
                    to.info().name
                ),
                color: LOG_GOLD,
            });
        }
    }

    /// Free people of one race gather and found their own kingdom.
    fn found_evolved_civs(&mut self) {
        let mut counts: Vec<(Race, usize, f32, f32)> = Vec::new();
        for c in &self.creatures {
            if c.hp > 0.0 && c.kingdom == 0 && c.city == NO_CITY && c.kind.is_person() {
                if let Some(race) = c.kind.race() {
                    if let Some(g) = counts.iter_mut().find(|(er, _, _, _)| *er == race) {
                        g.1 += 1;
                    } else {
                        counts.push((race, 1, c.x, c.y));
                    }
                }
            }
        }
        for (race, n, x, y) in counts {
            if n < 2 {
                continue;
            }
            if matches!(race, Race::Evolved(_))
                && self.kingdoms.iter().any(|kd| kd.alive && kd.race == race)
            {
                continue;
            }
            if self.kingdoms.iter().filter(|kd| kd.alive).count() >= MAX_KINGDOMS {
                continue;
            }
            if self.cities.iter().filter(|c| c.alive).count() >= MAX_CITIES - 1 {
                continue;
            }
            let ix = x.floor() as i32;
            let iy = y.floor() as i32;
            let Some(ci) = self.found_city(ix, iy, race, None, false, 8) else {
                continue;
            };
            let kid = self.cities[ci].kingdom;
            let cname = self.cities[ci].name.clone();
            let (cul, rel, lang, clan) = {
                let kd = &self.kingdoms[kid as usize];
                (kd.culture, kd.religion, kd.language, kd.clan)
            };
            let mut joined = 0u32;
            for c in &mut self.creatures {
                if c.hp > 0.0
                    && c.kingdom == 0
                    && c.city == NO_CITY
                    && c.kind.race() == Some(race)
                    && (c.x - x).abs() <= 24.0
                    && (c.y - y).abs() <= 24.0
                {
                    c.kingdom = kid;
                    c.city = ci;
                    c.role = Role::Civilian;
                    c.culture = cul;
                    c.religion = rel;
                    c.language = lang;
                    c.clan = clan;
                    joined += 1;
                }
            }
            self.cities[ci].pop += joined;
            let cx = self.cities[ci].cx as f32 + 0.5;
            let cy = self.cities[ci].cy as f32 + 0.5;
            let plural = race.plural();
            self.log.push(LogEntry {
                text: format!("{} FOUND {}!", plural, cname),
                color: LOG_GOLD,
            });
            self.add_text(cx, cy, format!("{} FOUNDED", cname), 0xF2C14E);
        }
    }

    fn find_water_near(&self, cx: usize, cy: usize, max_r: i32) -> Option<(f32, f32)> {
        for r in 1..=max_r {
            for dy in -r..=r {
                for dx in -r..=r {
                    if dx.abs() != r && dy.abs() != r {
                        continue;
                    }
                    let x = cx as i32 + dx;
                    let y = cy as i32 + dy;
                    if in_bounds(x, y)
                        && self.terrain[y as usize * world_w() + x as usize].is_water()
                    {
                        return Some((x as f32 + 0.5, y as f32 + 0.5));
                    }
                }
            }
        }
        None
    }

    fn water_cell(&self, x: i32, y: i32) -> bool {
        in_bounds(x, y) && self.terrain[y as usize * world_w() + x as usize].is_water()
    }

    fn water_at(&self, x: f32, y: f32) -> bool {
        if x < 0.0 || y < 0.0 {
            return false;
        }
        self.water_cell(x.floor() as i32, y.floor() as i32)
    }

    /// The water cell a boat must reach for a trip that ends at (tx, ty).
    fn boat_goal(&self, tx: f32, ty: f32) -> Option<(f32, f32)> {
        let cx = tx.floor() as i32;
        let cy = ty.floor() as i32;
        if self.water_cell(cx, cy) {
            return Some((cx as f32 + 0.5, cy as f32 + 0.5));
        }
        if cx < 0 || cy < 0 {
            return None;
        }
        self.find_water_near(cx as usize, cy as usize, 10)
    }

    /// Find a water-only route from (fx, fy) to (gx, gy).
    /// Returns the cell centers to sail through, or None when no water route exists.
    fn boat_path(&self, fx: f32, fy: f32, gx: f32, gy: f32) -> Option<Vec<(f32, f32)>> {
        let w = world_w();
        let from = ((fx.floor() as i32), (fy.floor() as i32));
        let to = ((gx.floor() as i32), (gy.floor() as i32));
        if !self.water_cell(from.0, from.1) || !self.water_cell(to.0, to.1) {
            return None;
        }
        if from == to {
            return Some(Vec::new());
        }
        let n = world_n();
        let start = from.1 as usize * w + from.0 as usize;
        let goal = to.1 as usize * w + to.0 as usize;
        let mut prev = vec![u32::MAX; n];
        let mut queue = std::collections::VecDeque::new();
        prev[start] = start as u32;
        queue.push_back(start);
        let dirs: [(i32, i32); 8] = [
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (1, 1),
            (1, -1),
            (-1, 1),
            (-1, -1),
        ];
        while let Some(i) = queue.pop_front() {
            if i == goal {
                break;
            }
            let x = (i % w) as i32;
            let y = (i / w) as i32;
            for &(dx, dy) in &dirs {
                let nx = x + dx;
                let ny = y + dy;
                if !self.water_cell(nx, ny) {
                    continue;
                }
                // Do not cut a diagonal corner across land.
                if dx != 0 && dy != 0 && !(self.water_cell(x + dx, y) && self.water_cell(x, y + dy)) {
                    continue;
                }
                let j = ny as usize * w + nx as usize;
                if prev[j] != u32::MAX {
                    continue;
                }
                prev[j] = i as u32;
                queue.push_back(j);
            }
        }
        if prev[goal] == u32::MAX {
            return None;
        }
        let mut cells = Vec::new();
        let mut cur = goal;
        loop {
            cells.push(cur);
            if prev[cur] as usize == cur {
                break;
            }
            cur = prev[cur] as usize;
        }
        cells.reverse();
        Some(
            cells[1..]
                .iter()
                .map(|&i| ((i % w) as f32 + 0.5, (i / w) as f32 + 0.5))
                .collect(),
        )
    }

    /// Pick the next trip for a boat: (mission, target cell, target city).
    fn pick_boat_order(&mut self, city: usize, kind: BoatKind) -> Option<(u8, (f32, f32), i16)> {
        let c = &self.cities[city];
        let k = c.kingdom;
        let (cx, cy) = (c.cx, c.cy);
        if !self.kingdoms.get(k as usize).map_or(false, |kd| kd.alive) {
            return None;
        }
        if kind == BoatKind::Transport {
            let enemies: Vec<usize> = self
                .cities
                .iter()
                .enumerate()
                .filter(|(_, c2)| {
                    c2.alive
                        && c2.kingdom != k
                        && self.kingdom_alive(c2.kingdom)
                        && Game::is_at_war(&self.wars, k, c2.kingdom)
                })
                .map(|(i, _)| i)
                .collect();
            if !enemies.is_empty() && self.rng.chance(0.6) {
                let tci = enemies[self.rng.index(enemies.len())];
                let (tx, ty) = (
                    self.cities[tci].cx as f32 + 0.5,
                    self.cities[tci].cy as f32 + 0.5,
                );
                return Some((3, (tx, ty), tci as i16));
            }
            let own_cities = self
                .cities
                .iter()
                .filter(|c2| c2.alive && c2.kingdom == k)
                .count();
            let all_cities = self.cities.iter().filter(|c2| c2.alive).count();
            if self.laws.get(Law::Expansion)
                && own_cities < 5
                && all_cities < MAX_CITIES - 1
            {
                for _ in 0..40 {
                    let ang = self.rng.f32() * std::f32::consts::TAU;
                    let rad = 10.0 + self.rng.f32() * 16.0;
                    let x = (cx as f32 + 0.5 + ang.cos() * rad).floor() as i32;
                    let y = (cy as f32 + 0.5 + ang.sin() * rad).floor() as i32;
                    if x < 5
                        || y < 5
                        || x >= world_w() as i32 - 5
                        || y >= world_h() as i32 - 5
                    {
                        continue;
                    }
                    let i = y as usize * world_w() + x as usize;
                    if !self.terrain[i].is_water() {
                        continue;
                    }
                    let mut land = false;
                    for dy in -3..=3 {
                        for dx in -3..=3 {
                            let nx = x + dx;
                            let ny = y + dy;
                            if in_bounds(nx, ny) {
                                let j = ny as usize * world_w() + nx as usize;
                                if self.terrain[j].is_buildable()
                                    && self.owner[j] == 0
                                    && self.city_grid[j] == 0
                                {
                                    land = true;
                                }
                            }
                        }
                    }
                    if !land {
                        continue;
                    }
                    let mut too_close = false;
                    for c2 in &self.cities {
                        if c2.alive
                            && (c2.cx as f32 - x as f32).powi(2)
                                + (c2.cy as f32 - y as f32).powi(2)
                                < 100.0
                        {
                            too_close = true;
                            break;
                        }
                    }
                    if too_close {
                        continue;
                    }
                    return Some((2, (x as f32 + 0.5, y as f32 + 0.5), -1));
                }
            }
            return None;
        }
        if kind == BoatKind::Trade {
            let others: Vec<usize> = self
                .cities
                .iter()
                .enumerate()
                .filter(|(j, c2)| *j != city && c2.alive && c2.kingdom == k)
                .map(|(i, _)| i)
                .collect();
            if !others.is_empty() {
                let tci = others[self.rng.index(others.len())];
                let (tx, ty) = (
                    self.cities[tci].cx as f32 + 0.5,
                    self.cities[tci].cy as f32 + 0.5,
                );
                return Some((1, (tx, ty), tci as i16));
            }
        }
        for _ in 0..30 {
            let ang = self.rng.f32() * std::f32::consts::TAU;
            let rad = 4.0 + self.rng.f32() * 10.0;
            let x = (cx as f32 + 0.5 + ang.cos() * rad).floor() as i32;
            let y = (cy as f32 + 0.5 + ang.sin() * rad).floor() as i32;
            if in_bounds(x, y)
                && self.terrain[y as usize * world_w() + x as usize].is_water()
            {
                return Some((0, (x as f32 + 0.5, y as f32 + 0.5), -1));
            }
        }
        None
    }

    fn sfx(&mut self, id: u8) {
        if self.sfx.len() < 24 {
            self.sfx.push(id);
        }
    }

    fn land_reachable(&self, x0: f32, y0: f32, x1: f32, y1: f32) -> bool {
        let dx = x1 - x0;
        let dy = y1 - y0;
        let d = (dx * dx + dy * dy).sqrt();
        let steps = (d * 2.0).ceil().max(1.0) as i32;
        for s in 0..=steps {
            let f = s as f32 / steps as f32;
            let x = (x0 + dx * f).floor() as i32;
            let y = (y0 + dy * f).floor() as i32;
            if !in_bounds(x, y) {
                return false;
            }
            let t = self.terrain[y as usize * world_w() + x as usize];
            if matches!(t, Terrain::DeepWater | Terrain::Water) {
                return false;
            }
        }
        true
    }

    fn update_weather(&mut self, dt: f32) {
        self.weather_timer -= dt;
        if self.weather_timer <= 0.0 {
            self.weather_timer = 40.0 + self.rng.f32() * 40.0;
            let cold = matches!(self.season_index(), 2 | 3);
            let roll = self.rng.f32();
            let next = if cold {
                if roll < 0.5 {
                    Weather::Snow
                } else if roll < 0.8 {
                    Weather::Rain
                } else {
                    Weather::Clear
                }
            } else if roll < 0.16 {
                Weather::Storm
            } else if roll < 0.5 {
                Weather::Rain
            } else if roll < 0.58 {
                Weather::Snow
            } else {
                Weather::Clear
            };
            if next != self.weather {
                self.weather = next;
                let txt = match next {
                    Weather::Rain => "RAIN FALLS OVER THE WORLD",
                    Weather::Storm => "A STORM BREAKS OVER THE WORLD",
                    Weather::Snow => "SNOW BLANKETS THE WORLD",
                    Weather::Clear => "",
                };
                if !txt.is_empty() {
                    self.log.push(LogEntry {
                        text: String::from(txt),
                        color: LOG_INFO,
                    });
                    self.sfx(SFX_WEATHER);
                }
            }
        }
        if matches!(self.weather, Weather::Rain | Weather::Storm) && self.tick_count % 6 == 0 {
            let n = world_n();
            for _ in 0..48 {
                let i = self.rng.index(n);
                if self.fire[i] > 0 && self.rng.chance(0.5) {
                    self.fire[i] = self.fire[i].saturating_sub(18);
                }
            }
        }
        if self.weather == Weather::Storm && self.tick_count % 110 == 0 && self.rng.chance(0.6) {
            let x = self.rng.range(2, world_w() as i32 - 2);
            let y = self.rng.range(2, world_h() as i32 - 2);
            self.apply_lightning(x as f32 + 0.5, y as f32 + 0.5);
            self.sfx(SFX_THUNDER);
            self.shake = self.shake.max(0.15);
        }
    }

    fn update_damage(&mut self, dt: f32) {
        if self.tick_count % 20 != 0 {
            return;
        }
        for i in 0..world_n() {
            if self.damage[i] == 0 {
                continue;
            }
            let st = self.structure[i];
            if matches!(st, Structure::None | Structure::Ruin) {
                self.damage[i] = 0;
                continue;
            }
            if self.fire[i] == 0 && self.city_grid[i] > 0 && self.rng.chance(0.06 * dt * 20.0) {
                self.damage[i] -= 1;
            }
        }
    }

    fn spawn_army_from(&mut self, hc: usize) -> bool {
        if hc >= self.cities.len() || !self.cities[hc].alive {
            return false;
        }
        let k = self.cities[hc].kingdom;
        if !self.kingdom_alive(k) || !self.kingdom_at_war(k) {
            return false;
        }
        if self.armies.iter().filter(|a| a.kingdom == k).count() >= 2 {
            return false;
        }
        let pop = self.cities[hc].pop;
        if pop < 5 {
            return false;
        }
        let cx = self.cities[hc].cx as f32 + 0.5;
        let cy = self.cities[hc].cy as f32 + 0.5;
        let mut best: Option<(usize, f32)> = None;
        for (ci, c) in self.cities.iter().enumerate() {
            if !c.alive || c.kingdom == k || !self.kingdom_alive(c.kingdom) {
                continue;
            }
            if !Game::is_at_war(&self.wars, k, c.kingdom) {
                continue;
            }
            let ex = c.cx as f32 + 0.5;
            let ey = c.cy as f32 + 0.5;
            let d = (ex - cx) * (ex - cx) + (ey - cy) * (ey - cy);
            if d > 170.0 * 170.0 {
                continue;
            }
            if !self.land_reachable(cx, cy, ex, ey) {
                continue;
            }
            if best.map_or(true, |(_, bd)| d < bd) {
                best = Some((ci, d));
            }
        }
        let Some((tc, _)) = best else {
            return false;
        };
        let barracks = self.cities[hc].amenities[AMEN_BARRACKS] as u32;
        let mut soldiers = 6 + pop / 5 + barracks * 4;
        if self.laws.get(Law::Armies) {
            soldiers += 4;
        }
        let soldiers = soldiers.min(28) as u16;
        let ek = self.cities[tc].kingdom;
        let tx = self.cities[tc].cx as f32 + 0.5;
        let ty = self.cities[tc].cy as f32 + 0.5;
        self.army_seq = self.army_seq.wrapping_add(1).max(1);
        let id = self.army_seq;
        let banner = (id % 6) as u8;
        let suffixes = ["VANGUARD", "LEGION", "HOST", "GUARD", "BANNER", "WARBAND"];
        let army_name = format!(
            "{} {}",
            self.cities[hc].name,
            suffixes[(id as usize) % suffixes.len()]
        );
        // Pick a captain from the home city. Promote a civilian if no soldier
        // is free, so every new army has a named leader.
        let king_id = self.kingdoms[k as usize].king;
        let mut cap_idx = self.creatures.iter().position(|c| {
            c.hp > 0.0 && c.kind.is_person() && c.city == hc && c.kingdom == k && c.role == Role::Soldier
        });
        if cap_idx.is_none() {
            cap_idx = self.creatures.iter().position(|c| {
                c.hp > 0.0
                    && c.kind.is_person()
                    && c.city == hc
                    && c.kingdom == k
                    && c.id != king_id
            });
        }
        let mut captain = 0u64;
        if let Some(idx) = cap_idx {
            let cr = &mut self.creatures[idx];
            if cr.role != Role::Soldier {
                cr.role = Role::Soldier;
                cr.weapon = weapon_for(cr.kind, Role::Soldier);
                let mul = cr.traits.hp_mul();
                cr.max_hp = 18.0 * mul;
                cr.hp = cr.hp.min(cr.max_hp);
            }
            captain = cr.id;
        }
        self.armies.push(Army {
            id,
            kingdom: k,
            city: hc,
            target_city: tc as i16,
            target_kingdom: ek,
            x: cx,
            y: cy,
            tx,
            ty,
            soldiers,
            loss: 0.0,
            timer: 0.0,
            phase: 0,
            name: army_name.clone(),
            captain,
            banner,
        });
        let kn = self.kingdoms[k as usize].name.clone();
        let tn = self.cities[tc].name.clone();
        self.log.push(LogEntry {
            text: format!("{} OF {} MARCHES ON {}", army_name, kn, tn),
            color: LOG_WAR,
        });
        self.sfx(SFX_ARMY);
        true
    }

    fn update_armies(&mut self, dt: f32) {
        // Give armies a new captain when the old one falls.
        for i in 0..self.armies.len() {
            let cap = self.armies[i].captain;
            let alive = cap != 0
                && self
                    .creatures
                    .iter()
                    .any(|c| c.id == cap && c.hp > 0.0);
            if !alive {
                let hc = self.armies[i].city;
                let k = self.armies[i].kingdom;
                let new_cap = self
                    .creatures
                    .iter()
                    .filter(|c| {
                        c.hp > 0.0
                            && c.kind.is_person()
                            && c.city == hc
                            && c.kingdom == k
                    })
                    .map(|c| c.id)
                    .next()
                    .unwrap_or(0);
                if new_cap != 0 {
                    self.armies[i].captain = new_cap;
                }
            }
        }
        // Raise new armies while a kingdom is at war.
        if self.tick_count % 45 == 0 && self.armies.len() < 10 {
            let homes: Vec<usize> = self
                .cities
                .iter()
                .enumerate()
                .filter(|(ci, c)| {
                    c.alive
                        && c.kingdom != 0
                        && c.pop >= 5
                        && self.kingdom_at_war(c.kingdom)
                        && !self.armies.iter().any(|a| a.city == *ci)
                })
                .map(|(i, _)| i)
                .collect();
            for hc in homes {
                if self.armies.len() >= 10 {
                    break;
                }
                if self.rng.chance(0.55) {
                    self.spawn_army_from(hc);
                }
            }
        }
        // Enemy armies that meet on the road fight.
        let n = self.armies.len();
        for a in 0..n {
            for b in (a + 1)..n {
                let (ka, kb) = (self.armies[a].kingdom, self.armies[b].kingdom);
                if ka == kb || !Game::is_at_war(&self.wars, ka, kb) {
                    continue;
                }
                let dx = self.armies[a].x - self.armies[b].x;
                let dy = self.armies[a].y - self.armies[b].y;
                if dx * dx + dy * dy > 3.4 * 3.4 {
                    continue;
                }
                let sa = self.armies[a].soldiers as f32;
                let sb = self.armies[b].soldiers as f32;
                let mut la = self.armies[a].loss + (1.0 + sb * 0.12) * dt;
                let mut lb = self.armies[b].loss + (1.0 + sa * 0.12) * dt;
                while la >= 1.0 && self.armies[a].soldiers > 0 {
                    self.armies[a].soldiers -= 1;
                    la -= 1.0;
                }
                while lb >= 1.0 && self.armies[b].soldiers > 0 {
                    self.armies[b].soldiers -= 1;
                    lb -= 1.0;
                }
                self.armies[a].loss = la;
                self.armies[b].loss = lb;
                if self.rng.chance(0.3) {
                    let mx = (self.armies[a].x + self.armies[b].x) * 0.5;
                    let my = (self.armies[a].y + self.armies[b].y) * 0.5;
                    let col = [0xFFE27A, 0xFFFFFF, 0xFF9A5A][self.rng.index(3)];
                    let vx = self.rng.range_f32(-0.6, 0.6);
                    let vy = self.rng.range_f32(-1.2, -0.4);
                    self.emit(mx, my, vx, vy, 0.3, 0.3, 0.3, col, 0.0);
                }
            }
        }
        let before = self.armies.len();
        self.armies.retain(|a| a.soldiers > 0);
        if self.armies.len() < before {
            self.log.push(LogEntry {
                text: String::from("AN ARMY IS DESTROYED IN BATTLE"),
                color: LOG_WAR,
            });
            self.sfx(SFX_BOOM);
        }
        // March, besiege and return home.
        let mut i = 0;
        while i < self.armies.len() {
            let k = self.armies[i].kingdom;
            let home = self.armies[i].city;
            if !self.kingdom_alive(k) || home >= self.cities.len() || !self.cities[home].alive {
                self.armies.swap_remove(i);
                continue;
            }
            let mut phase = self.armies[i].phase;
            let tc_raw = self.armies[i].target_city;
            let mut tx = self.armies[i].tx;
            let mut ty = self.armies[i].ty;
            if phase != 3 {
                let target_ok = tc_raw >= 0
                    && (tc_raw as usize) < self.cities.len()
                    && self.cities[tc_raw as usize].alive
                    && self.cities[tc_raw as usize].kingdom != k
                    && Game::is_at_war(&self.wars, k, self.cities[tc_raw as usize].kingdom);
                if !target_ok {
                    phase = 3;
                } else {
                    let c = &self.cities[tc_raw as usize];
                    tx = c.cx as f32 + 0.5;
                    ty = c.cy as f32 + 0.5;
                }
            }
            if phase == 3 {
                tx = self.cities[home].cx as f32 + 0.5;
                ty = self.cities[home].cy as f32 + 0.5;
            }
            let ax = self.armies[i].x;
            let ay = self.armies[i].y;
            let dx = tx - ax;
            let dy = ty - ay;
            let dist = (dx * dx + dy * dy).sqrt();
            if phase == 0 {
                self.armies[i].timer += dt;
                if self.armies[i].timer >= 1.4 {
                    phase = 1;
                    self.armies[i].timer = 0.0;
                }
            } else if phase == 1 {
                if dist <= 2.0 {
                    phase = 2;
                    self.armies[i].timer = 0.0;
                } else {
                    let step = (1.75 * dt).min(dist);
                    let nx = ax + dx / dist * step;
                    let ny = ay + dy / dist * step;
                    let ix = nx.floor() as i32;
                    let iy = ny.floor() as i32;
                    let blocked = !in_bounds(ix, iy)
                        || matches!(
                            self.terrain[iy as usize * world_w() + ix as usize],
                            Terrain::DeepWater | Terrain::Water
                        );
                    if blocked {
                        self.armies[i].timer += dt;
                        if self.armies[i].timer > 6.0 {
                            phase = 3;
                            self.armies[i].target_city = -1;
                            self.armies[i].timer = 0.0;
                        }
                    } else {
                        self.armies[i].x = nx;
                        self.armies[i].y = ny;
                    }
                }
            } else if phase == 2 {
                if tc_raw < 0 || (tc_raw as usize) >= self.cities.len() || !self.cities[tc_raw as usize].alive {
                    phase = 3;
                    self.armies[i].target_city = -1;
                } else {
                    let tc = tc_raw as usize;
                    let defense = 0.35 + self.cities[tc].amenities[AMEN_BARRACKS] as f32 * 0.08;
                    let mut loss = self.armies[i].loss + defense * dt;
                    while loss >= 1.0 && self.armies[i].soldiers > 0 {
                        self.armies[i].soldiers -= 1;
                        loss -= 1.0;
                    }
                    self.armies[i].loss = loss;
                    let mut captured = false;
                    {
                        let c = &mut self.cities[tc];
                        if c.capture_by != k {
                            c.capture_by = k;
                            c.capture_progress = 0.0;
                        }
                        c.capture_progress += dt * 0.05;
                        c.loyalty = (c.loyalty - dt * 2.0).max(0.0);
                        if c.capture_progress >= 1.0 {
                            captured = true;
                        }
                    }
                    if self.rng.chance(dt * 1.2) {
                        let cx = self.cities[tc].cx as f32 + 0.5;
                        let cy = self.cities[tc].cy as f32 + 0.5;
                        let col = [0xFFB23E, 0xFF7A2E, 0xFFE27A][self.rng.index(3)];
                        let vx = self.rng.range_f32(-0.5, 0.5);
                        let vy = self.rng.range_f32(-1.0, -0.3);
                        self.emit(cx, cy, vx, vy, 0.35, 0.3, 0.3, col, 0.0);
                    }
                    if captured {
                        self.capture_city(tc, k);
                        phase = 3;
                        self.armies[i].target_city = -1;
                        self.armies[i].timer = 0.0;
                    } else if self.armies[i].soldiers < 3 && self.rng.chance(dt * 0.5) {
                        phase = 3;
                        self.armies[i].target_city = -1;
                        self.armies[i].timer = 0.0;
                    }
                }
            }
            if self.armies[i].phase != 3 && phase == 3 {
                let hx = self.cities[home].cx as f32 + 0.5;
                let hy = self.cities[home].cy as f32 + 0.5;
                tx = hx;
                ty = hy;
            }
            self.armies[i].tx = tx;
            self.armies[i].ty = ty;
            self.armies[i].phase = phase;
            if self.armies[i].soldiers == 0 {
                self.armies.swap_remove(i);
                continue;
            }
            if phase == 3 && dist <= 1.7 {
                let kn = self.kingdoms[k as usize].name.clone();
                self.log.push(LogEntry {
                    text: format!("{} ARMY RETURNS HOME", kn),
                    color: LOG_INFO,
                });
                self.armies.swap_remove(i);
                continue;
            }
            i += 1;
        }
    }

    fn update_bandits(&mut self, dt: f32) {
        // Armies clear camps they pass.
        for ai in 0..self.armies.len() {
            let (ax, ay) = (self.armies[ai].x, self.armies[ai].y);
            let sa = self.armies[ai].soldiers as f32;
            for bi in 0..self.bandits.len() {
                let dx = self.bandits[bi].x - ax;
                let dy = self.bandits[bi].y - ay;
                if dx * dx + dy * dy <= 9.0 {
                    self.bandits[bi].hp -= dt * (1.5 + sa.min(8.0) * 0.5);
                }
            }
        }
        // Environment and raids.
        let mut i = 0;
        while i < self.bandits.len() {
            let (x, y) = (self.bandits[i].x, self.bandits[i].y);
            let ix = x.floor() as i32;
            let iy = y.floor() as i32;
            if in_bounds(ix, iy) {
                let ti = iy as usize * world_w() + ix as usize;
                let t = self.terrain[ti];
                if matches!(t, Terrain::Lava | Terrain::DeepWater | Terrain::Water | Terrain::Ash) {
                    self.bandits[i].hp -= dt * 4.0;
                }
                if self.fire[ti] > 0 {
                    self.bandits[i].hp -= dt * 2.5;
                }
                if self.city_grid[ti] > 0 {
                    self.bandits[i].hp -= dt * 0.6;
                }
            } else {
                self.bandits[i].hp -= dt * 4.0;
            }
            if self.bandits[i].hp <= 0.0 || self.bandits[i].members == 0 {
                let nx = self.bandits[i].x;
                let ny = self.bandits[i].y;
                self.bandits.swap_remove(i);
                self.add_text(nx, ny, "CAMP GONE", LOG_GOOD);
                self.sfx(SFX_GOOD);
                continue;
            }
            self.bandits[i].timer -= dt;
            if self.bandits[i].timer <= 0.0 {
                self.bandits[i].timer = 22.0 + self.rng.f32() * 18.0;
                let cx = self.bandits[i].x;
                let cy = self.bandits[i].y;
                let mut target: Option<usize> = None;
                let mut best = 30.0f32 * 30.0f32;
                for (ci, c) in self.cities.iter().enumerate() {
                    if !c.alive {
                        continue;
                    }
                    let dx = c.cx as f32 + 0.5 - cx;
                    let dy = c.cy as f32 + 0.5 - cy;
                    let d = dx * dx + dy * dy;
                    if d < best {
                        best = d;
                        target = Some(ci);
                    }
                }
                if let Some(ci) = target {
                    let members = self.bandits[i].members as f32;
                    let steal = self.cities[ci].gold.min(3.0 + members * 0.8);
                    self.cities[ci].gold -= steal;
                    self.cities[ci].food = (self.cities[ci].food - 2.0).max(0.0);
                    self.cities[ci].loyalty = (self.cities[ci].loyalty - 3.0).max(0.0);
                    let cname = self.cities[ci].name.clone();
                    let tx = self.cities[ci].cx as f32 + 0.5;
                    let ty = self.cities[ci].cy as f32 + 0.5;
                    self.add_text(tx, ty - 1.0, format!("-{:.0} GOLD", steal), LOG_WAR);
                    self.add_text(cx, cy - 1.0, "RAID!", LOG_WAR);
                    for _ in 0..6 {
                        let col = [0xFFB23E, 0x8A5A32, 0xE05A4A][self.rng.index(3)];
                        let vx = self.rng.range_f32(-1.2, 1.2);
                        let vy = self.rng.range_f32(-1.6, -0.4);
                        self.emit(tx, ty, vx, vy, 0.4, 0.3, 0.3, col, 0.0);
                    }
                    self.log.push(LogEntry {
                        text: format!("BANDITS RAID {}", cname),
                        color: LOG_WAR,
                    });
                    self.sfx(SFX_BANDIT);
                    // Hurt one defender.
                    if let Some(cr) = self.creatures.iter_mut().find(|c| c.hp > 0.0 && c.city == ci && c.kind.is_person()) {
                        cr.hp -= 5.0;
                    }
                }
            }
            i += 1;
        }
        // Sometimes a new camp appears in the wild.
        self.bandit_timer -= dt;
        if self.bandit_timer <= 0.0 {
            self.bandit_timer = 45.0 + self.rng.f32() * 40.0;
            if self.bandits.len() < 5 && self.rng.chance(0.55) {
                for _ in 0..100 {
                    let x = self.rng.range(3, world_w() as i32 - 3);
                    let y = self.rng.range(3, world_h() as i32 - 3);
                    let ti = y as usize * world_w() + x as usize;
                    if !self.terrain[ti].is_walkable()
                        || self.owner[ti] != 0
                        || self.city_grid[ti] != 0
                        || self.structure[ti] != Structure::None
                    {
                        continue;
                    }
                    let mut near_city = false;
                    for dy in -4..=4i32 {
                        for dx in -4..=4i32 {
                            let nx = x + dx;
                            let ny = y + dy;
                            if in_bounds(nx, ny) && self.city_grid[ny as usize * world_w() + nx as usize] != 0 {
                                near_city = true;
                            }
                        }
                    }
                    if near_city {
                        continue;
                    }
                    self.bandit_seq = self.bandit_seq.wrapping_add(1).max(1);
                    let id = self.bandit_seq;
                    let members = 5 + self.rng.range(0, 6) as u16;
                    self.bandits.push(BanditCamp {
                        id,
                        x: x as f32 + 0.5,
                        y: y as f32 + 0.5,
                        members,
                        hp: 26.0,
                        timer: 14.0,
                    });
                    self.log.push(LogEntry {
                        text: String::from("BANDITS PITCH A CAMP IN THE WILDS"),
                        color: LOG_WAR,
                    });
                    self.sfx(SFX_BANDIT);
                    break;
                }
            }
        }
    }

    fn update_rebels(&mut self, dt: f32) {
        self.rebel_timer -= dt;
        if self.rebel_timer > 0.0 {
            return;
        }
        self.rebel_timer = 3.0;
        if !self.laws.get(Law::Rebellions) {
            return;
        }
        let targets: Vec<(usize, u16)> = self
            .cities
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                c.alive
                    && !c.capital
                    && c.kingdom != 0
                    && c.loyalty < 18.0
                    && c.pop >= 4
                    && self.kingdom_alive(c.kingdom)
                    && self.cities.iter().filter(|o| o.alive && o.kingdom == c.kingdom).count() >= 2
            })
            .map(|(ci, c)| (ci, c.kingdom))
            .collect();
        for (ci, old_k) in targets {
            if !self.rng.chance(0.08) {
                continue;
            }
            let alive_before = self.kingdoms.iter().filter(|k| k.alive).count();
            self.rebel_city(ci);
            let new_k = self.cities[ci].kingdom;
            let alive_after = self.kingdoms.iter().filter(|k| k.alive).count();
            if new_k != old_k && alive_after > alive_before && self.kingdom_alive(new_k) {
                if !Game::is_at_war(&self.wars, new_k, old_k) {
                    self.start_war(new_k, old_k);
                }
                self.spawn_army_from(ci);
            }
        }
    }

    fn update_boats(&mut self, dt: f32) {
        if !self.laws.get(Law::Trading) {
            self.boats.clear();
            return;
        }
        let mut i = 0;
        while i < self.boats.len() {
            let (k, city, kind, mission, tcity, bx, by, tx, ty, timer) = {
                let b = &self.boats[i];
                (
                    b.kingdom, b.city, b.kind, b.mission, b.target_city, b.x, b.y, b.tx, b.ty,
                    b.timer,
                )
            };
            if !self.kingdom_alive(k) || city >= self.cities.len() || !self.cities[city].alive {
                self.boats.swap_remove(i);
                continue;
            }
            // A boat cannot stay on land. Remove it if the shore moved under it.
            if !self.water_at(bx, by) {
                self.boats.swap_remove(i);
                continue;
            }
            let step = 1.6 * dt;
            let mut done = false;
            let mut nx = bx;
            let mut ny = by;
            let mut path = std::mem::take(&mut self.boats[i].path);
            if path.is_empty() {
                // Plan a water-only route to the water cell for this trip.
                match self.boat_goal(tx, ty) {
                    Some((gx, gy)) => {
                        let d = ((gx - bx).powi(2) + (gy - by).powi(2)).sqrt();
                        if d <= 0.6 {
                            done = true;
                        } else {
                            match self.boat_path(bx, by, gx, gy) {
                                Some(p) => path = p,
                                None => {
                                    // No water route: drop the boat.
                                    self.boats.swap_remove(i);
                                    continue;
                                }
                            }
                        }
                    }
                    None => {
                        self.boats.swap_remove(i);
                        continue;
                    }
                }
            }
            let mut remaining = step;
            while remaining > 0.0 && !path.is_empty() {
                let (wx, wy) = path[0];
                let dx = wx - nx;
                let dy = wy - ny;
                let d = (dx * dx + dy * dy).sqrt();
                if d <= remaining {
                    nx = wx;
                    ny = wy;
                    remaining -= d;
                    path.remove(0);
                } else {
                    nx += dx / d * remaining;
                    ny += dy / d * remaining;
                    remaining = 0.0;
                }
            }
            if !done && path.is_empty() {
                done = true;
            }
            let ntimer = timer + dt;
            {
                let b = &mut self.boats[i];
                b.x = nx;
                b.y = ny;
                b.path = path;
                b.timer = ntimer;
            }
            if done || ntimer > 45.0 {
                match mission {
                    0 => {
                        self.cities[city].food = (self.cities[city].food + 2.5).min(40.0);
                        self.cities[city].gold = (self.cities[city].gold + 0.5).min(300.0);
                    }
                    1 => {
                        self.cities[city].gold = (self.cities[city].gold + 6.0).min(300.0);
                        self.cities[city].food = (self.cities[city].food + 1.0).min(40.0);
                        if tcity >= 0
                            && (tcity as usize) < self.cities.len()
                            && self.cities[tcity as usize].alive
                        {
                            self.cities[tcity as usize].gold =
                                (self.cities[tcity as usize].gold + 4.0).min(300.0);
                        }
                    }
                    2 => {
                        let race = self.kingdoms[k as usize].race;
                        let lx = tx.floor() as i32;
                        let ly = ty.floor() as i32;
                        if let Some(ci) = self.found_city(lx, ly, race, Some(k), false, 3) {
                            let cname = self.cities[ci].name.clone();
                            self.cities[ci].loyalty = 55.0;
                            for _ in 0..2 {
                                self.add_creature(
                                    race.kind(),
                                    tx,
                                    ty,
                                    k,
                                    ci,
                                    Role::Civilian,
                                    20.0,
                                );
                            }
                            self.log.push(LogEntry {
                                text: format!("SETTLERS FOUND {}", cname),
                                color: LOG_GOLD,
                            });
                        }
                    }
                    3 => {
                        if tcity >= 0
                            && (tcity as usize) < self.cities.len()
                            && self.cities[tcity as usize].alive
                        {
                            let enemy = self.cities[tcity as usize].kingdom;
                            if enemy != k && Game::is_at_war(&self.wars, k, enemy) {
                                let race = self.kingdoms[k as usize].race;
                                for _ in 0..3 {
                                    let ang = self.rng.f32() * std::f32::consts::TAU;
                                    let cx = tx + ang.cos() * 2.2;
                                    let cy = ty + ang.sin() * 2.2;
                                    self.add_creature(
                                        race.kind(),
                                        cx,
                                        cy,
                                        k,
                                        city,
                                        Role::Soldier,
                                        22.0,
                                    );
                                }
                                let en = self.cities[tcity as usize].name.clone();
                                self.log.push(LogEntry {
                                    text: format!("INVADERS LAND NEAR {}", en),
                                    color: LOG_WAR,
                                });
                            }
                        }
                    }
                    _ => {}
                }
                let order = self.pick_boat_order(city, kind);
                match order {
                    Some((nm, nt, ntc)) => {
                        let b = &mut self.boats[i];
                        b.mission = nm;
                        b.tx = nt.0;
                        b.ty = nt.1;
                        b.target_city = ntc;
                        b.timer = 0.0;
                        b.path.clear();
                    }
                    None => {
                        if kind == BoatKind::Transport {
                            let b = &mut self.boats[i];
                            b.kind = BoatKind::Fishing;
                            b.timer = 0.0;
                            b.path.clear();
                        } else {
                            self.boats.swap_remove(i);
                            continue;
                        }
                    }
                }
            }
            i += 1;
        }
        if self.tick_count % 45 == 0 && self.boats.len() < 36 {
            for ci in 0..self.cities.len() {
                if !self.cities[ci].alive {
                    continue;
                }
                if self.cities[ci].amenities[AMEN_DOCK] == 0 || self.cities[ci].gold < 8.0 {
                    continue;
                }
                let k = self.cities[ci].kingdom;
                if !self.kingdom_alive(k) {
                    continue;
                }
                let (cx, cy) = (self.cities[ci].cx, self.cities[ci].cy);
                let Some((sx, sy)) = self.find_water_near(cx, cy, 6) else {
                    continue;
                };
                let mut kind = if self.boats.iter().filter(|b| b.city == ci).count() == 0 {
                    BoatKind::Fishing
                } else if self.cities[ci].amenities[AMEN_MARKET] > 0
                    && self.cities[ci].gold > 20.0
                {
                    BoatKind::Transport
                } else {
                    BoatKind::Trade
                };
                let mut order = self.pick_boat_order(ci, kind);
                if order.is_none() && kind == BoatKind::Transport {
                    kind = BoatKind::Trade;
                    order = self.pick_boat_order(ci, kind);
                }
                let Some((mission, target, tcity)) = order else {
                    continue;
                };
                self.cities[ci].gold -= 8.0;
                self.boat_seq = self.boat_seq.wrapping_add(1);
                let id = self.boat_seq;
                self.boats.push(Boat {
                    id,
                    kind,
                    kingdom: k,
                    city: ci,
                    x: sx,
                    y: sy,
                    tx: target.0,
                    ty: target.1,
                    timer: 0.0,
                    mission,
                    target_city: tcity,
                    path: Vec::new(),
                });
            }
        }
    }

    fn break_alliance(&mut self, a: u16, b: u16) {
        for al in &mut self.alliances {
            if al.alive && al.members.contains(&a) && al.members.contains(&b) {
                al.members.retain(|&m| m != a && m != b);
                if al.members.len() < 2 {
                    al.alive = false;
                    al.members.clear();
                }
            }
        }
    }

    fn update_plots(&mut self, dt: f32) {
        let mut i = 0;
        while i < self.plots.len() {
            let (k, actor) = {
                let p = &self.plots[i];
                (p.kingdom, p.actor)
            };
            let actor_ok = self.creatures.iter().any(|c| c.id == actor && c.hp > 0.0);
            if !self.kingdom_alive(k) || !actor_ok {
                let p = self.plots.swap_remove(i);
                self.log.push(LogEntry {
                    text: format!("A PLOT FAILS: {}", p.text),
                    color: LOG_INFO,
                });
                continue;
            }
            let done = {
                let p = &mut self.plots[i];
                p.progress += dt;
                p.progress >= p.need
            };
            if done {
                let p = self.plots.swap_remove(i);
                self.finish_plot(p);
                continue;
            }
            i += 1;
        }
        if self.tick_count % 90 != 0 || self.plots.len() >= 8 {
            return;
        }
        let klen = self.kingdoms.len();
        for ki in 1..klen {
            if self.plots.len() >= 8 {
                break;
            }
            if !self.kingdoms[ki].alive {
                continue;
            }
            let k = ki as u16;
            if self.plots.iter().any(|p| p.kingdom == k) {
                continue;
            }
            let king = self.kingdoms[ki].king;
            if king == 0 {
                continue;
            }
            let Some((aname, dip, war, ste, intel)) = self
                .creatures
                .iter()
                .find(|c| c.id == king && c.hp > 0.0)
                .map(|c| (c.name.clone(), c.diplo, c.warfare, c.steward, c.intel))
            else {
                continue;
            };
            if !self.rng.chance(0.22 + dip as f32 * 0.01) {
                continue;
            }
            let mut cands: Vec<(PlotKind, u16, usize, f32)> = Vec::new();
            if self.laws.get(Law::Diplomacy) {
                if let Some(w) = self.wars.iter().find(|w| w.a == k || w.b == k) {
                    let enemy = if w.a == k { w.b } else { w.a };
                    if intel >= 3 {
                        cands.push((PlotKind::Peace, enemy, usize::MAX, 18.0));
                    }
                } else {
                    let others: Vec<u16> = self
                        .kingdoms
                        .iter()
                        .skip(1)
                        .filter(|kd| kd.alive && kd.id != k && !self.are_allied(k, kd.id))
                        .map(|kd| kd.id)
                        .collect();
                    for other in others {
                        if Game::is_at_war(&self.wars, k, other) {
                            continue;
                        }
                        let op = self.opinion(k, other);
                        if op >= 25.0 && dip >= 4 {
                            cands.push((PlotKind::NewAlliance, other, usize::MAX, 22.0));
                        }
                        if op <= 8.0 && war >= 4 && self.wars.len() < 4 {
                            cands.push((PlotKind::NewWar, other, usize::MAX, 18.0));
                        }
                    }
                    for al in &self.alliances {
                        if al.alive && al.members.contains(&k) {
                            for &m in &al.members {
                                if m != k && self.opinion(k, m) < 15.0 {
                                    cands.push((PlotKind::BreakAlliance, m, usize::MAX, 18.0));
                                }
                            }
                        }
                    }
                }
            }
            // Magical rites: kings call on their faith for boons and curses.
            if self.laws.get(Law::MagicRites) {
                let own_city = self
                    .cities
                    .iter()
                    .any(|c| c.alive && c.kingdom == k);
                if own_city {
                    cands.push((PlotKind::RiteMercy, 0, usize::MAX, 14.0));
                    cands.push((PlotKind::RiteShield, 0, usize::MAX, 16.0));
                    cands.push((PlotKind::RiteHarvest, 0, usize::MAX, 16.0));
                    cands.push((PlotKind::RiteFracturedMinds, 0, usize::MAX, 20.0));
                    if self.kingdoms[ki].religion != 0 {
                        cands.push((PlotKind::RiteAscend, 0, usize::MAX, 24.0));
                        cands.push((PlotKind::RiteEternalBrew, 0, usize::MAX, 18.0));
                    }
                }
                if war >= 3 {
                    if let Some(w) = self.wars.iter().find(|w| w.a == k || w.b == k) {
                        let enemy = if w.a == k { w.b } else { w.a };
                        cands.push((PlotKind::RiteEntangle, enemy, usize::MAX, 16.0));
                        cands.push((PlotKind::RiteQuake, enemy, usize::MAX, 18.0));
                        cands.push((PlotKind::RiteStars, enemy, usize::MAX, 20.0));
                        cands.push((PlotKind::RiteStorm, enemy, usize::MAX, 20.0));
                        cands.push((PlotKind::RiteWrath, enemy, usize::MAX, 14.0));
                        cands.push((PlotKind::RiteDemons, enemy, usize::MAX, 16.0));
                        cands.push((PlotKind::RitePlants, enemy, usize::MAX, 16.0));
                        cands.push((PlotKind::RiteSkeletons, enemy, usize::MAX, 16.0));
                        cands.push((PlotKind::RiteSummon, enemy, usize::MAX, 14.0));
                        cands.push((PlotKind::RiteTempest, enemy, usize::MAX, 18.0));
                        cands.push((PlotKind::RiteInfernalWrath, enemy, usize::MAX, 18.0));
                        cands.push((PlotKind::RiteInfiniteEdges, enemy, usize::MAX, 20.0));
                        cands.push((PlotKind::RiteAbyss, enemy, usize::MAX, 26.0));
                        cands.push((PlotKind::RiteUndead, enemy, usize::MAX, 16.0));
                        if war >= 4 {
                            cands.push((PlotKind::RiteLies, enemy, usize::MAX, 20.0));
                        }
                    }
                }
            }
            if self.laws.get(Law::Rebellions) && war >= 4 {
                let cs: Vec<usize> = self
                    .cities
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| {
                        c.alive && c.kingdom == k && !c.capital && c.pop >= 5 && c.loyalty < 45.0
                    })
                    .map(|(i, _)| i)
                    .collect();
                if !cs.is_empty() {
                    let ci = cs[self.rng.index(cs.len())];
                    cands.push((PlotKind::Rebellion, 0, ci, 18.0));
                }
            }
            let own_cities: Vec<usize> = self
                .cities
                .iter()
                .enumerate()
                .filter(|(_, c)| c.alive && c.kingdom == k && c.level >= 2)
                .map(|(i, _)| i)
                .collect();
            if !own_cities.is_empty() {
                let ci = own_cities[self.rng.index(own_cities.len())];
                if ste >= 4 {
                    cands.push((PlotKind::NewCulture, 0, ci, 26.0));
                }
                if intel >= 4 {
                    cands.push((PlotKind::NewLanguage, 0, ci, 26.0));
                    cands.push((PlotKind::NewReligion, 0, ci, 26.0));
                }
                if self.cities[ci].amenities[AMEN_LIBRARY] > 0 || ste >= 5 {
                    cands.push((PlotKind::NewBook, 0, ci, 16.0));
                }
            }
            if cands.is_empty() {
                continue;
            }
            let pick = cands[self.rng.index(cands.len())];
            let stat = match pick.0 {
                PlotKind::NewAlliance | PlotKind::BreakAlliance => dip,
                PlotKind::Peace | PlotKind::Rebellion | PlotKind::NewWar => war,
                PlotKind::NewCulture
                | PlotKind::NewBook
                | PlotKind::NewReligion
                | PlotKind::NewLanguage
                | PlotKind::RiteAscend
                | PlotKind::RiteHarvest
                | PlotKind::RiteEternalBrew => ste.max(intel),
                _ => intel,
            };
            if stat < 3 {
                continue;
            }
            if !self.rng.chance(0.35 + stat as f32 * 0.045) {
                continue;
            }
            let need = (pick.3 - stat as f32 * 0.5).max(6.0);
            self.plot_seq = self.plot_seq.wrapping_add(1);
            let id = self.plot_seq;
            let target_name = if pick.1 != 0 {
                self.kingdoms
                    .get(pick.1 as usize)
                    .map(|kd| kd.name.clone())
                    .unwrap_or_default()
            } else if pick.2 != usize::MAX && pick.2 < self.cities.len() {
                self.cities[pick.2].name.clone()
            } else {
                String::new()
            };
            let text = if target_name.is_empty() {
                format!("{} PLANS {}", aname, pick.0.label())
            } else {
                format!("{} PLANS {}: {}", aname, pick.0.label(), target_name)
            };
            self.plots.push(Plot {
                id,
                kind: pick.0,
                kingdom: k,
                actor: king,
                target: pick.1,
                city: pick.2,
                progress: 0.0,
                need,
                text,
            });
            break;
        }
    }

    fn finish_plot(&mut self, p: Plot) {
        let k = p.kingdom;
        if !self.kingdom_alive(k) {
            return;
        }
        let kn = self.kingdoms[k as usize].name.clone();
        let actor_name = self
            .creatures
            .iter()
            .find(|c| c.id == p.actor)
            .map(|c| c.name.clone())
            .unwrap_or_else(|| String::from("THE KING"));
        match p.kind {
            PlotKind::NewAlliance => {
                if self.kingdom_alive(p.target)
                    && p.target != k
                    && !Game::is_at_war(&self.wars, k, p.target)
                {
                    self.form_alliance(k, p.target);
                    let tn = self.kingdoms[p.target as usize].name.clone();
                    self.log.push(LogEntry {
                        text: format!("{} FORMS AN ALLIANCE WITH {}", kn, tn),
                        color: LOG_GOOD,
                    });
                }
            }
            PlotKind::BreakAlliance => {
                if self.kingdom_alive(p.target) {
                    self.break_alliance(k, p.target);
                    let tn = self.kingdoms[p.target as usize].name.clone();
                    self.log.push(LogEntry {
                        text: format!("{} BREAKS ITS ALLIANCE WITH {}", kn, tn),
                        color: LOG_BAD,
                    });
                }
            }
            PlotKind::Peace => {
                let before = self.wars.len();
                self.wars.retain(|w| {
                    !((w.a == k && w.b == p.target) || (w.a == p.target && w.b == k))
                });
                if self.wars.len() != before {
                    let tn = self
                        .kingdoms
                        .get(p.target as usize)
                        .map(|kd| kd.name.clone())
                        .unwrap_or_default();
                    self.log.push(LogEntry {
                        text: format!("PEACE! {} AND {} END THE WAR", kn, tn),
                        color: LOG_GOOD,
                    });
                }
            }
            PlotKind::NewWar => {
                if self.kingdom_alive(p.target)
                    && p.target != k
                    && !Game::is_at_war(&self.wars, k, p.target)
                {
                    self.start_war(k, p.target);
                }
            }
            PlotKind::Rebellion => {
                if p.city < self.cities.len()
                    && self.cities[p.city].alive
                    && self.cities[p.city].kingdom == k
                    && !self.cities[p.city].capital
                {
                    let cn = self.cities[p.city].name.clone();
                    self.rebel_city(p.city);
                    self.log.push(LogEntry {
                        text: format!("{} LEADS {} IN REBELLION!", actor_name, cn),
                        color: LOG_WAR,
                    });
                }
            }
            PlotKind::NewCulture | PlotKind::NewLanguage | PlotKind::NewReligion => {
                if p.city >= self.cities.len() || !self.cities[p.city].alive {
                    return;
                }
                let ci = p.city;
                let race = self.kingdoms[k as usize].race;
                let cn = self.cities[ci].name.clone();
                match p.kind {
                    PlotKind::NewCulture => {
                        let m = self.create_culture(race);
                        let mn = self.cultures[m as usize].name.clone();
                        self.cities[ci].culture = m;
                        for c in &mut self.creatures {
                            if c.city == ci && c.kingdom == k {
                                c.culture = m;
                            }
                        }
                        self.log.push(LogEntry {
                            text: format!("A NEW CULTURE: {} RISES IN {}", mn, cn),
                            color: LOG_GOOD,
                        });
                    }
                    PlotKind::NewLanguage => {
                        let m = self.create_language(race);
                        let mn = self.languages[m as usize].name.clone();
                        self.cities[ci].language = m;
                        for c in &mut self.creatures {
                            if c.city == ci && c.kingdom == k {
                                c.language = m;
                            }
                        }
                        self.log.push(LogEntry {
                            text: format!("A NEW TONGUE: {} RISES IN {}", mn, cn),
                            color: LOG_GOOD,
                        });
                    }
                    _ => {
                        let m = self.create_religion(race);
                        let mn = self.religions[m as usize].name.clone();
                        self.cities[ci].religion = m;
                        for c in &mut self.creatures {
                            if c.city == ci && c.kingdom == k {
                                c.religion = m;
                            }
                        }
                        self.log.push(LogEntry {
                            text: format!("A NEW FAITH: {} RISES IN {}", mn, cn),
                            color: LOG_GOOD,
                        });
                    }
                }
            }
            PlotKind::NewBook => {
                if p.city >= self.cities.len() || !self.cities[p.city].alive {
                    return;
                }
                let cn = self.cities[p.city].name.clone();
                let cul = self.cities[p.city].culture;
                if let Some(m) = self.cultures.get_mut(cul as usize) {
                    m.knowledge += 25.0;
                }
                self.cities[p.city].gold = (self.cities[p.city].gold + 6.0).min(300.0);
                self.log.push(LogEntry {
                    text: format!("{} WRITES A BOOK IN {}", actor_name, cn),
                    color: LOG_GOLD,
                });
            }
            PlotKind::RiteMercy => {
                for c in &mut self.creatures {
                    if c.hp > 0.0 && c.kingdom == k {
                        c.hp = (c.hp + 8.0).min(c.max_hp);
                        c.blessed = c.blessed.max(18.0);
                        c.infected = false;
                        c.poisoned = 0.0;
                    }
                }
                self.log.push(LogEntry {
                    text: format!("{} HOLDS A RITE OF MERCY IN {}", actor_name, kn),
                    color: LOG_GOOD,
                });
            }
            PlotKind::RiteWrath => {
                let spot = self
                    .cities
                    .iter()
                    .find(|c| c.alive && c.kingdom == p.target)
                    .map(|c| (c.cx as f32 + 0.5, c.cy as f32 + 0.5));
                if let Some((x, y)) = spot {
                    let tn = self
                        .kingdoms
                        .get(p.target as usize)
                        .map(|kd| kd.name.clone())
                        .unwrap_or_default();
                    self.blast(x, y, 4.0, 14.0, true, 0);
                    self.add_text(x, y - 1.0, "RITE OF WRATH", 0xFF7A6B);
                    self.log.push(LogEntry {
                        text: format!("{} CALLS DOWN WRATH ON {}", actor_name, tn),
                        color: LOG_WAR,
                    });
                }
            }
            PlotKind::RiteSummon => {
                let target_city = self
                    .cities
                    .iter()
                    .find(|c| c.alive && c.kingdom == p.target)
                    .map(|c| (c.cx, c.cy));
                if let Some((cx, cy)) = target_city {
                    let tn = self
                        .kingdoms
                        .get(p.target as usize)
                        .map(|kd| kd.name.clone())
                        .unwrap_or_default();
                    let kinds = [CreatureKind::Zombie, CreatureKind::Demon, CreatureKind::Skeleton];
                    for i in 0..2 {
                        let kind = kinds[(self.rng.index(3) + i) % 3];
                        let ang = self.rng.f32() * std::f32::consts::TAU;
                        let rad = 5.0 + self.rng.f32() * 2.0;
                        let _ = self.add_creature(
                            kind,
                            cx as f32 + 0.5 + ang.cos() * rad,
                            cy as f32 + 0.5 + ang.sin() * rad,
                            0,
                            NO_CITY,
                            Role::Civilian,
                            0.0,
                        );
                    }
                    self.log.push(LogEntry {
                        text: format!("{} SUMMONS MONSTERS AGAINST {}", actor_name, tn),
                        color: LOG_WAR,
                    });
                }
            }
            PlotKind::RiteEntangle => {
                for c in &mut self.creatures {
                    if c.hp > 0.0 && c.kingdom == p.target && !c.traits.immune_stun() {
                        c.stunned = c.stunned.max(5.0);
                    }
                }
                let tn = self
                    .kingdoms
                    .get(p.target as usize)
                    .map(|kd| kd.name.clone())
                    .unwrap_or_default();
                if let Some((x, y)) = self
                    .cities
                    .iter()
                    .find(|c| c.alive && c.kingdom == p.target)
                    .map(|c| (c.cx as f32 + 0.5, c.cy as f32 + 0.5))
                {
                    self.add_text(x, y - 1.0, "ENTANGLED!", 0x8FD88A);
                    for _ in 0..18 {
                        let ang = self.rng.f32() * std::f32::consts::TAU;
                        let rad = self.rng.f32() * 5.0;
                        self.emit(
                            x + ang.cos() * rad,
                            y + ang.sin() * rad,
                            0.0,
                            -0.3,
                            0.9,
                            0.35,
                            0.35,
                            0x4CA05A,
                            0.0,
                        );
                    }
                }
                self.log.push(LogEntry {
                    text: format!("{} ENTANGLES THE PEOPLE OF {}", actor_name, tn),
                    color: LOG_WAR,
                });
            }
            PlotKind::RiteQuake => {
                if let Some((x, y)) = self
                    .cities
                    .iter()
                    .find(|c| c.alive && c.kingdom == p.target)
                    .map(|c| (c.cx as f32 + 0.5, c.cy as f32 + 0.5))
                {
                    let tn = self
                        .kingdoms
                        .get(p.target as usize)
                        .map(|kd| kd.name.clone())
                        .unwrap_or_default();
                    self.p_earthquake(x, y, 4);
                    self.add_text(x, y - 1.4, "SHATTERED EARTH", 0xB0A49A);
                    self.log.push(LogEntry {
                        text: format!("{} SHATTERS THE EARTH OF {}", actor_name, tn),
                        color: LOG_WAR,
                    });
                }
            }
            PlotKind::RiteStars => {
                if let Some((x, y)) = self
                    .cities
                    .iter()
                    .find(|c| c.alive && c.kingdom == p.target)
                    .map(|c| (c.cx as f32 + 0.5, c.cy as f32 + 0.5))
                {
                    let tn = self
                        .kingdoms
                        .get(p.target as usize)
                        .map(|kd| kd.name.clone())
                        .unwrap_or_default();
                    for _ in 0..4 {
                        let ang = self.rng.f32() * std::f32::consts::TAU;
                        let rad = self.rng.f32() * 3.5;
                        let mx = (x + ang.cos() * rad).clamp(1.0, world_w() as f32 - 1.0);
                        let my = (y + ang.sin() * rad).clamp(1.0, world_h() as f32 - 1.0);
                        self.blast(mx, my, 2.2, 18.0, true, 1);
                    }
                    self.add_text(x, y - 1.4, "FALLING STARS", 0xFFE27A);
                    self.log.push(LogEntry {
                        text: format!("{} CALLS STARS DOWN ON {}", actor_name, tn),
                        color: LOG_WAR,
                    });
                }
            }
            PlotKind::RiteStorm => {
                if let Some((x, y)) = self
                    .cities
                    .iter()
                    .find(|c| c.alive && c.kingdom == p.target)
                    .map(|c| (c.cx as f32 + 0.5, c.cy as f32 + 0.5))
                {
                    let tn = self
                        .kingdoms
                        .get(p.target as usize)
                        .map(|kd| kd.name.clone())
                        .unwrap_or_default();
                    self.p_thunder_cloud(x, y, 4);
                    self.add_text(x, y - 1.4, "ROARING SKIES", 0xFFE27A);
                    self.log.push(LogEntry {
                        text: format!("{} ROARS OVER {}", actor_name, tn),
                        color: LOG_WAR,
                    });
                }
            }
            PlotKind::RiteDemons
            | PlotKind::RitePlants
            | PlotKind::RiteSkeletons
            | PlotKind::RiteUndead => {
                let target_city = self
                    .cities
                    .iter()
                    .find(|c| c.alive && c.kingdom == p.target)
                    .map(|c| (c.cx, c.cy));
                if let Some((cx, cy)) = target_city {
                    let (kind, count, msg) = match p.kind {
                        PlotKind::RiteDemons => (CreatureKind::Demon, 3, "DEMONS"),
                        PlotKind::RitePlants => (CreatureKind::LivingPlant, 4, "LIVING PLANTS"),
                        PlotKind::RiteUndead => (CreatureKind::Zombie, 4, "RESTLESS UNDEAD"),
                        _ => (CreatureKind::Skeleton, 4, "SKELETONS"),
                    };
                    for _ in 0..count {
                        let ang = self.rng.f32() * std::f32::consts::TAU;
                        let rad = 4.5 + self.rng.f32() * 2.0;
                        let _ = self.add_creature(
                            kind,
                            cx as f32 + 0.5 + ang.cos() * rad,
                            cy as f32 + 0.5 + ang.sin() * rad,
                            0,
                            NO_CITY,
                            Role::Civilian,
                            0.0,
                        );
                    }
                    let tn = self
                        .kingdoms
                        .get(p.target as usize)
                        .map(|kd| kd.name.clone())
                        .unwrap_or_default();
                    self.add_text(cx as f32 + 0.5, cy as f32 - 1.0, msg, 0xFF9A8A);
                    self.log.push(LogEntry {
                        text: format!("{} SUMMONS {} AGAINST {}", actor_name, msg, tn),
                        color: LOG_WAR,
                    });
                }
            }
            PlotKind::RiteLies => {
                let mut lowered = 0u32;
                for c in &mut self.cities {
                    if c.alive && c.kingdom == p.target {
                        c.loyalty = (c.loyalty - 20.0).max(0.0);
                        lowered += 1;
                    }
                }
                let rebel_ci = if self.laws.get(Law::Rebellions) {
                    self.cities.iter().position(|c| {
                        c.alive && c.kingdom == p.target && !c.capital && c.pop >= 4
                    })
                } else {
                    None
                };
                if let Some(ci) = rebel_ci {
                    self.rebel_city(ci);
                }
                let tn = self
                    .kingdoms
                    .get(p.target as usize)
                    .map(|kd| kd.name.clone())
                    .unwrap_or_default();
                self.log.push(LogEntry {
                    text: format!(
                        "{} SPREADS LIES IN {} ({} CITIES SHAKEN)",
                        actor_name, tn, lowered
                    ),
                    color: LOG_WAR,
                });
            }
            PlotKind::RiteShield => {
                let mut protected = 0u32;
                for c in &mut self.creatures {
                    if c.hp > 0.0 && c.kingdom == k {
                        c.blessed = c.blessed.max(30.0);
                        c.hp = (c.hp + 6.0).min(c.max_hp);
                        protected += 1;
                    }
                }
                if let Some((x, y)) = self
                    .cities
                    .iter()
                    .find(|c| c.alive && c.kingdom == k)
                    .map(|c| (c.cx as f32 + 0.5, c.cy as f32 + 0.5))
                {
                    for _ in 0..22 {
                        let ang = self.rng.f32() * std::f32::consts::TAU;
                        let rad = 4.0 + self.rng.f32() * 1.5;
                        let color = [0x86D7EE, 0xC7F0FF, 0xFFFFFF][self.rng.index(3)];
                        self.emit(x + ang.cos() * rad, y + ang.sin() * rad, 0.0, -0.4, 1.0, 0.4, 0.4, color, 0.0);
                    }
                    self.add_text(x, y - 1.0, "BUBBLE SHIELD", 0x86D7EE);
                }
                self.log.push(LogEntry {
                    text: format!("{} SHIELDS {} SOULS IN {}", actor_name, protected, kn),
                    color: LOG_GOOD,
                });
            }
            PlotKind::RiteAscend => {
                let king_id = self
                    .kingdoms
                    .get(k as usize)
                    .map(|kd| kd.king)
                    .unwrap_or(0);
                let mut kpos: Option<(f32, f32)> = None;
                if king_id != 0 {
                    if let Some(cr) = self.creatures.iter_mut().find(|c| c.id == king_id && c.hp > 0.0) {
                        cr.level = cr.level.saturating_add(2).min(20);
                        cr.xp += 80.0;
                        cr.max_hp *= 1.15;
                        cr.hp = cr.max_hp;
                        cr.blessed = cr.blessed.max(45.0);
                        cr.diplo = cr.diplo.saturating_add(2).min(10);
                        cr.warfare = cr.warfare.saturating_add(2).min(10);
                        cr.steward = cr.steward.saturating_add(2).min(10);
                        cr.intel = cr.intel.saturating_add(2).min(10);
                        kpos = Some((cr.x, cr.y));
                    }
                }
                let culs: Vec<u16> = self
                    .cities
                    .iter()
                    .filter(|c| c.alive && c.kingdom == k)
                    .map(|c| c.culture)
                    .collect();
                for cid in culs {
                    if let Some(cul) = self.cultures.get_mut(cid as usize) {
                        cul.knowledge += 15.0;
                    }
                }
                if let Some((x, y)) = kpos {
                    self.add_text(x, y - 1.0, "ASCENDED!", 0xF2C14E);
                }
                self.log.push(LogEntry {
                    text: format!("{} ASCENDS IN {}", actor_name, kn),
                    color: LOG_GOLD,
                });
            }
            PlotKind::RiteFracturedMinds => {
                let mut n = 0;
                for c in &mut self.creatures {
                    if c.hp > 0.0 && c.kind.is_person() && c.kingdom == k {
                        c.intel = c.intel.saturating_add(2).min(10);
                        c.xp += 30.0;
                        n += 1;
                    }
                }
                if let Some((x, y)) = self
                    .cities
                    .iter()
                    .find(|c| c.alive && c.kingdom == k)
                    .map(|c| (c.cx as f32 + 0.5, c.cy as f32 + 0.5))
                {
                    self.add_text(x, y - 1.0, "MINDS AWAKEN", 0xB687F5);
                }
                self.log.push(LogEntry {
                    text: format!("MINDS AWAKEN IN {} ({} FOLK)", kn, n),
                    color: LOG_GOOD,
                });
            }
            PlotKind::RiteTempest => {
                if let Some((cx, cy)) = self
                    .cities
                    .iter()
                    .find(|c| c.alive && c.kingdom == p.target)
                    .map(|c| (c.cx, c.cy))
                {
                    let tn = self.kingdoms.get(p.target as usize).map(|kd| kd.name.clone()).unwrap_or_default();
                    for k in 0..5 {
                        let ang = self.rng.f32() * std::f32::consts::TAU;
                        let rad = 2.0 + self.rng.f32() * 5.0;
                        let lx = (cx as f32 + 0.5 + ang.cos() * rad).clamp(1.0, world_w() as f32 - 1.0);
                        let ly = (cy as f32 + 0.5 + ang.sin() * rad).clamp(1.0, world_h() as f32 - 1.0);
                        self.apply_lightning(lx, ly);
                        let _ = k;
                    }
                    self.add_text(cx as f32 + 0.5, cy as f32 - 1.4, "TEMPEST CALL", 0xFFE27A);
                    self.log.push(LogEntry {
                        text: format!("{} CALLS A TEMPEST ON {}", actor_name, tn),
                        color: LOG_WAR,
                    });
                }
            }
            PlotKind::RiteInfernalWrath => {
                if let Some((cx, cy)) = self
                    .cities
                    .iter()
                    .find(|c| c.alive && c.kingdom == p.target)
                    .map(|c| (c.cx, c.cy))
                {
                    let tn = self.kingdoms.get(p.target as usize).map(|kd| kd.name.clone()).unwrap_or_default();
                    let mut lit = 0;
                    for _ in 0..50 {
                        if lit >= 6 {
                            break;
                        }
                        let ang = self.rng.f32() * std::f32::consts::TAU;
                        let rad = self.rng.f32() * 5.0;
                        let lx = cx as f32 + 0.5 + ang.cos() * rad;
                        let ly = cy as f32 + 0.5 + ang.sin() * rad;
                        if in_bounds(lx.floor() as i32, ly.floor() as i32) {
                            let i = ly.floor() as usize * world_w() + lx.floor() as usize;
                            if self.ignite(i) {
                                lit += 1;
                            }
                        }
                    }
                    for c in &mut self.creatures {
                        if c.hp > 0.0 && c.kingdom == p.target && (c.x - cx as f32).abs() < 7.0 && (c.y - cy as f32).abs() < 7.0 && !c.traits.immune_fire() {
                            c.hp -= 8.0;
                            c.burning = c.burning.max(3.0);
                        }
                    }
                    self.add_text(cx as f32 + 0.5, cy as f32 - 1.4, "INFERNAL WRATH", 0xFF9A3E);
                    self.log.push(LogEntry {
                        text: format!("{} BRINGS INFERNAL WRATH TO {}", actor_name, tn),
                        color: LOG_WAR,
                    });
                }
            }
            PlotKind::RiteInfiniteEdges => {
                if let Some((cx, cy)) = self
                    .cities
                    .iter()
                    .find(|c| c.alive && c.kingdom == p.target)
                    .map(|c| (c.cx, c.cy))
                {
                    for dy in -7i32..=7 {
                        for dx in -7i32..=7 {
                            if dx * dx + dy * dy > 49 {
                                continue;
                            }
                            let x = cx as i32 + dx;
                            let y = cy as i32 + dy;
                            if !in_bounds(x, y) {
                                continue;
                            }
                            let i = y as usize * world_w() + x as usize;
                            if matches!(self.structure[i], Structure::Wall | Structure::EvilWall) {
                                self.structure[i] = Structure::Ruin;
                                self.damage[i] = 3;
                            }
                        }
                    }
                    for c in &mut self.creatures {
                        if c.hp > 0.0 && c.kingdom == p.target && (c.x - cx as f32).abs() < 7.0 && (c.y - cy as f32).abs() < 7.0 {
                            c.stunned = c.stunned.max(1.5);
                        }
                    }
                    self.add_text(cx as f32 + 0.5, cy as f32 - 1.4, "INFINITE EDGES", 0xC7F0FF);
                    self.log.push(LogEntry {
                        text: format!("{} CUTS THE EDGES OF {}", actor_name, kn),
                        color: LOG_WAR,
                    });
                }
            }
            PlotKind::RiteAbyss => {
                if let Some((cx, cy)) = self
                    .cities
                    .iter()
                    .find(|c| c.alive && c.kingdom == p.target)
                    .map(|c| (c.cx, c.cy))
                {
                    let tn = self.kingdoms.get(p.target as usize).map(|kd| kd.name.clone()).unwrap_or_default();
                    let x = cx as f32 + 0.5;
                    let y = cy as f32 + 0.5;
                    self.blast(x, y, 2.5, 25.0, false, 0);
                    for _ in 0..40 {
                        let ang = self.rng.f32() * std::f32::consts::TAU;
                        let rad = self.rng.f32().sqrt() * 5.0;
                        self.emit(x + ang.cos() * rad, y + ang.sin() * rad, 0.0, -0.6, 1.2, 0.5, 0.5, 0x1E1A2E, 0.0);
                    }
                    self.add_text(x, y - 1.4, "THE ABYSS OPENS", 0xB687F5);
                    self.log.push(LogEntry {
                        text: format!("{} OPENS THE ABYSS UNDER {}", actor_name, tn),
                        color: LOG_WAR,
                    });
                }
            }
            PlotKind::RiteHarvest => {
                let cities: Vec<usize> = self.cities.iter().enumerate().filter(|(_, c)| c.alive && c.kingdom == k).map(|(i, _)| i).collect();
                for ci in cities {
                    self.cities[ci].food = (self.cities[ci].food + 18.0).min(40.0);
                }
                for c in &mut self.creatures {
                    if c.hp > 0.0 && c.kingdom == k {
                        c.hunger = 100.0;
                        c.hp = (c.hp + 4.0).min(c.max_hp);
                    }
                }
                if let Some((x, y)) = self.cities.iter().find(|c| c.alive && c.kingdom == k).map(|c| (c.cx as f32 + 0.5, c.cy as f32 + 0.5)) {
                    self.add_text(x, y - 1.0, "LIVING HARVEST", 0x8FE08F);
                }
                self.log.push(LogEntry {
                    text: format!("{} BRINGS A LIVING HARVEST TO {}", actor_name, kn),
                    color: LOG_GOOD,
                });
            }
            PlotKind::RiteEternalBrew => {
                for c in &mut self.creatures {
                    if c.hp > 0.0 && c.kingdom == k {
                        c.blessed = c.blessed.max(24.0);
                        c.hp = (c.hp + 10.0).min(c.max_hp);
                        c.hunger = 100.0;
                    }
                }
                if let Some((x, y)) = self.cities.iter().find(|c| c.alive && c.kingdom == k).map(|c| (c.cx as f32 + 0.5, c.cy as f32 + 0.5)) {
                    self.add_text(x, y - 1.0, "ETERNAL BREW", 0xF2C14E);
                }
                self.log.push(LogEntry {
                    text: format!("{} BREWS AN ETERNAL ALE IN {}", actor_name, kn),
                    color: LOG_GOOD,
                });
            }
        }
    }

    /// One roll for the plant world laws on a terrain tile. 0 none, 1 tickle,
    /// 2 trip, 3 nectar sleep.
    fn plant_law_effect(t: Terrain, roll: f32, tickles: bool, pranks: bool, nectar: bool) -> u8 {
        let plant = matches!(
            t,
            Terrain::Forest
                | Terrain::Jungle
                | Terrain::Swamp
                | Terrain::Flower
                | Terrain::Clover
                | Terrain::Mushroom
                | Terrain::Maple
                | Terrain::Birch
                | Terrain::Lemon
                | Terrain::Garlic
                | Terrain::Celestial
        );
        let root = matches!(
            t,
            Terrain::Forest
                | Terrain::Jungle
                | Terrain::Swamp
                | Terrain::Maple
                | Terrain::Birch
                | Terrain::Lemon
        );
        let flower = matches!(
            t,
            Terrain::Flower | Terrain::Clover | Terrain::Celestial | Terrain::Lemon
        );
        if tickles && plant && roll < 0.004 {
            return 1;
        }
        if pranks && root && roll >= 0.004 && roll < 0.007 {
            return 2;
        }
        if nectar && flower && roll >= 0.007 && roll < 0.009 {
            return 3;
        }
        0
    }

    /// Plants tickle, trip and put nearby creatures to sleep when the plant
    /// laws are on.
    fn apply_plant_laws(&mut self) {
        let tickles = self.laws.get(Law::PlantsTickles);
        let pranks = self.laws.get(Law::RootPranks);
        let nectar = self.laws.get(Law::NectarNap);
        if !(tickles || pranks || nectar) {
            return;
        }
        let n = self.creatures.len();
        for i in 0..n {
            let (x, y, alive, busy, t) = {
                let c = &self.creatures[i];
                let ix = c.x.floor() as i32;
                let iy = c.y.floor() as i32;
                let t = if in_bounds(ix, iy) {
                    self.terrain[iy as usize * world_w() + ix as usize]
                } else {
                    Terrain::Grass
                };
                (c.x, c.y, c.hp > 0.0, c.stunned > 0.0, t)
            };
            if !alive || busy {
                continue;
            }
            let roll = self.rng.f32();
            let fx = Self::plant_law_effect(t, roll, tickles, pranks, nectar);
            if fx == 0 {
                continue;
            }
            let (stun, label, color) = match fx {
                1 => (0.8f32, "TICKLE!", 0x8FE08F),
                2 => (1.4, "TRIP!", 0xF2C14E),
                _ => (8.0, "ZZZ", 0xB687F5),
            };
            self.creatures[i].stunned = self.creatures[i].stunned.max(stun);
            self.add_text(x, y - 0.8, label, color);
        }
    }

    fn update_extra_laws(&mut self, _dt: f32) {
        let tick = self.tick_count;
        // Stealing borders: bold cities take tiles from weaker neighbours.
        if self.laws.get(Law::StealingBorders) && tick % 45 == 0 {
            let n = self.cities.len();
            for ci in 0..n {
                if !self.cities[ci].alive || !self.rng.chance(0.35) {
                    continue;
                }
                let k = self.cities[ci].kingdom;
                if k == 0 {
                    continue;
                }
                let cx = self.cities[ci].cx as i32;
                let cy = self.cities[ci].cy as i32;
                for _ in 0..10 {
                    let ang = self.rng.f32() * std::f32::consts::TAU;
                    let rad = 4.0 + self.rng.f32() * 6.0;
                    let x = cx + (ang.cos() * rad) as i32;
                    let y = cy + (ang.sin() * rad) as i32;
                    if !in_bounds(x, y) {
                        continue;
                    }
                    let i = y as usize * world_w() + x as usize;
                    if self.terrain[i].is_buildable()
                        && self.structure[i] == Structure::None
                        && self.fire[i] == 0
                        && self.owner[i] != 0
                        && self.owner[i] != k
                    {
                        let old = self.city_grid[i];
                        if old != 0
                            && (old as usize) <= self.cities.len()
                            && self.cities[old as usize - 1].cx == x as usize
                            && self.cities[old as usize - 1].cy == y as usize
                        {
                            continue;
                        }
                        self.owner[i] = k;
                        self.city_grid[i] = (ci + 1) as u16;
                        break;
                    }
                }
            }
        }
        if tick % 90 != 0 {
            return;
        }
        // Terramorphing: land slowly changes biome.
        if self.laws.get(Law::Terramorphing) {
            for _ in 0..14 {
                let x = self.rng.range(2, world_w() as i32 - 2);
                let y = self.rng.range(2, world_h() as i32 - 2);
                let i = y as usize * world_w() + x as usize;
                if self.terrain[i].is_walkable()
                    && self.structure[i] == Structure::None
                    && self.owner[i] == 0
                    && self.fire[i] == 0
                    && self.rng.chance(0.5)
                {
                    let pick = if self.rng.chance(0.5) {
                        ALL_BIOMES[self.rng.index(ALL_BIOMES.len())]
                    } else if self.rng.chance(0.5) {
                        Terrain::Grass
                    } else {
                        Terrain::Forest
                    };
                    if self.terrain[i] != pick {
                        self.set_terrain_raw(i, pick);
                        if pick == Terrain::Grass {
                            self.plant_species_at(i, 1, 0.55);
                        } else {
                            self.plant_tree_at(i, 0.55);
                        }
                    }
                }
            }
        }
        // Random seeds: new plants pop up.
        if self.laws.get(Law::RandomSeeds) {
            for _ in 0..10 {
                let x = self.rng.range(2, world_w() as i32 - 2);
                let y = self.rng.range(2, world_h() as i32 - 2);
                let i = y as usize * world_w() + x as usize;
                if self.terrain[i].is_buildable()
                    && self.structure[i] == Structure::None
                    && self.fire[i] == 0
                {
                    if self.rng.chance(0.5) && self.terrain[i] == Terrain::Grass {
                        self.set_terrain_raw(i, Terrain::Forest);
                        self.plant_tree_at(i, 0.8);
                    } else if self.rng.chance(0.4) {
                        self.structure[i] = Structure::Bush;
                    }
                }
            }
        }
        // Minerals: ore shows up in the rock.
        if self.laws.get(Law::Minerals) && self.rng.chance(0.5) {
            for _ in 0..6 {
                let x = self.rng.range(2, world_w() as i32 - 2);
                let y = self.rng.range(2, world_h() as i32 - 2);
                let i = y as usize * world_w() + x as usize;
                if (self.terrain[i].is_walkable() || self.terrain[i] == Terrain::Mountain)
                    && self.ore[i] == 0
                    && self.structure[i] == Structure::None
                    && self.rng.chance(0.5)
                {
                    self.ore[i] = 1 + self.rng.index(6) as u8;
                }
            }
        }
        // Fungi growth, fast fungi and exploding mushrooms.
        if self.laws.get(Law::FungiGrowth)
            || self.laws.get(Law::FastFungi)
            || self.laws.get(Law::ExplodingMushrooms)
        {
            let tries = if self.laws.get(Law::FastFungi) { 12 } else if self.laws.get(Law::FungiGrowth) { 5 } else { 0 };
            for _ in 0..tries {
                let x = self.rng.range(2, world_w() as i32 - 2);
                let y = self.rng.range(2, world_h() as i32 - 2);
                let i = y as usize * world_w() + x as usize;
                if self.terrain[i] == Terrain::Mushroom
                    && self.structure[i] == Structure::None
                    && self.owner[i] == 0
                    && self.fire[i] == 0
                    && self.rng.chance(0.5)
                {
                    for np in neighbors4_of(x, y) {
                        if self.terrain[np].is_walkable()
                            && self.structure[np] == Structure::None
                            && self.owner[np] == 0
                            && self.fire[np] == 0
                            && self.rng.chance(0.45)
                        {
                            self.set_terrain_raw(np, Terrain::Mushroom);
                        }
                    }
                }
            }
                                if self.laws.get(Law::ExplodingMushrooms) && self.rng.chance(0.25) {
                let mut spot = None;
                for _ in 0..20 {
                    let x = self.rng.range(2, world_w() as i32 - 2);
                    let y = self.rng.range(2, world_h() as i32 - 2);
                    if self.terrain[y as usize * world_w() + x as usize] == Terrain::Mushroom {
                        spot = Some((x as f32 + 0.5, y as f32 + 0.5));
                        break;
                    }
                }
                if let Some((x, y)) = spot {
                    self.blast(x, y, 2.0, 8.0, false, 0);
                    self.emit(x, y, 0.0, -1.0, 0.8, 0.5, 0.5, 0xB687F5, 0.0);
                    let i = idx(
                        (x.floor() as usize).min(world_w() - 1),
                        (y.floor() as usize).min(world_h() - 1),
                    );
                    if self.terrain[i] == Terrain::Mushroom
                        && !self.laws.get(Law::ForeverCreep)
                    {
                        self.set_terrain_raw(i, Terrain::Grass);
                    }
                }
            }
        }
        // Animal babies: wildlife breeds.
        if self.laws.get(Law::AnimalBabies)
            && self.creatures.len() < MAX_CREATURES - 60
            && self.rng.chance(0.6)
        {
            let cands: Vec<(CreatureKind, f32, f32)> = self
                .creatures
                .iter()
                .filter(|c| {
                    c.hp > 0.0
                        && !c.kind.is_person()
                        && c.kingdom == 0
                        && matches!(
                            c.kind,
                            CreatureKind::Sheep
                                | CreatureKind::Cow
                                | CreatureKind::Chicken
                                | CreatureKind::Rabbit
                                | CreatureKind::Goat
                                | CreatureKind::Fox
                                | CreatureKind::Bear
                        )
                })
                .map(|c| (c.kind, c.x, c.y))
                .collect();
            if !cands.is_empty() {
                let pick = cands[self.rng.index(cands.len())];
                self.spawn_species(pick.0, pick.1, pick.2, 1);
            }
        }
        // Clouds of life heal the land.
        if self.laws.get(Law::CloudsOfLife) && self.rng.chance(0.35) {
            if let Some(ci) = self.random_city() {
                let x = self.cities[ci].cx as f32 + 0.5;
                let y = self.cities[ci].cy as f32 + 0.5;
                for c in &mut self.creatures {
                    if c.hp > 0.0 && (c.x - x).abs() <= 8.0 && (c.y - y).abs() <= 8.0 {
                        c.hp = (c.hp + 2.0).min(c.max_hp);
                        c.blessed = c.blessed.max(4.0);
                    }
                }
                for _ in 0..12 {
                    let ang = self.rng.f32() * std::f32::consts::TAU;
                    let rad = self.rng.f32() * 8.0;
                    let px = x + ang.cos() * rad;
                    let py = y + ang.sin() * rad;
                    if px >= 0.0 && py >= 0.0 && px < world_w() as f32 && py < world_h() as f32 {
                        let i = py as usize * world_w() + px as usize;
                        if self.terrain[i] == Terrain::Grass
                            && self.structure[i] == Structure::None
                            && self.rng.chance(0.4)
                        {
                            self.set_terrain_raw(i, Terrain::Forest);
                            self.plant_tree_at(i, 0.8);
                        } else if self.laws.get(Law::RandomSeeds)
                            && self.terrain[i].is_walkable()
                            && self.structure[i] == Structure::None
                            && self.trees[i] == 0
                            && self.rng.chance(0.25)
                        {
                            self.plant_tree_at(i, 0.8);
                        }
                    }
                }
                // A soft pale cloud drifts above the city.
                for k in 0..9 {
                    let oxr = self.rng.range_f32(-1.8, 1.8);
                    let oyr = self.rng.range_f32(-0.5, 0.5) - oxr.abs() * 0.45;
                    let (w, h) = if k < 5 { (2.6, 0.9) } else { (1.6, 0.7) };
                    let col = if k % 2 == 0 { 0xDDF6E2 } else { 0xC4ECCD };
                    // Clouds always drift from left to right.
                    self.emit(x + oxr, y - 4.0 + oyr, 1.2, 0.0, 4.0, w, h, col, 0.0);
                }
                // The cloud also brings new animals to the land.
                let kinds = [
                    CreatureKind::Sheep,
                    CreatureKind::Cow,
                    CreatureKind::Chicken,
                    CreatureKind::Rabbit,
                    CreatureKind::Goat,
                ];
                let count = 1 + self.rng.index(3);
                for _ in 0..count {
                    let kind = kinds[self.rng.index(kinds.len())];
                    self.spawn_species(kind, x, y, 1);
                }
                if self.laws.get(Law::DropOfThoughts)
                    && self.creatures.len() < MAX_CREATURES - 30
                    && self.rng.chance(0.5)
                {
                    let race = Race::ALL[self.rng.index(Race::ALL.len())];
                    let n = 2 + self.rng.index(3);
                    for _ in 0..n {
                        let ang = self.rng.f32() * std::f32::consts::TAU;
                        let rad = self.rng.f32() * 2.5;
                        let age = 18.0 + self.rng.f32() * 24.0;
                        self.add_creature(
                            race.kind(),
                            x + ang.cos() * rad,
                            y + ang.sin() * rad,
                            0,
                            NO_CITY,
                            Role::Civilian,
                            age,
                        );
                    }
                    self.add_text(x, y - 1.4, "NEW MINDS", 0xF2C14E);
                    self.log.push(LogEntry {
                        text: String::from("A CLOUD OF LIFE BRINGS NEW MINDS"),
                        color: LOG_GOLD,
                    });
                }
                self.spawn_cloud(CloudKind::Life, x, y, 6);
                self.add_text(x, y - 1.0, "CLOUD OF LIFE", 0x8FE08F);
            }
        }
        // Rat King: rats gather near towns and can start a rat plague.
        if self.laws.get(Law::RatKing)
            && self.creatures.len() < MAX_CREATURES - 40
            && self.rng.chance(0.45)
        {
            if let Some(ci) = self.random_city() {
                let x = self.cities[ci].cx as f32 + 0.5 + self.rng.range_f32(-3.0, 3.0);
                let y = self.cities[ci].cy as f32 + 0.5 + self.rng.range_f32(-3.0, 3.0);
                let n = self.spawn_species(CreatureKind::Rat, x, y, 2);
                if n > 0 && self.rng.chance(0.08) {
                    self.log.push(LogEntry {
                        text: String::from("THE RAT KING CALLS HIS SWARM"),
                        color: LOG_BAD,
                    });
                }
                let rats = self
                    .creatures
                    .iter()
                    .filter(|c| c.hp > 0.0 && c.kind == CreatureKind::Rat)
                    .count();
                if rats >= 20 && self.rng.chance(0.14) {
                    let cname = self.cities[ci].name.clone();
                    let fx = self.cities[ci].cx as f32 + 0.5;
                    let fy = self.cities[ci].cy as f32 + 0.5;
                    let mut sick = 0;
                    for c in &mut self.creatures {
                        if c.hp > 0.0
                            && c.kind.is_person()
                            && c.city == ci
                            && !c.infected
                            && !c.traits.immune_plague()
                            && (c.x - fx).abs() <= 9.0
                            && (c.y - fy).abs() <= 9.0
                            && sick < 6
                        {
                            c.infected = true;
                            sick += 1;
                        }
                    }
                    if sick > 0 {
                        self.add_text(fx, fy - 1.2, "RAT PLAGUE!", 0x9BE06A);
                        self.log.push(LogEntry {
                            text: format!("A RAT PLAGUE BREAKS OUT IN {}!", cname),
                            color: LOG_BAD,
                        });
                    }
                }
            }
        }
        // Evolution events hand out random traits.
        if self.laws.get(Law::EvolutionEvents) && self.rng.chance(0.3) {
            let idxs: Vec<usize> = self
                .creatures
                .iter()
                .enumerate()
                .filter(|(_, c)| c.hp > 0.0 && c.kind.is_person())
                .map(|(i, _)| i)
                .collect();
            if !idxs.is_empty() {
                let i = idxs[self.rng.index(idxs.len())];
                let all = crate::traits::ALL_TRAITS;
                let kk = all[self.rng.index(all.len())];
                let (x, y, ok) = {
                    let c = &self.creatures[i];
                    (c.x, c.y, !c.traits.conflicts(kk) && !c.traits.has(kk))
                };
                if ok {
                    self.creatures[i].traits.insert(kk);
                    self.creatures[i].xp += 20.0;
                    self.add_text(x, y - 0.8, "EVOLUTION!", 0x8FE08F);
                }
            }
        }
    }

    fn update_fire(&mut self) {
        let mut newly: Vec<(usize, u8)> = Vec::new();
        for i in 0..world_n() {
            if self.fire[i] == 0 {
                continue;
            }
            self.fire[i] -= 1;
            if self.fire[i] > 0
                && self.fire[i] % 16 == 0
                && self.damage[i] < 3
                && !matches!(
                    self.structure[i],
                    Structure::None | Structure::Ruin | Structure::Bush | Structure::Farm
                )
            {
                self.damage[i] += 1;
            }
            if self.fire[i] == 0 {
                if matches!(
                    self.structure[i],
                    Structure::House
                        | Structure::Farm
                        | Structure::TownHall
                        | Structure::Bonfire
                        | Structure::Library
                        | Structure::Market
                        | Structure::School
                        | Structure::Windmill
                        | Structure::Temple
                        | Structure::Statue
                        | Structure::ConstructionSite
                        | Structure::Tent
                        | Structure::TrainingDummy
                        | Structure::Stockpile
                        | Structure::Abandoned
                ) {
                    self.structure[i] = Structure::Ruin;
                    self.tier[i] = 0;
                    self.site_target[i] = 0;
                    self.site_progress[i] = 0;
                    self.decay[i] = 0;
                }
                // Burning trees die and leave a dead tree when the fire dies.
                // Singularity trees shrink by one stage and keep their ground.
                let mut shrunk = false;
                if self.trees[i] != 0 {
                    let sp = self.trees[i] & 0x3F;
                    if sp == TREE_DEAD {
                        self.trees[i] = 0;
                        self.tree_grow[i] = 0;
                    } else if sp == 25 {
                        if !self.kill_tree(i) {
                            shrunk = true;
                        }
                    } else if sp != 9 {
                        self.kill_tree(i);
                    }
                }
                if !shrunk
                    && (matches!(self.terrain[i], Terrain::Grass)
                        || (terrain_tree_species(self.terrain[i]) != 0
                            && self.terrain[i] != Terrain::Hills))
                {
                    self.terrain[i] = Terrain::Ash;
                    self.lava_ttl[i] = 0;
                }
                continue;
            }
            let x = (i % world_w()) as i32;
            let y = (i / world_w()) as i32;
            let spread = if self.laws.get(Law::GaiaCovenant) {
                0.0
            } else {
                0.028 * self.age.fire_mul()
            };
            for nb in neighbors4_of(x, y) {
                if self.fire[nb] == 0 && self.flammable(nb) {
                    // Buildings catch fire from nearby flames much less often
                    // than dry grass and trees do. Fires starting inside a
                    // building still burn it down.
                    let p = if self.structure[nb] != Structure::None {
                        spread * 0.15
                    } else {
                        spread
                    };
                    if self.rng.chance(p) {
                        let ttl = self.rng.range(45, 80) as u8;
                        newly.push((nb, ttl));
                    }
                }
            }
        }
        for (i, ttl) in newly {
            if self.fire[i] == 0 && self.flammable(i) {
                self.fire[i] = ttl;
            }
        }
    }

    fn update_lava(&mut self) {
        for i in 0..world_n() {
            if self.terrain[i] != Terrain::Lava {
                continue;
            }
            let x = (i % world_w()) as i32;
            let y = (i / world_w()) as i32;
            let ttl = self.lava_ttl[i];
            if ttl <= 1 {
                let nt = if hash2(x, y, self.seed ^ 0x5555) > 0.5 {
                    Terrain::Mountain
                } else {
                    Terrain::Ash
                };
                self.terrain[i] = nt;
                self.lava_ttl[i] = 0;
                self.fire[i] = 0;
                self.trees[i] = 0;
                self.tree_grow[i] = 0;
                self.structure[i] = Structure::None;
                self.owner[i] = 0;
                self.city_grid[i] = 0;
                continue;
            }
            self.lava_ttl[i] = ttl - 1;
            let roll = self.rng.f32();
            if roll < 0.035 {
                let nbs = neighbors4_of(x, y);
                let nb = nbs[self.rng.index(nbs.len())];
                if self.fire[nb] == 0 && self.flammable(nb) {
                    let ttl2 = self.rng.range(40, 75) as u8;
                    self.fire[nb] = ttl2;
                }
            } else if roll > 0.9975 && ttl > 35 {
                let nbs = neighbors4_of(x, y);
                let nb = nbs[self.rng.index(nbs.len())];
                let t = self.terrain[nb];
                if self.fire[nb] == 0
                    && matches!(
                        t,
                        Terrain::Grass
                            | Terrain::Forest
                            | Terrain::Hills
                            | Terrain::Sand
                            | Terrain::Ash
                    )
                {
                    self.set_terrain_raw(nb, Terrain::Lava);
                    self.lava_ttl[nb] = ttl.saturating_sub(15).max(35);
                }
            }
        }
    }

    fn update_war_diplomacy(&mut self, dt: f32) {
        let mut i = 0;
        while i < self.wars.len() {
            let a = self.wars[i].a;
            let b = self.wars[i].b;
            let alive_a = self
                .kingdoms
                .get(a as usize)
                .map_or(false, |k| k.alive);
            let alive_b = self
                .kingdoms
                .get(b as usize)
                .map_or(false, |k| k.alive);
            if !alive_a || !alive_b {
                self.wars.swap_remove(i);
                continue;
            }
            self.wars[i].time += dt;
            if self.wars[i].time >= self.wars[i].length {
                self.wars.swap_remove(i);
                let an = self.kingdoms[a as usize].name.clone();
                let bn = self.kingdoms[b as usize].name.clone();
                self.log.push(LogEntry {
                    text: format!("PEACE BETWEEN {} AND {}", an, bn),
                    color: LOG_GOOD,
                });
            } else {
                i += 1;
            }
        }
        self.diplo_timer += dt;
        if self.diplo_timer >= 2.0 {
            self.diplo_timer = 0.0;
            if !self.laws.get(Law::Diplomacy) {
                return;
            }
            let ids: Vec<u16> = self
                .kingdoms
                .iter()
                .skip(1)
                .filter(|k| k.alive)
                .map(|k| k.id)
                .collect();
            let mut pairs: Vec<(u16, u16)> = Vec::new();
            for ai in 0..ids.len() {
                for bi in (ai + 1)..ids.len() {
                    let a = ids[ai];
                    let b = ids[bi];
                    if Self::is_at_war(&self.wars, a, b) || self.are_allied(a, b) {
                        continue;
                    }
                    if self.kingdom_power(a) < 10 || self.kingdom_power(b) < 10 {
                        continue;
                    }
                    if self.min_city_distance(a, b) <= 24.0 {
                        pairs.push((a, b));
                    }
                }
            }
            if !pairs.is_empty() {
                let (a, b) = pairs[self.rng.index(pairs.len())];
                let op = self.opinion(a, b);
                if op >= 24.0 {
                    // Growing friendship can become an alliance.
                    self.add_opinion(a, b, 4.0);
                    if self.opinion(a, b) >= 45.0 {
                        self.form_alliance(a, b);
                    }
                } else if self.wars.len() < 4 && self.rng.chance((0.45 * self.age.war_mul()).min(0.95)) {
                    self.start_war(a, b);
                } else {
                    self.add_opinion(a, b, 3.0);
                }
            }
        }
    }

    fn update_bombs(&mut self, dt: f32) {
        let mut ready: Vec<PendingBomb> = Vec::new();
        let mut i = 0;
        while i < self.bombs.len() {
            if self.bombs[i].kind == 7 {
                let bx = self.bombs[i].x;
                let by = self.bombs[i].y;
                let close = self
                    .creatures
                    .iter()
                    .any(|c| c.hp > 0.0 && (c.x - bx).abs() < 0.9 && (c.y - by).abs() < 0.9);
                if close {
                    ready.push(self.bombs.remove(i));
                    continue;
                }
            }
            self.bombs[i].timer -= dt;
            if self.bombs[i].timer <= 0.0 {
                ready.push(self.bombs.remove(i));
                continue;
            }
            i += 1;
        }
        for b in ready {
            self.detonate(b.kind, b.x, b.y, b.power);
        }
    }

    /// Entanglewood: nearby trees slow a creature by 20%.
    fn tree_slow(&self, x: f32, y: f32) -> f32 {
        if !self.laws.get(Law::Entanglewood) {
            return 1.0;
        }
        let tx = x.floor() as i32;
        let ty = y.floor() as i32;
        for dy in -1i32..=1 {
            for dx in -1i32..=1 {
                let nx = tx + dx;
                let ny = ty + dy;
                if !in_bounds(nx, ny) {
                    continue;
                }
                let i = ny as usize * world_w() + nx as usize;
                let sp = self.trees[i] & 0x3F;
                if self.trees[i] != 0 && sp != TREE_DEAD {
                    return 0.8;
                }
            }
        }
        1.0
    }

    /// Kill the tree on tile `i`. Singularity trees lose one growth stage
    /// instead of dying; a sapling Singularity tree disappears. Returns true
    /// when the tree died and false when it only shrank.
    fn kill_tree(&mut self, i: usize) -> bool {
        let code = self.trees[i];
        if code == 0 {
            return false;
        }
        let sp = code & 0x3F;
        if sp == TREE_DEAD {
            self.trees[i] = 0;
            self.tree_grow[i] = 0;
            return true;
        }
        if sp == 25 {
            let stage = code >> 6;
            if stage > 0 {
                self.trees[i] = sp | ((stage - 1) << 6);
                self.tree_grow[i] = 0;
                return false;
            }
            self.trees[i] = 0;
            self.tree_grow[i] = 0;
            return true;
        }
        self.trees[i] = TREE_DEAD | (2 << 6);
        self.tree_grow[i] = 255;
        true
    }

    fn tree_immune_drought(&self, i: usize) -> bool {
        let sp = self.trees[i] & 0x3F;
        matches!(sp, 9 | 15 | 21)
            || matches!(self.terrain[i], Terrain::ArcaneDesert | Terrain::Infernal)
    }

    fn tree_immune_frost(&self, i: usize) -> bool {
        let sp = self.trees[i] & 0x3F;
        matches!(sp, 2 | 7 | 9 | 10 | 12 | 13 | 19 | 21 | 24 | 25)
            || matches!(
                self.terrain[i],
                Terrain::Permafrost
                    | Terrain::Rocklands
                    | Terrain::SingularitySwamp
                    | Terrain::Paradox
            )
    }

    fn update_age(&mut self, dt: f32) {
        // Drought and frost kill up to 5 random trees from time to time.
        if self.tick_count % 150 == 0 {
            let n = world_n();
            let drought = self.age == Age::Sun;
            let frost = matches!(self.age, Age::Ice | Age::Despair);
            if drought || frost {
                let mut killed = 0;
                for _ in 0..80 {
                    if killed >= 5 {
                        break;
                    }
                    let i = self.rng.index(n);
                    let code = self.trees[i];
                    if code == 0 || (code & 0x3F) == TREE_DEAD {
                        continue;
                    }
                    let immune = if drought {
                        self.tree_immune_drought(i)
                    } else {
                        self.tree_immune_frost(i)
                    };
                    if immune {
                        continue;
                    }
                    self.kill_tree(i);
                    killed += 1;
                }
            }
        }
        self.age_timer += dt;
        if self.age_timer >= AGE_LENGTH {
            self.age_timer = 0.0;
            if self.age_auto {
                let cur = self.age as usize;
                let step = 1 + self.rng.index(ALL_AGES.len() - 1);
                let next = ALL_AGES[(cur + step) % ALL_AGES.len()];
                self.set_age(next);
            }
        }
        let heal = self.age.heal();
        if heal > 0.0 {
            for c in &mut self.creatures {
                if c.hp > 0.0 && c.hp < c.max_hp {
                    c.hp = (c.hp + heal * dt * 3.0).min(c.max_hp);
                }
            }
        }
        // Rainy ages drop light rain over the cities.
        if self.age.rains() && self.tick_count % 12 == 0 {
            if let Some(ci) = self.random_city() {
                let fx = self.cities[ci].cx as f32 + 0.5;
                let fy = self.cities[ci].cy as f32 + 0.5;
                let color = if self.age == Age::Ice {
                    0xE8EEF0
                } else {
                    0x86D7EE
                };
                for _ in 0..6 {
                    let x = fx + self.rng.range_f32(-6.0, 6.0);
                    let y = fy + self.rng.range_f32(-6.0, 6.0);
                    let vx = self.rng.range_f32(-0.2, 0.2);
                    self.emit(x, y - 4.0, vx, 9.0, 0.55, 0.12, 0.4, color, 0.0);
                }
            }
        }
    }

    fn update_kings(&mut self, _dt: f32) {
        if self.tick_count % 90 != 0 {
            return;
        }
        self.refresh_meta_alive();
        let len = self.kingdoms.len();
        for k in 1..len {
            if !self.kingdoms[k].alive {
                continue;
            }
            let kid = self.kingdoms[k].king;
            let alive_king = kid != 0
                && self
                    .creatures
                    .iter()
                    .any(|c| c.id == kid && c.hp > 0.0 && c.kingdom == k as u16);
            if !alive_king {
                self.crown_king(k as u16);
            }
        }
        // Every city picks a village leader from its own people.
        for ci in 0..self.cities.len() {
            if !self.cities[ci].alive {
                continue;
            }
            let k = self.cities[ci].kingdom;
            if k == 0 || !self.kingdom_alive(k) {
                continue;
            }
            let old = self.cities[ci].leader;
            let alive_old = old != 0
                && self
                    .creatures
                    .iter()
                    .any(|c| c.id == old && c.hp > 0.0 && c.city == ci && c.kingdom == k);
            if alive_old {
                continue;
            }
            let king = self.kingdoms[k as usize].king;
            let mut best: Option<(usize, f32)> = None;
            for (i, c) in self.creatures.iter().enumerate() {
                if c.hp > 0.0 && c.kind.is_person() && c.city == ci && c.kingdom == k && c.id != king {
                    let score = c.level as f32 * 8.0 + c.steward as f32 * 2.0 + c.age.min(60.0) * 0.1;
                    if best.map_or(true, |(_, s)| score > s) {
                        best = Some((i, score));
                    }
                }
            }
            if let Some((i, _)) = best {
                let id = self.creatures[i].id;
                let lname = self.creatures[i].name.clone();
                let cname = self.cities[ci].name.clone();
                self.cities[ci].leader = id;
                self.log.push(LogEntry {
                    text: format!("{} LEADS {}", lname, cname),
                    color: LOG_INFO,
                });
            } else {
                self.cities[ci].leader = 0;
            }
        }
        // Clans gain prestige from their living members and the king.
        for ci in 0..self.clans.len() {
            if !self.clans[ci].alive {
                continue;
            }
            let cid = ci as u16;
            let mut count = 0u32;
            let mut lv = 0u32;
            for c in &self.creatures {
                if c.hp > 0.0 && c.clan == cid {
                    count += 1;
                    lv += c.level as u32;
                }
            }
            let cl = &mut self.clans[ci];
            cl.prestige = (cl.prestige + 1.0 + count as f32 * 0.05).min(999.0);
            if lv > 0 {
                let want = ((lv / 6) + 1).min(20) as u8;
                if want > cl.level {
                    cl.level = want;
                }
            }
        }
    }

    fn refresh_meta_alive(&mut self) {
        let klen = self.kingdoms.len();
        for i in 0..self.cultures.len() {
            let id = i as u16;
            let used = (1..klen).any(|k| self.kingdoms[k].alive && self.kingdoms[k].culture == id)
                || self.creatures.iter().any(|c| c.hp > 0.0 && c.culture == id);
            if !used {
                self.cultures[i].alive = false;
            }
        }
        for i in 0..self.religions.len() {
            let id = i as u16;
            let used = (1..klen).any(|k| self.kingdoms[k].alive && self.kingdoms[k].religion == id)
                || self.creatures.iter().any(|c| c.hp > 0.0 && c.religion == id);
            if !used {
                self.religions[i].alive = false;
            }
        }
        for i in 0..self.languages.len() {
            let id = i as u16;
            let used = (1..klen).any(|k| self.kingdoms[k].alive && self.kingdoms[k].language == id)
                || self.creatures.iter().any(|c| c.hp > 0.0 && c.language == id);
            if !used {
                self.languages[i].alive = false;
            }
        }
    }

    fn random_city(&mut self) -> Option<usize> {
        let ids: Vec<usize> = self
            .cities
            .iter()
            .enumerate()
            .filter(|(_, c)| c.alive)
            .map(|(i, _)| i)
            .collect();
        if ids.is_empty() {
            None
        } else {
            Some(ids[self.rng.index(ids.len())])
        }
    }

    fn update_disasters(&mut self, dt: f32) {
        self.disaster_timer -= dt;
        if self.disaster_timer > 0.0 {
            return;
        }
        self.disaster_timer = 26.0 + self.rng.f32() * 26.0;
        let mul = self.age.disaster_mul();
        if mul <= 0.0 || !self.laws.get(Law::NaturalDisasters) {
            return;
        }
        if !self.rng.chance((0.35 * mul).min(0.95)) {
            return;
        }
        let mut pt: Option<(f32, f32)> = None;
        for _ in 0..30 {
            let x = self.rng.range_f32(4.0, world_w() as f32 - 4.0);
            let y = self.rng.range_f32(4.0, world_h() as f32 - 4.0);
            let i = idx(x as usize, y as usize);
            if self.terrain[i].is_walkable() {
                pt = Some((x, y));
                break;
            }
        }
        let Some((x, y)) = pt else {
            return;
        };
        let size = 2 + self.rng.index(3) as i32;
        let heat = self.age == Age::Sun;
        match self.rng.index(8) {
            0 => {
                self.add_text(x, y - 1.0, "EARTHQUAKE!", LOG_WAR);
                self.log.push(LogEntry {
                    text: String::from("DRRR DRRR! THE GROUND IS SHAKING!"),
                    color: LOG_BAD,
                });
                self.p_earthquake(x, y, size + 1);
            }
            1 => {
                self.add_text(x, y - 1.0, "TORNADO!", LOG_WAR);
                self.log.push(LogEntry {
                    text: String::from("WHOOOOSH! A TORNADO HAS APPEARED!"),
                    color: LOG_BAD,
                });
                self.p_tornado(x, y, size);
            }
            2 => {
                self.add_text(x, y - 4.0, "METEORITE!", 0xFF9A3E);
                self.log.push(LogEntry {
                    text: String::from("WITH A SCREAMING NOISE SOMETHING HAS FALLEN FROM THE SKY!"),
                    color: LOG_WAR,
                });
                self.apply_meteor(x, y, 3);
            }
            3 => {
                self.add_text(x, y - 4.0, "DOOMED GLYPHS!", 0xB687F5);
                self.log.push(LogEntry {
                    text: String::from("A DOOMED GLYPH METEORITE PLUMMETS FROM THE SKY!"),
                    color: LOG_BAD,
                });
                self.apply_meteor(x, y, 3);
            }
            4 => {
                // A natural spawn cloud: rage, lightning, magic, ash or acid.
                let modes = [7u8, 4, 5, 6, 2];
                let mode = modes[self.rng.index(modes.len())];
                let brush = 2 + self.rng.index(2) as i32;
                self.p_element_cloud(x, y, brush, mode);
            }
            5 if heat => {
                let mut changed = 0;
                for _ in 0..90 {
                    let tx = self.rng.range(2, world_w() as i32 - 2);
                    let ty = self.rng.range(2, world_h() as i32 - 2);
                    let i = ty as usize * world_w() + tx as usize;
                    if self.structure[i] != Structure::None || self.fire[i] > 0 {
                        continue;
                    }
                    match self.terrain[i] {
                        Terrain::Grass => {
                            self.set_terrain_raw(i, Terrain::Sand);
                            changed += 1;
                        }
                        Terrain::Forest => {
                            self.set_terrain_raw(i, Terrain::Savanna);
                            changed += 1;
                        }
                        Terrain::Shallow | Terrain::Water if self.rng.chance(0.1) => {
                            self.set_terrain_raw(i, Terrain::Sand);
                            changed += 1;
                        }
                        _ => {}
                    }
                    if changed < 10 && self.rng.chance(0.06) {
                        self.ignite(i);
                    }
                    if changed >= 30 {
                        break;
                    }
                }
                self.add_text(x, y - 1.0, "HEATWAVE!", 0xFFB23E);
                self.log.push(LogEntry {
                    text: String::from("A BLAZING HEATWAVE HAS SWEPT ACROSS THE LAND!"),
                    color: LOG_BAD,
                });
            }
            6 => {
                self.p_tornado(x, y, size);
            }
            _ => {
                if heat {
                    self.log.push(LogEntry {
                        text: String::from("A BLAZING HEATWAVE HAS SWEPT ACROSS THE LAND!"),
                        color: LOG_BAD,
                    });
                }
                self.apply_meteor(x, y, 3);
            }
        }
    }

    fn event_spawn(&mut self, kind: CreatureKind, n: u32, fx: f32, fy: f32) -> u32 {
        let mut placed = 0;
        for _ in 0..n * 4 {
            if placed >= n || self.creatures.len() + 4 >= MAX_CREATURES {
                break;
            }
            let ang = self.rng.f32() * std::f32::consts::TAU;
            let rad = 5.0 + self.rng.f32() * 2.0;
            if self
                .add_creature(
                    kind,
                    fx + ang.cos() * rad,
                    fy + ang.sin() * rad,
                    0,
                    NO_CITY,
                    Role::Civilian,
                    0.0,
                )
                .is_some()
            {
                placed += 1;
            }
        }
        placed
    }

    fn update_other_disasters(&mut self, dt: f32) {
        self.event_timer -= dt;
        if self.event_timer > 0.0 {
            return;
        }
        self.event_timer = 34.0 + self.rng.f32() * 34.0;
        if !self.laws.get(Law::OtherDisasters) || !self.rng.chance(0.32) {
            return;
        }
        let Some(ci) = self.random_city() else {
            return;
        };
        let cname = self.cities[ci].name.clone();
        let (cx, cy) = (self.cities[ci].cx, self.cities[ci].cy);
        let fx = cx as f32 + 0.5;
        let fy = cy as f32 + 0.5;
        match self.rng.index(19) {
            0 => {
                // Raid: monsters appear near the city.
                let kinds = [
                    CreatureKind::Zombie,
                    CreatureKind::Skeleton,
                    CreatureKind::Bandit,
                    CreatureKind::Demon,
                ];
                let kind = kinds[self.rng.index(4)];
                let n = 2 + self.rng.index(3) as u32;
                let mut placed = 0;
                for _ in 0..n * 4 {
                    if placed >= n || self.creatures.len() + 4 >= MAX_CREATURES {
                        break;
                    }
                    let ang = self.rng.f32() * std::f32::consts::TAU;
                    let rad = 5.0 + self.rng.f32() * 2.0;
                    if self
                        .add_creature(
                            kind,
                            fx + ang.cos() * rad,
                            fy + ang.sin() * rad,
                            0,
                            NO_CITY,
                            Role::Civilian,
                            0.0,
                        )
                        .is_some()
                    {
                        placed += 1;
                    }
                }
                if placed > 0 {
                    self.add_text(fx, fy - 1.0, "RAID!", LOG_WAR);
                    self.log.push(LogEntry {
                        text: format!("MONSTERS RAID {}!", cname),
                        color: LOG_WAR,
                    });
                }
            }
            1 => {
                // Plague breaks out in the city.
                let r2 = 36.0;
                let mut sick = 0;
                for c in &mut self.creatures {
                    if sick >= 5 {
                        break;
                    }
                    if c.hp > 0.0 && c.kind.is_person() && c.city == ci && !c.infected && !c.traits.immune_plague() {
                        let dx = c.x - fx;
                        let dy = c.y - fy;
                        if dx * dx + dy * dy <= r2 {
                            c.infected = true;
                            sick += 1;
                        }
                    }
                }
                if sick > 0 {
                    self.add_text(fx, fy - 1.0, "PLAGUE!", 0x9BE06A);
                    self.log.push(LogEntry {
                        text: format!("A PLAGUE BREAKS OUT IN {}!", cname),
                        color: LOG_BAD,
                    });
                }
            }
            2 => {
                // Fire starts in the city.
                let mut lit = 0;
                for _ in 0..40 {
                    if lit >= 4 {
                        break;
                    }
                    let ang = self.rng.f32() * std::f32::consts::TAU;
                    let rad = self.rng.f32() * 4.0;
                    let x = (fx + ang.cos() * rad).floor() as i32;
                    let y = (fy + ang.sin() * rad).floor() as i32;
                    if in_bounds(x, y) {
                        let i = y as usize * world_w() + x as usize;
                        if self.ignite(i) {
                            lit += 1;
                        }
                    }
                }
                if lit > 0 {
                    self.log.push(LogEntry {
                        text: format!("FIRE BREAKS OUT IN {}!", cname),
                        color: LOG_BAD,
                    });
                }
            }
            3 => {
                // Heroes rise: people of the city are blessed.
                let r2 = 49.0;
                let mut n = 0;
                for c in &mut self.creatures {
                    if c.hp > 0.0 && c.kind.is_person() && c.city == ci {
                        let dx = c.x - fx;
                        let dy = c.y - fy;
                        if dx * dx + dy * dy <= r2 {
                            c.blessed = c.blessed.max(15.0);
                            c.hp = (c.hp + 8.0).min(c.max_hp);
                            n += 1;
                        }
                    }
                }
                if n > 0 {
                    self.add_text(fx, fy - 1.0, "HEROES RISE!", LOG_GOOD);
                    self.log.push(LogEntry {
                        text: format!("HEROES RISE IN {}!", cname),
                        color: LOG_GOOD,
                    });
                }
            }
            5 => {
                if self.event_spawn(CreatureKind::Bandit, 3, fx, fy) > 0 {
                    self.add_text(fx, fy - 1.0, "ASH BANDITS!", LOG_WAR);
                    self.log.push(LogEntry {
                        text: format!("ASH BANDITS FALL ON {}!", cname),
                        color: LOG_WAR,
                    });
                }
            }
            6 => {
                let p = self.event_spawn(CreatureKind::Bioblob, 1, fx, fy)
                    + self.event_spawn(CreatureKind::TumorMonster, 1, fx, fy);
                if p > 0 {
                    self.add_text(fx, fy - 1.0, "BIOMASS!", LOG_BAD);
                    self.log.push(LogEntry {
                        text: format!("A BIOMASS MONSTROSITY CREEPS INTO {}!", cname),
                        color: LOG_BAD,
                    });
                }
            }
            7 => {
                if self.event_spawn(CreatureKind::Dragon, 1, fx, fy) > 0 {
                    self.add_text(fx, fy - 1.0, "DRAGON!", LOG_WAR);
                    self.log.push(LogEntry {
                        text: format!("A DRAGON ARRIVES FROM FAR LANDS OVER {}!", cname),
                        color: LOG_WAR,
                    });
                }
            }
            8 => {
                let kind = if self.rng.chance(0.5) { CreatureKind::EvilMage } else { CreatureKind::WhiteMage };
                if self.event_spawn(kind, 1, fx, fy) > 0 {
                    self.add_text(fx, fy - 1.0, "WILD MAGE!", 0xB687F5);
                    self.log.push(LogEntry {
                        text: format!("A WILD MAGE VISITS {}!", cname),
                        color: LOG_BAD,
                    });
                }
            }
            9 => {
                if self.event_spawn(CreatureKind::LivingPlant, 2, fx, fy) > 0 {
                    self.add_text(fx, fy - 1.0, "GARDEN SURPRISE!", 0x8FE08F);
                    self.log.push(LogEntry {
                        text: format!("A GARDEN SURPRISE GROWS IN {}!", cname),
                        color: LOG_BAD,
                    });
                }
            }
            10 => {
                if self.event_spawn(CreatureKind::Greg, 1, fx, fy) > 0 {
                    self.add_text(fx, fy - 1.0, "GREG!", 0x9CCB4A);
                    self.log.push(LogEntry {
                        text: format!("GREG APPEARS IN {}!", cname),
                        color: LOG_INFO,
                    });
                }
            }
            11 => {
                if self.event_spawn(CreatureKind::ColdOne, 2, fx, fy) > 0 {
                    self.add_text(fx, fy - 1.0, "ICE ONES!", 0x86D7EE);
                    self.log.push(LogEntry {
                        text: format!("ICE ONES STEP OUT OF DREAMS IN {}!", cname),
                        color: LOG_BAD,
                    });
                }
            }
            12 => {
                let mut n = 0;
                for c in &mut self.creatures {
                    if c.hp > 0.0 && c.kind.is_person() && c.city == ci {
                        let dx = c.x - fx;
                        let dy = c.y - fy;
                        if dx * dx + dy * dy <= 49.0 && !c.traits.has(TraitKind::Madness) && self.rng.chance(0.5) {
                            c.traits.insert(TraitKind::Madness);
                            n += 1;
                        }
                    }
                }
                if n > 0 {
                    self.add_text(fx, fy - 1.0, "MAD THOUGHTS!", 0xB687F5);
                    self.log.push(LogEntry {
                        text: format!("MAD THOUGHTS SPREAD IN {}!", cname),
                        color: LOG_BAD,
                    });
                }
            }
            13 => {
                let p = self.event_spawn(CreatureKind::Necromancer, 1, fx, fy)
                    + self.event_spawn(CreatureKind::Skeleton, 3, fx, fy);
                if p > 0 {
                    self.add_text(fx, fy - 1.0, "NECROMANCER!", 0xB687F5);
                    self.log.push(LogEntry {
                        text: format!("AN UNDERGROUND NECROMANCER RISES IN {}!", cname),
                        color: LOG_WAR,
                    });
                }
            }
            14 => {
                if self.event_spawn(CreatureKind::Snowman, 2, fx, fy) > 0 {
                    self.add_text(fx, fy - 1.0, "SNOWMAN!", 0xE8F4FF);
                    self.log.push(LogEntry {
                        text: format!("A SUDDEN SNOWMAN APPEARS IN {}!", cname),
                        color: LOG_INFO,
                    });
                }
            }
            15 => {
                let p = self.event_spawn(CreatureKind::Ufo, 1, fx, fy)
                    + self.event_spawn(CreatureKind::Alien, 2, fx, fy);
                if p > 0 {
                    self.add_text(fx, fy - 1.0, "ALIEN INVASION!", 0x7BC660);
                    self.log.push(LogEntry {
                        text: format!("ALIENS INVADE {}!", cname),
                        color: LOG_WAR,
                    });
                }
            }
            16 => {
                if self.event_spawn(CreatureKind::Demon, 2, fx, fy) > 0 {
                    self.add_text(fx, fy - 1.0, "HELLSPAWN!", 0xFF7A6B);
                    self.log.push(LogEntry {
                        text: format!("HELLSPAWN BREAKS INTO {}!", cname),
                        color: LOG_WAR,
                    });
                }
            }
            17 => {
                if self.age == Age::Moon || self.rng.chance(0.25) {
                    let p = self.event_spawn(CreatureKind::Angle, 1, fx, fy)
                        + self.event_spawn(CreatureKind::Ghost, 2, fx, fy);
                    if p > 0 {
                        self.add_text(fx, fy - 1.0, "MOON HORRORS!", 0xC7F0FF);
                        self.log.push(LogEntry {
                            text: format!("MOON HORRORS HAUNT {}!", cname),
                            color: LOG_BAD,
                        });
                    }
                }
            }
            18 => {
                let (kind, label) = match self.age {
                    Age::Sun => (CreatureKind::FireElemental, "FIRE ELEMENTALS!"),
                    Age::Chaos => (CreatureKind::Demon, "INNER DEMONS!"),
                    Age::Despair => (CreatureKind::ColdOne, "ICE BABIES!"),
                    _ => (CreatureKind::Greg, "GREG!"),
                };
                if self.event_spawn(kind, 2, fx, fy) > 0 {
                    self.add_text(fx, fy - 1.0, label, LOG_BAD);
                    self.log.push(LogEntry {
                        text: format!("{} APPEAR IN {}!", label, cname),
                        color: LOG_BAD,
                    });
                }
            }
            _ => {
                // Treasure: a few people gain the golden tooth trait.
                let r2 = 49.0;
                let mut picks: Vec<usize> = Vec::new();
                for (i, c) in self.creatures.iter().enumerate() {
                    if picks.len() >= 3 {
                        break;
                    }
                    if c.hp > 0.0
                        && c.kind.is_person()
                        && c.city == ci
                        && !c.traits.has(TraitKind::GoldenTooth)
                    {
                        let dx = c.x - fx;
                        let dy = c.y - fy;
                        if dx * dx + dy * dy <= r2 {
                            picks.push(i);
                        }
                    }
                }
                if !picks.is_empty() {
                    for i in &picks {
                        let mut m = self.creatures[*i].traits;
                        m.insert(TraitKind::GoldenTooth);
                        self.set_traits(*i, m);
                    }
                    self.add_text(fx, fy - 1.0, "TREASURE!", LOG_GOLD);
                    self.log.push(LogEntry {
                        text: format!("A TREASURE IS FOUND IN {}!", cname),
                        color: LOG_GOLD,
                    });
                }
            }
        }
    }

    fn seed_initial_trees(&mut self) {
        let n = world_n();
        let seed = self.seed;
        let w = world_w();
        for i in 0..n {
            if self.structure[i] != Structure::None {
                continue;
            }
            let t = self.terrain[i];
            let sp = self.tile_tree_species(i);
            if sp == 0 {
                continue;
            }
            let x = (i % w) as i32;
            let y = (i / w) as i32;
            let density = match t {
                Terrain::Forest => 0.74,
                Terrain::Savanna => 0.34,
                Terrain::Hills => 0.22,
                _ => 0.62,
            };
            let h = hash2(x, y, seed ^ 0x7EE5);
            if h >= density {
                continue;
            }
            let hv = hash2(x, y, seed ^ 0x71E3);
            let (stage, grow): (u8, u8) = if hv < 0.14 {
                (0, (hv * 6.0 * 255.0) as u8)
            } else if hv < 0.30 {
                (1, ((hv - 0.14) * 6.0 * 255.0) as u8)
            } else {
                (2, 255)
            };
            self.trees[i] = sp | (stage << 6);
            self.tree_grow[i] = grow;
        }
    }

    /// Tree species for a tile. Sand gets palm near water and cactus elsewhere.
    fn tile_tree_species(&self, i: usize) -> u8 {
        let t = self.terrain[i];
        if t == Terrain::Sand {
            let w = world_w() as i32;
            let x = (i % world_w()) as i32;
            let y = (i / world_w()) as i32;
            for dy in -2i32..=2 {
                for dx in -2i32..=2 {
                    let nx = x + dx;
                    let ny = y + dy;
                    if nx < 0 || ny < 0 || nx >= w || ny >= world_h() as i32 {
                        continue;
                    }
                    if self.terrain[ny as usize * w as usize + nx as usize].is_water() {
                        return 14;
                    }
                }
            }
            return 15;
        }
        if t == Terrain::Celestial {
            let x = (i % world_w()) as i32;
            let y = (i / world_w()) as i32;
            if hash2(x, y, self.seed ^ 0xCE1E) < 0.25 {
                return TREE_CELESTIAL_BIG;
            }
        }
        if t == Terrain::Savanna {
            let x = (i % world_w()) as i32;
            let y = (i / world_w()) as i32;
            if hash2(x, y, self.seed ^ 0xBA0B) < 0.3 {
                return 16;
            }
        }
        terrain_tree_species(t)
    }

    /// Plant a tree of the ground's species on tile `i` with chance
    /// `density`. Used by biome tools, Fertilize and plant growth.
    fn plant_tree_at(&mut self, i: usize, density: f32) -> bool {
        let sp = self.tile_tree_species(i);
        self.plant_species_at(i, sp, density)
    }

    /// Plant a tree of species `sp` on tile `i` with chance `density`.
    fn plant_species_at(&mut self, i: usize, sp: u8, density: f32) -> bool {
        if sp == 0
            || self.trees[i] != 0
            || self.structure[i] != Structure::None
            || self.fire[i] != 0
            || self.lava_ttl[i] > 0
        {
            return false;
        }
        let x = (i % world_w()) as i32;
        let y = (i / world_w()) as i32;
        let hv = hash2(
            x,
            y,
            self.seed ^ (self.tick_count as u32).wrapping_mul(97) ^ 0x5EED,
        );
        if hv >= density {
            return false;
        }
        let sv = hash2(x, y, self.seed ^ 0x77);
        let (stage, grow): (u8, u8) = if sv < 0.45 {
            (2, 255)
        } else if sv < 0.75 {
            (1, (hash2(x, y, self.seed ^ 0x51A6E) * 150.0) as u8)
        } else {
            (0, (hash2(x, y, self.seed ^ 0x5A9) * 120.0) as u8)
        };
        self.trees[i] = sp | (stage << 6);
        self.tree_grow[i] = grow;
        true
    }

    fn update_trees(&mut self, dt: f32) {
        self.tree_timer += dt;
        if self.tree_timer < 0.25 {
            return;
        }
        let step = self.tree_timer;
        self.tree_timer = 0.0;
        // Trees Growth law, drought, and frost stop tree growth.
        if !self.laws.get(Law::TreesGrowth)
            || matches!(self.age, Age::Sun | Age::Ice | Age::Despair)
        {
            return;
        }
        let fast = self.laws.get(Law::FastTrees);
        let plants = self.laws.get(Law::PlantsGrowth);
        let high = self.laws.get(Law::HighFloraDensity);
        let random_seeds = self.laws.get(Law::RandomSeeds);
        let rate = step
            * (255.0 / 10.0)
            * (if fast { 5.0 } else { 1.0 })
            * (if plants { 1.25 } else { 1.0 })
            * (if high { 1.5 } else { 1.0 });
        let n = world_n();
        for i in 0..n {
            let code = self.trees[i];
            if code == 0 || (code & 0x3F) == TREE_DEAD {
                continue;
            }
            let stage = code >> 6;
            if stage >= 2 {
                continue;
            }
            let g = self.tree_grow[i] as f32 + rate;
            if g >= 255.0 {
                let ns = stage + 1;
                self.trees[i] = (code & 0x3F) | (ns << 6);
                self.tree_grow[i] = if ns >= 2 { 255 } else { (g - 255.0).min(255.0) as u8 };
            } else {
                self.tree_grow[i] = g as u8;
            }
        }
        // Full grown trees drop seeds nearby. Laws make this faster.
        let tries = 2
            + if plants { 2 } else { 0 }
            + if high { 4 } else { 0 }
            + if random_seeds { 2 } else { 0 }
            + if fast { 1 } else { 0 };
        let mut lr = TreeRng::new(
            self.seed
                ^ self.tick_count.wrapping_mul(2_654_435_761) as u32
                ^ 0x51ED,
        );
        for _ in 0..tries {
            let i = lr.below(n as u32) as usize;
            let code = self.trees[i];
            if code == 0 || (code >> 6) < 2 || (code & 0x3F) == TREE_DEAD {
                continue;
            }
            if !lr.chance(if random_seeds { 0.75 } else { 0.40 }) {
                continue;
            }
            self.try_spread_seed_with(i, &mut lr);
        }
        // Random Seeds drops new saplings on open land anywhere in the world.
        if random_seeds {
            let scatter = 12 + if high { 6 } else { 0 };
            for _ in 0..scatter {
                let i = lr.below(n as u32) as usize;
                if self.trees[i] != 0
                    || self.structure[i] != Structure::None
                    || self.fire[i] > 0
                    || self.lava_ttl[i] > 0
                {
                    continue;
                }
                let t = self.terrain[i];
                let sp = self.tile_tree_species(i);
                if sp == 0 && t != Terrain::Grass {
                    continue;
                }
                if !lr.chance(0.6) {
                    continue;
                }
                let nsp = if sp != 0 { sp } else { 1 };
                self.trees[i] = nsp;
                self.tree_grow[i] = 0;
            }
        }
    }

    fn try_spread_seed_with(&mut self, i: usize, lr: &mut TreeRng) -> bool {
        let code = self.trees.get(i).copied().unwrap_or(0);
        if code == 0 || (code >> 6) < 2 || (code & 0x3F) == TREE_DEAD {
            return false;
        }
        let sp = code & 0x3F;
        let w = world_w();
        let h = world_h();
        let x = (i % w) as i32;
        let y = (i / w) as i32;
        let dx = lr.range(-3, 4);
        let dy = lr.range(-3, 4);
        if dx == 0 && dy == 0 {
            return false;
        }
        let tx = x + dx;
        let ty = y + dy;
        if tx < 1 || ty < 1 || tx >= w as i32 - 1 || ty >= h as i32 - 1 {
            return false;
        }
        let ti = ty as usize * w + tx as usize;
        if self.trees[ti] != 0
            || self.structure[ti] != Structure::None
            || self.fire[ti] > 0
            || self.lava_ttl[ti] > 0
        {
            return false;
        }
        let t = self.terrain[ti];
        let tsp = terrain_tree_species(t);
        let no_borders = self.laws.get(Law::RootsWithoutBorders);
        if no_borders {
            if !t.is_walkable() {
                return false;
            }
        } else if t != Terrain::Grass && tsp == 0 {
            return false;
        }
        // The young tree keeps the parent species, even across biomes.
        self.trees[ti] = sp;
        self.tree_grow[ti] = 0;
        true
    }

    /// Give a felled tree's yield to the city that owns the tile.
    fn harvest_tree(&mut self, i: usize, sp: u8) {
        let (wood, food, gold, shield) = tree_yield(sp);
        let cg = self.city_grid[i] as usize;
        if cg == 0 || cg > self.cities.len() || !self.cities[cg - 1].alive {
            return;
        }
        let c = &mut self.cities[cg - 1];
        c.wood = (c.wood + wood).min(120.0);
        c.food = (c.food + food).min(40.0);
        c.gold = (c.gold + gold).min(300.0);
        if shield > 0.0 {
            let tx = (i % world_w()) as f32 + 0.5;
            let ty = (i / world_w()) as f32 + 0.5;
            let mut given = 0;
            for cr in &mut self.creatures {
                if cr.hp > 0.0
                    && cr.city == cg - 1
                    && (cr.x - tx).abs() <= 5.0
                    && (cr.y - ty).abs() <= 5.0
                {
                    cr.blessed = cr.blessed.max(shield);
                    given += 1;
                    if given >= 3 {
                        break;
                    }
                }
            }
        }
    }

    fn update_woodcutters(&mut self, _dt: f32) {
        let n = world_n();
        // 1. Trees that are shaking finish and fall. A full tree gives 5 wood.
        // Full trees keep tree_grow = 255; while shaking it counts down.
        let mut lr = TreeRng::new(
            self.seed
                ^ self.tick_count.wrapping_mul(2_654_435_761) as u32
                ^ 0xA11CE,
        );
        let mut falls: Vec<(usize, usize, u8)> = Vec::new();
        for i in 0..n {
            let code = self.trees[i];
            let sp = code & 0x3F;
            if code == 0 || (code >> 6) < 2 || sp == TREE_DEAD {
                continue;
            }
            let g = self.tree_grow[i];
            if g >= 255 {
                continue;
            }
            if g > 1 {
                self.tree_grow[i] = g - 1;
            } else {
                self.trees[i] = 0;
                self.tree_grow[i] = 0;
                let cg = self.city_grid[i] as usize;
                falls.push((i, cg, sp));
            }
        }
        for (i, cg, sp) in falls {
            // Bark Bites Back and Corrupted land can wake a felled tree.
            let wakes = (self.terrain[i] == Terrain::Corrupted
                || self.laws.get(Law::BarkBitesBack))
                && lr.chance(0.2);
            if wakes {
                let tx = (i % world_w()) as f32 + 0.5;
                let ty = (i / world_w()) as f32 + 0.5;
                if self.creatures.len() + 4 < MAX_CREATURES {
                    let _ = self.add_creature(
                        CreatureKind::LivingPlant,
                        tx,
                        ty,
                        0,
                        NO_CITY,
                        Role::Civilian,
                        0.0,
                    );
                }
                continue;
            }
            let _ = cg;
            self.harvest_tree(i, sp);
            let tx = (i % world_w()) as f32 + 0.5;
            let ty = (i / world_w()) as f32 + 0.5;
            for k in 0..6 {
                let vx = (k as f32 - 2.5) * 0.35;
                let col = match k % 3 {
                    0 => 0x8A5A32,
                    1 => 0x5AA34A,
                    _ => 0x3F8F46,
                };
                self.emit(
                    tx,
                    ty,
                    vx,
                    -1.0 - (k as f32) * 0.15,
                    0.6,
                    0.3,
                    0.3,
                    col,
                    1.8,
                );
            }
        }
        // 2. Cities start chopping a full tree in their land. Celestial trees
        // are sacred and stay. The tree shakes for a short time before it falls.
        let ncities = self.cities.len();
        let mut starts: Vec<(usize, usize)> = Vec::new();
        for ci in 0..ncities {
            let (alive, pop, cx, cy, level) = {
                let c = &self.cities[ci];
                (c.alive, c.pop, c.cx as i32, c.cy as i32, c.level as i32)
            };
            if !alive || pop < 3 {
                continue;
            }
            if !lr.chance(0.11) {
                continue;
            }
            let rad = 3 + level * 2;
            for _ in 0..28 {
                let x = cx + lr.range(-rad, rad + 1);
                let y = cy + lr.range(-rad, rad + 1);
                if !in_bounds(x, y) {
                    continue;
                }
                let i = y as usize * world_w() + x as usize;
                if self.city_grid[i] != (ci + 1) as u16 {
                    continue;
                }
                let code = self.trees[i];
                if code == 0 || (code >> 6) < 2 || (code & 0x3F) == TREE_DEAD {
                    continue;
                }
                if (code & 0x3F) == 13 {
                    // Celestial trees cannot be chopped by cities.
                    continue;
                }
                if self.tree_grow[i] != 255 || self.structure[i] != Structure::None || self.fire[i] != 0
                {
                    continue;
                }
                starts.push((ci, i));
                break;
            }
        }
        for (_ci, i) in starts {
            self.tree_grow[i] = 3;
            let tx = (i % world_w()) as f32 + 0.5;
            let ty = (i / world_w()) as f32 + 0.5;
            for k in 0..2 {
                self.emit(
                    tx,
                    ty - 0.1,
                    if k == 0 { -0.3 } else { 0.3 },
                    -0.5,
                    0.4,
                    0.25,
                    0.25,
                    0x7BC660,
                    0.9,
                );
            }
        }
    }

    fn update_biomes(&mut self, _dt: f32) {
        if self.tick_count % 15 != 0 {
            return;
        }
        let grass = self.laws.get(Law::GrowGrass);
        let plants = self.laws.get(Law::PlantsGrowth);
        let over = self.laws.get(Law::BiomesOvergrowth);
        let erosion = self.laws.get(Law::Erosion);
        let fast_trees = self.laws.get(Law::FastTrees);
        let high_flora = self.laws.get(Law::HighFloraDensity);
        let no_borders = self.laws.get(Law::RootsWithoutBorders);
        let cold = self.laws.get(Law::ForeverCold) || self.age == Age::Ice;
        let ash_age = self.age == Age::Ash;
        if !(grass
            || plants
            || over
            || erosion
            || cold
            || ash_age
            || fast_trees
            || high_flora
            || no_borders)
        {
            return;
        }
        let mut ops: Vec<(usize, Terrain)> = Vec::new();
        for _ in 0..120 {
            let x = self.rng.range(2, world_w() as i32 - 2);
            let y = self.rng.range(2, world_h() as i32 - 2);
            let i = y as usize * world_w() + x as usize;
            if self.structure[i] != Structure::None || self.owner[i] != 0 || self.fire[i] > 0 {
                continue;
            }
            let t = self.terrain[i];
            let nbs = neighbors4_of(x, y);
            let (mut n_grass, mut n_forest, mut n_water, mut n_snow) = (false, false, false, false);
            let mut n_biome: Option<Terrain> = None;
            for &n in &nbs {
                let nt = self.terrain[n];
                if nt == Terrain::Grass {
                    n_grass = true;
                } else if nt == Terrain::Forest {
                    n_forest = true;
                } else if nt.is_water() {
                    n_water = true;
                } else if nt == Terrain::Snow {
                    n_snow = true;
                } else if nt.is_biome() && n_biome.is_none() {
                    n_biome = Some(nt);
                }
            }
            let mut out: Option<Terrain> = None;
            match t {
                Terrain::Sand => {
                    if cold {
                        out = Some(Terrain::Snow);
                    } else if grass && n_grass && self.rng.chance(0.12) {
                        out = Some(Terrain::Grass);
                    } else if over && !n_water && n_biome.is_some() && self.rng.chance(0.05) {
                        out = n_biome;
                    }
                }
                Terrain::Grass => {
                    if cold {
                        out = Some(Terrain::Snow);
                    } else if ash_age && self.rng.chance(0.05) {
                        out = Some(Terrain::Ash);
                    } else if (plants || fast_trees)
                        && n_forest
                        && self.rng.chance(
                            (if fast_trees { 0.14 } else { 0.07 })
                                + (if high_flora { 0.06 } else { 0.0 }),
                        )
                    {
                        out = Some(Terrain::Forest);
                    } else if (over || no_borders)
                        && n_biome.is_some()
                        && self.rng.chance(if high_flora { 0.16 } else { 0.10 })
                    {
                        out = n_biome;
                    } else if erosion && n_water && self.rng.chance(0.05) {
                        out = Some(Terrain::Sand);
                    }
                }
                Terrain::Forest => {
                    if cold {
                        out = Some(Terrain::Snow);
                    } else if ash_age && self.rng.chance(0.05) {
                        out = Some(Terrain::Ash);
                    } else if (over || no_borders)
                        && n_biome.is_some()
                        && self.rng.chance(if high_flora { 0.12 } else { 0.08 })
                    {
                        out = n_biome;
                    }
                }
                Terrain::Savanna
                | Terrain::Jungle
                | Terrain::Swamp
                | Terrain::Corrupted
                | Terrain::Enchanted => {
                    if cold {
                        out = Some(Terrain::Snow);
                    } else if plants && n_forest && self.rng.chance(0.05) {
                        out = Some(Terrain::Forest);
                    } else if erosion && n_water && self.rng.chance(0.05) {
                        out = Some(Terrain::Sand);
                    } else if over
                        && n_biome.is_some()
                        && n_biome != Some(t)
                        && self.rng.chance(0.05)
                    {
                        out = n_biome;
                    }
                }
                t if t.is_biome() => {
                    if cold {
                        out = Some(Terrain::Snow);
                    } else if plants && n_forest && self.rng.chance(0.04) {
                        out = Some(Terrain::Forest);
                    } else if erosion && n_water && self.rng.chance(0.04) {
                        out = Some(Terrain::Sand);
                    } else if over
                        && n_biome.is_some()
                        && n_biome != Some(t)
                        && self.rng.chance(0.05)
                    {
                        out = n_biome;
                    }
                }
                Terrain::Hills => {
                    if cold && self.rng.chance(0.4) {
                        out = Some(Terrain::Snow);
                    } else if erosion && n_water && self.rng.chance(0.03) {
                        out = Some(Terrain::Sand);
                    } else if over && n_biome.is_some() && self.rng.chance(0.04) {
                        out = n_biome;
                    }
                }
                Terrain::Snow => {
                    if !cold && n_snow && plants && n_forest && self.rng.chance(0.05) {
                        out = Some(Terrain::Grass);
                    }
                }
                Terrain::Ash => {
                    if grass && !ash_age && n_grass && self.rng.chance(0.05) {
                        out = Some(Terrain::Grass);
                    }
                }
                _ => {}
            }
            if let Some(nt) = out {
                ops.push((i, nt));
                if ops.len() >= 28 {
                    break;
                }
            }
        }
        let trees_rest = !matches!(self.age, Age::Sun | Age::Ice | Age::Despair);
        for (i, nt) in ops {
            if self.structure[i] == Structure::None
                && self.terrain[i].is_walkable()
                && self.fire[i] == 0
                && self.owner[i] == 0
            {
                self.set_terrain_raw(i, nt);
                // New biome land grows matching trees when trees can rest.
                if trees_rest {
                    if nt == Terrain::Grass {
                        self.plant_species_at(i, 1, 0.55);
                    } else if nt != Terrain::Sand {
                        self.plant_tree_at(i, 0.55);
                    }
                }
            }
        }
    }

    fn update_particles(&mut self, dt: f32) {
        for p in &mut self.particles {
            p.life -= dt;
            p.vy += p.gravity * dt;
            p.x += p.vx * dt;
            p.y += p.vy * dt;
        }
        self.particles.retain(|p| p.life > 0.0);
        for b in &mut self.bolts {
            b.life -= dt;
        }
        self.bolts.retain(|b| b.life > 0.0);
        for t in &mut self.texts {
            t.life -= dt;
            t.y -= dt * 0.5;
        }
        self.texts.retain(|t| t.life > 0.0);
    }
}

fn can_occupy(terrain: &[Terrain], x: f32, y: f32, hab: Habitat) -> bool {
    let ix = x.floor() as i32;
    let iy = y.floor() as i32;
    if !in_bounds(ix, iy) {
        return false;
    }
    let t = terrain[iy as usize * world_w() + ix as usize];
    match hab {
        Habitat::Land => t.is_walkable(),
        Habitat::Water => t.is_water(),
        Habitat::Amphibious => t.is_walkable() || t.is_water(),
        Habitat::Air => true,
    }
}

fn move_species(
    c: &mut Creature,
    tx: f32,
    ty: f32,
    speed: f32,
    dt: f32,
    terrain: &[Terrain],
    rng: &mut Rng,
    hab: Habitat,
) -> bool {
    let dx = tx - c.x;
    let dy = ty - c.y;
    let dist = (dx * dx + dy * dy).sqrt();
    if dist < 0.12 {
        return true;
    }
    let step = speed * dt;
    let ux = dx / dist;
    let uy = dy / dist;
    let nx = (c.x + ux * step).clamp(0.05, world_w() as f32 - 0.05);
    let ny = (c.y + uy * step).clamp(0.05, world_h() as f32 - 0.05);
    if can_occupy(terrain, nx, ny, hab) {
        c.x = nx;
        c.y = ny;
        return true;
    }
    if can_occupy(terrain, nx, c.y, hab) {
        c.x = nx;
        return true;
    }
    if can_occupy(terrain, c.x, ny, hab) {
        c.y = ny;
        return true;
    }
    let side = if rng.f32() < 0.5 { 1.0 } else { -1.0 };
    let sx = (c.x - uy * side * step * 0.8).clamp(0.05, world_w() as f32 - 0.05);
    let sy = (c.y + ux * side * step * 0.8).clamp(0.05, world_h() as f32 - 0.05);
    if can_occupy(terrain, sx, sy, hab) {
        c.x = sx;
        c.y = sy;
        return true;
    }
    false
}

fn weapon_from_item(item: &items::Item) -> Weapon {
    match item.cat {
        ItemCat::Axe => Weapon::Axe,
        ItemCat::Hammer => Weapon::Warhammer,
        ItemCat::Bow => Weapon::Bow,
        ItemCat::Sword | ItemCat::Spear => Weapon::Sword,
        ItemCat::Special => {
            let n = item.name.as_str();
            if n.contains("STAFF") || n.contains("BLASTER") || n.contains("SHOTGUN") {
                Weapon::Bow
            } else if n.contains("HAMMER") {
                Weapon::Warhammer
            } else if n.contains("AXE") {
                Weapon::Axe
            } else {
                Weapon::Sword
            }
        }
        _ => Weapon::Fists,
    }
}

fn move_creature(
    c: &mut Creature,
    tx: f32,
    ty: f32,
    speed: f32,
    dt: f32,
    terrain: &[Terrain],
    rng: &mut Rng,
) -> bool {
    let dx = tx - c.x;
    let dy = ty - c.y;
    let dist = (dx * dx + dy * dy).sqrt();
    if dist < 0.12 {
        return true;
    }
    let step = speed * dt;
    let ux = dx / dist;
    let uy = dy / dist;
    let nx = (c.x + ux * step).clamp(0.05, world_w() as f32 - 0.05);
    let ny = (c.y + uy * step).clamp(0.05, world_h() as f32 - 0.05);
    if can_stand(terrain, nx, ny) {
        c.x = nx;
        c.y = ny;
        return true;
    }
    if can_stand(terrain, nx, c.y) {
        c.x = nx;
        return true;
    }
    if can_stand(terrain, c.x, ny) {
        c.y = ny;
        return true;
    }
    let side = if rng.f32() < 0.5 { 1.0 } else { -1.0 };
    let sx = (c.x - uy * side * step * 0.8).clamp(0.05, world_w() as f32 - 0.05);
    let sy = (c.y + ux * side * step * 0.8).clamp(0.05, world_h() as f32 - 0.05);
    if can_stand(terrain, sx, sy) {
        c.x = sx;
        c.y = sy;
        return true;
    }
    false
}

impl Game {
    fn emit_blood(&mut self, x: f32, y: f32, count: u32) {
        for _ in 0..count {
            let vx = self.rng.range_f32(-1.2, 1.2);
            let vy = self.rng.range_f32(-1.6, 0.2);
            let life = 0.25 + self.rng.f32() * 0.25;
            let color = [0xD44B3E, 0xE86A4A, 0x8F2E2A][self.rng.index(3)];
            self.emit(x, y, vx, vy, life, 0.28, 0.28, color, 5.0);
        }
    }

    fn update_creatures(&mut self, dt: f32) {
        let n = self.creatures.len();
        let mut captures: Vec<(usize, u16)> = Vec::new();
        for i in 0..n {
            if self.creatures[i].hp <= 0.0 {
                continue;
            }
            self.creatures[i].age += dt;
            self.creatures[i].think -= dt;
            self.creatures[i].attack_cd -= dt;

            let mut dmg = 0.0f32;
            // Hunger: creatures lose fullness and eat from city food stores.
            if self.laws.get(Law::Hunger) {
                let h = (self.creatures[i].hunger - dt * 0.5).max(0.0);
                self.creatures[i].hunger = h;
                if h < 70.0 {
                    let ci = self.creatures[i].city;
                    let fed = ci != NO_CITY
                        && self.cities.get(ci).map_or(false, |c| c.alive && c.food >= 0.8);
                    if fed {
                        self.creatures[i].hunger = (h + dt * 3.0).min(100.0);
                    }
                }
                if self.creatures[i].hunger <= 0.0 {
                    dmg += 0.6 * dt;
                }
            }
            let (fx, fy) = (self.creatures[i].x, self.creatures[i].y);
            let cx = fx.floor() as i32;
            let cy = fy.floor() as i32;
            let tr = self.creatures[i].traits;
            if tr.immune_fire() {
                self.creatures[i].burning = 0.0;
            }
            if tr.immune_poison() {
                self.creatures[i].poisoned = 0.0;
            }
            if in_bounds(cx, cy) {
                let ti = cy as usize * world_w() + cx as usize;
                if self.terrain[ti] == Terrain::Lava && !tr.immune_fire() {
                    dmg += 12.0 * dt;
                }
                if self.fire[ti] > 0 && !tr.immune_fire() && self.creatures[i].burning < 1.5 {
                    self.creatures[i].burning = 1.5;
                }
            }
            if self.creatures[i].burning > 0.0 {
                self.creatures[i].burning = (self.creatures[i].burning - dt).max(0.0);
                dmg += 2.6 * dt * if tr.has(TraitKind::SkinBurns) { 1.6 } else { 1.0 };
                if self.rng.chance(0.10) {
                    let vx = self.rng.range_f32(-0.3, 0.3);
                    let vy = self.rng.range_f32(-1.4, -0.5);
                    let color = [0xFFB23E, 0xFF7A2E, 0xFFE27A][self.rng.index(3)];
                    self.emit(fx, fy, vx, vy, 0.5, 0.26, 0.26, color, -0.4);
                }
            }
            if self.creatures[i].bleeding > 0.0 {
                self.creatures[i].bleeding = (self.creatures[i].bleeding - dt).max(0.0);
                dmg += 1.1 * dt;
                if self.rng.chance(0.08) {
                    self.emit_blood(fx, fy, 1);
                }
            }
            if self.creatures[i].poisoned > 0.0 {
                self.creatures[i].poisoned = (self.creatures[i].poisoned - dt).max(0.0);
                dmg += 0.7 * dt;
                if self.rng.chance(0.05) {
                    let vx = self.rng.range_f32(-0.3, 0.3);
                    let vy = self.rng.range_f32(-0.9, -0.3);
                    let color = [0x7BD36B, 0xA6E06A, 0x4D9B52][self.rng.index(3)];
                    self.emit(fx, fy, vx, vy, 0.6, 0.26, 0.26, color, -0.2);
                }
            }
            if self.creatures[i].blessed > 0.0 {
                self.creatures[i].blessed = (self.creatures[i].blessed - dt).max(0.0);
                let max_hp = self.creatures[i].max_hp;
                self.creatures[i].hp = (self.creatures[i].hp + 0.4 * dt).min(max_hp);
                if self.rng.chance(0.04) {
                    let vx = self.rng.range_f32(-0.2, 0.2);
                    let vy = self.rng.range_f32(-1.0, -0.3);
                    let color = [0xFFE88A, 0xFFF3C4, 0xF2C14E][self.rng.index(3)];
                    self.emit(fx, fy, vx, vy, 0.6, 0.24, 0.24, color, -0.2);
                }
            }
            // Trait health effects, auras and bursts.
            let mut trait_heal = 0.0f32;
            if tr.has(TraitKind::Regeneration) {
                trait_heal += 0.5;
            }
            if tr.has(TraitKind::Gluttonous) {
                trait_heal += 0.2;
            }
            if tr.has(TraitKind::Sunblessed) && !self.is_night() {
                trait_heal += self.creatures[i].max_hp * 0.01;
            }
            if in_bounds(cx, cy) {
                let here = self.terrain[cy as usize * world_w() + cx as usize];
                if tr.has(TraitKind::FungiFriend) && here == Terrain::Mushroom {
                    trait_heal += 0.4;
                }
                trait_heal += tr.weather_heal(self.weather, here == Terrain::Sand);
            }
            if trait_heal > 0.0 {
                let max_hp = self.creatures[i].max_hp;
                self.creatures[i].hp = (self.creatures[i].hp + trait_heal * dt).min(max_hp);
            }
            if tr.has(TraitKind::Heliophobia) && !self.is_night() {
                dmg += 0.9 * dt;
            }
            if (tr.has(TraitKind::BurningFeet) || tr.has(TraitKind::Pyromaniac))
                && in_bounds(cx, cy)
                && self.rng.chance(0.3 * dt)
            {
                self.ignite(cy as usize * world_w() + cx as usize);
            }
            if tr.has(TraitKind::FlowerPrints) && in_bounds(cx, cy) && self.rng.chance(0.4 * dt) {
                let ti = cy as usize * world_w() + cx as usize;
                if self.terrain[ti] == Terrain::Grass
                    && self.structure[ti] == Structure::None
                    && self.city_grid[ti] == 0
                {
                    self.set_terrain_raw(ti, Terrain::Forest);
                    self.plant_tree_at(ti, 0.85);
                }
            }
            if tr.has(TraitKind::LightLamp) && self.rng.chance(0.25 * dt) {
                let vx = self.rng.range_f32(-0.2, 0.2);
                let vy = self.rng.range_f32(-0.8, -0.2);
                self.emit(fx, fy, vx, vy, 0.6, 0.2, 0.2, 0xFFE88A, -0.2);
            }
            if tr.has(TraitKind::Shiny) && self.rng.chance(0.3 * dt) {
                let vx = self.rng.range_f32(-0.3, 0.3);
                let vy = self.rng.range_f32(-1.0, -0.3);
                let col = [0xFFFFFF, 0xC8F4FF, 0xFFF3C4][self.rng.index(3)];
                self.emit(fx, fy, vx, vy, 0.5, 0.22, 0.22, col, -0.2);
            }
            if tr.has(TraitKind::MarkOfDeath) && self.rng.chance(0.02 * dt) {
                let mh = self.creatures[i].max_hp;
                dmg += mh * 0.30;
                self.add_text(fx, fy - 0.7, "DEATH MARK", 0xF06A5A);
            }
            if !tr.immune_stun()
                && (tr.has(TraitKind::Unlucky) || tr.has(TraitKind::Clumsy))
                && self.rng.chance(0.05 * dt)
            {
                self.creatures[i].stunned = self.creatures[i].stunned.max(0.8);
            }
            if tr.aura_healing() && self.rng.chance(0.5 * dt) {
                for j in 0..n {
                    let o = &mut self.creatures[j];
                    if o.hp <= 0.0 {
                        continue;
                    }
                    let dx = o.x - fx;
                    let dy = o.y - fy;
                    if dx * dx + dy * dy <= 10.0 {
                        if o.infected && !o.traits.has(TraitKind::Plague) && !o.traits.carrier() {
                            o.infected = false;
                        }
                        if !o.traits.immune_poison() {
                            o.poisoned = 0.0;
                        }
                        if j != i && o.hp < o.max_hp {
                            o.hp = (o.hp + 3.0).min(o.max_hp);
                        }
                    }
                }
            }
            if tr.aura_cold() && self.rng.chance(0.4 * dt) {
                for j in 0..n {
                    if j == i || self.creatures[j].hp <= 0.0 {
                        continue;
                    }
                    let can_freeze = !self.creatures[j].traits.immune_stun();
                    let dx = self.creatures[j].x - fx;
                    let dy = self.creatures[j].y - fy;
                    if can_freeze && dx * dx + dy * dy <= 6.25 {
                        self.creatures[j].stunned = self.creatures[j].stunned.max(0.4);
                    }
                }
            }
            if tr.heartbeat() && self.rng.chance(0.12 * dt) {
                for j in 0..n {
                    if j == i || self.creatures[j].hp <= 0.0 {
                        continue;
                    }
                    let can_stun = !self.creatures[j].traits.immune_stun();
                    let dx = self.creatures[j].x - fx;
                    let dy = self.creatures[j].y - fy;
                    if can_stun && dx * dx + dy * dy <= 6.25 {
                        self.creatures[j].stunned = self.creatures[j].stunned.max(1.5);
                    }
                }
            }
            if tr.whirlwind() && self.rng.chance(0.4 * dt) {
                for j in 0..n {
                    if j == i || self.creatures[j].hp <= 0.0 {
                        continue;
                    }
                    if self.creatures[j].traits.immune_stun() {
                        continue;
                    }
                    let dx = self.creatures[j].x - fx;
                    let dy = self.creatures[j].y - fy;
                    if dx * dx + dy * dy <= 4.84 {
                        let ang = self.rng.f32() * std::f32::consts::TAU;
                        let nx = (self.creatures[j].x + ang.cos() * 0.7).clamp(0.05, world_w() as f32 - 0.05);
                        let ny = (self.creatures[j].y + ang.sin() * 0.7).clamp(0.05, world_h() as f32 - 0.05);
                        if can_stand(&self.terrain, nx, ny) {
                            self.creatures[j].x = nx;
                            self.creatures[j].y = ny;
                        }
                        self.creatures[j].stunned = self.creatures[j].stunned.max(0.3);
                    }
                }
            }
            if tr.rat_king() && self.rng.chance(0.04 * dt) && self.creatures.len() < MAX_CREATURES - 4 {
                let rats = self
                    .creatures
                    .iter()
                    .filter(|c| c.kind == CreatureKind::Rat && c.hp > 0.0)
                    .count();
                if rats < 24 {
                    let bx = fx + self.rng.range_f32(-1.5, 1.5);
                    let by = fy + self.rng.range_f32(-1.5, 1.5);
                    if let Some(ci) =
                        self.add_creature(CreatureKind::Rat, bx, by, 0, NO_CITY, Role::Civilian, 0.0)
                    {
                        let pm = self.breed_traits(&[tr]);
                        self.set_traits(ci, pm);
                    }
                }
            }
            let stunned = self.creatures[i].stunned > 0.0;
            if stunned {
                self.creatures[i].stunned = (self.creatures[i].stunned - dt).max(0.0);
            }
            if self.creatures[i].infected {
                dmg += 0.55 * dt;
                if self.rng.chance(0.012) {
                    let x = self.creatures[i].x;
                    let y = self.creatures[i].y;
                    let mut target: Option<usize> = None;
                    let mut best = 2.9f32;
                    for j in 0..n {
                        if j == i {
                            continue;
                        }
                        let o = &self.creatures[j];
                        if o.hp <= 0.0 || o.infected || o.traits.immune_plague() {
                            continue;
                        }
                        let dx = o.x - x;
                        let dy = o.y - y;
                        let d2 = dx * dx + dy * dy;
                        if d2 < best {
                            best = d2;
                            target = Some(j);
                        }
                    }
                    if let Some(j) = target {
                        self.creatures[j].infected = true;
                        let vx = self.rng.range_f32(-0.5, 0.5);
                        let vy = self.rng.range_f32(-0.8, -0.2);
                        let life = 0.5 + self.rng.f32() * 0.5;
                        self.emit(x, y, vx, vy, life, 0.3, 0.3, 0x9C5BC9, -0.2);
                    }
                }
                if self.rng.chance(0.05) {
                    let x = self.creatures[i].x;
                    let y = self.creatures[i].y;
                    let vx = self.rng.range_f32(-0.35, 0.35);
                    let vy = self.rng.range_f32(-0.9, -0.3);
                    let life = 0.5 + self.rng.f32() * 0.5;
                    let color = [0x9C5BC9, 0x7C9B4E, 0x6D3A92][self.rng.index(3)];
                    self.emit(x, y, vx, vy, life, 0.3, 0.3, color, -0.2);
                }
            }
            if self.creatures[i].age > self.creatures[i].lifespan
                && !tr.has(TraitKind::Immortal)
                && self.laws.get(Law::OldAge)
            {
                dmg += 40.0 * dt;
            }
            self.creatures[i].hp -= dmg;
            if self.creatures[i].hp <= 0.0 {
                continue;
            }

            let kind = self.creatures[i].kind;
            if stunned {
                self.creatures[i].think = 0.0;
                continue;
            }
            let ai_dt = if self.creatures[i].poisoned > 0.0 {
                dt * 0.65
            } else {
                dt
            };
            if kind == CreatureKind::Wolf {
                self.update_wolf(i, ai_dt);
            } else if kind == CreatureKind::Sheep {
                self.update_sheep(i, ai_dt);
            } else if kind.is_person() {
                let role = self.creatures[i].role;
                let k = self.creatures[i].kingdom;
                if role == Role::Soldier && k != 0 {
                    let fx = self.creatures[i].x;
                    let fy = self.creatures[i].y;
                    let mut target_city: Option<(usize, f32, f32)> = None;
                    let mut best = f32::MAX;
                    for (ci, c) in self.cities.iter().enumerate() {
                        if c.alive
                            && self
                                .kingdoms
                                .get(c.kingdom as usize)
                                .map_or(false, |kd| kd.alive)
                            && Self::is_at_war(&self.wars, k, c.kingdom)
                        {
                            let tx = c.cx as f32 + 0.5;
                            let ty = c.cy as f32 + 0.5;
                            let d2 = (tx - fx) * (tx - fx) + (ty - fy) * (ty - fy);
                            if d2 < best {
                                best = d2;
                                target_city = Some((ci, tx, ty));
                            }
                        }
                    }
                    let atraits = self.creatures[i].traits;
                    if self.creatures[i].attack_cd <= 0.0 && atraits.can_attack() {
                        let weapon = self.creatures[i].weapon;
                        let reach = weapon.range() + self.creatures[i].reach_total();
                        let mut victim: Option<usize> = None;
                        let mut bestd = reach * reach;
                        for j in 0..n {
                            if j == i {
                                continue;
                            }
                            let o = &self.creatures[j];
                            let valid = if atraits.attacks_any() {
                                !o.kind.is_person() || o.kingdom != k
                            } else {
                                o.kind.is_person()
                                    && o.kingdom != 0
                                    && o.kingdom != k
                                    && Self::is_at_war(&self.wars, k, o.kingdom)
                            };
                            if o.hp <= 0.0 || !valid {
                                continue;
                            }
                            let dx = o.x - fx;
                            let dy = o.y - fy;
                            let d2 = dx * dx + dy * dy;
                            if d2 < bestd {
                                bestd = d2;
                                victim = Some(j);
                            }
                        }
                        if let Some(j) = victim {
                            self.strike(i, j);
                            self.creatures[i].attack_cd = weapon.cooldown() * atraits.cooldown_mul();
                        } else {
                            self.creatures[i].attack_cd = 0.12;
                        }
                    }
                    if let Some((ci, tcx, tcy)) = target_city {
                        let dx = tcx - fx;
                        let dy = tcy - fy;
                        if dx * dx + dy * dy <= 1.9 * 1.9 {
                            let c = &mut self.cities[ci];
                            if c.capture_by != k {
                                c.capture_by = k;
                                c.capture_progress = 0.0;
                            }
                            c.capture_progress += dt * 0.22;
                            if c.capture_progress >= 1.0 {
                                captures.push((ci, k));
                            }
                        } else {
                            let ang = i as f32 * 2.399;
                            let tx = tcx + ang.cos() * 0.8;
                            let ty = tcy + ang.sin() * 0.8;
                            let speed = 2.2
                                * self.creatures[i].traits.speed_mul()
                                * self.tree_slow(self.creatures[i].x, self.creatures[i].y);
                            let ok = move_creature(
                                &mut self.creatures[i],
                                tx,
                                ty,
                                speed,
                                ai_dt,
                                &self.terrain,
                                &mut self.rng,
                            );
                            if !ok {
                                // try again with a fresh offset next tick
                                self.creatures[i].attack_cd = 0.1;
                            }
                        }
                    } else {
                        self.wander_person(i, ai_dt);
                    }
                } else {
                    let atraits = self.creatures[i].traits;
                    if self.creatures[i].attack_cd <= 0.0 && atraits.can_attack() {
                        let fx = self.creatures[i].x;
                        let fy = self.creatures[i].y;
                        let weapon = self.creatures[i].weapon;
                        let reach = weapon.range() + self.creatures[i].reach_total();
                        let mut victim: Option<usize> = None;
                        let mut bestd = reach * reach;
                        for j in 0..n {
                            if j == i {
                                continue;
                            }
                            let o = &self.creatures[j];
                            if o.hp <= 0.0 {
                                continue;
                            }
                            let hostile = match o.kind {
                                CreatureKind::Wolf => true,
                                _ if o.kind.is_person()
                                    && k != 0
                                    && o.kingdom != 0
                                    && o.kingdom != k
                                    && Self::is_at_war(&self.wars, k, o.kingdom) =>
                                {
                                    true
                                }
                                _ => false,
                            };
                            if !hostile && !atraits.attacks_any() {
                                continue;
                            }
                            let dx = o.x - fx;
                            let dy = o.y - fy;
                            let d2 = dx * dx + dy * dy;
                            if d2 < bestd {
                                bestd = d2;
                                victim = Some(j);
                            }
                        }
                        if let Some(j) = victim {
                            self.strike(i, j);
                            self.creatures[i].attack_cd = weapon.cooldown() * atraits.cooldown_mul();
                        } else {
                            self.creatures[i].attack_cd = 0.2;
                        }
                    }
                    self.wander_person(i, ai_dt);
                }
            } else {
                self.update_species(i, ai_dt);
            }
        }
        let dead: Vec<(f32, f32, TraitMask)> = self
            .creatures
            .iter()
            .filter(|c| c.hp <= 0.0)
            .map(|c| (c.x, c.y, c.traits))
            .collect();
        self.archive_dead();
        self.creatures.retain(|c| c.hp > 0.0);
        for (x, y, tr) in dead {
            self.death_traits(x, y, tr);
        }
        for (ci, k) in captures {
            self.capture_city(ci, k);
        }
    }

    /// Status effects and reactions from traits after a hit lands.
    fn apply_hit_traits(&mut self, attacker: usize, victim: usize, dmg: f32) {
        let at = self.creatures[attacker].traits;
        let vt = self.creatures[victim].traits;
        let (vx, vy) = (self.creatures[victim].x, self.creatures[victim].y);
        let poison = at.poison_on_hit();
        if poison > 0.0 && !vt.immune_poison() && self.rng.chance(poison) {
            self.creatures[victim].poisoned = self.creatures[victim].poisoned.max(5.0);
        }
        let infect = at.infect_chance();
        if infect > 0.0
            && !self.creatures[victim].infected
            && !vt.immune_plague()
            && self.rng.chance(infect)
        {
            self.creatures[victim].infected = true;
        }
        let ignite = at.ignite_on_hit();
        if ignite > 0.0 && !vt.immune_fire() && self.rng.chance(ignite) {
            self.creatures[victim].burning = self.creatures[victim].burning.max(2.0);
        }
        let heal = at.heals_on_hit();
        if heal > 0.0 {
            let mh = self.creatures[attacker].max_hp;
            self.creatures[attacker].hp = (self.creatures[attacker].hp + heal).min(mh);
        }
        if self.creatures[victim].hp <= 0.0 && at.has(TraitKind::Savage) {
            let mh = self.creatures[attacker].max_hp;
            self.creatures[attacker].hp = (self.creatures[attacker].hp + 4.0).min(mh);
        }
        if vt.thorns() && dmg > 0.0 && self.rng.chance(0.5) {
            let armor = self.creatures[attacker].armor_total();
            let back = dmg * 0.2 * (1.0 - (armor * 0.04).min(0.6));
            self.creatures[attacker].hp -= back;
            self.emit_blood(vx, vy, 1);
        }
    }

    /// Blasts, fire, poison and lightning left behind when a creature dies.
    fn death_traits(&mut self, x: f32, y: f32, tr: TraitMask) {
        let ix = x.floor() as i32;
        let iy = y.floor() as i32;
        if tr.has(TraitKind::FireBlood) && in_bounds(ix, iy) {
            let i = iy as usize * world_w() + ix as usize;
            self.ignite(i);
            for nb in neighbors4_of(ix, iy) {
                if self.rng.chance(0.5) {
                    self.ignite(nb);
                }
            }
        }
        if tr.has(TraitKind::AcidBlood) || tr.has(TraitKind::Poisonous) {
            for j in 0..self.creatures.len() {
                if self.creatures[j].hp <= 0.0 || self.creatures[j].traits.immune_poison() {
                    continue;
                }
                let dx = self.creatures[j].x - x;
                let dy = self.creatures[j].y - y;
                if dx * dx + dy * dy <= 2.6 {
                    self.creatures[j].poisoned = self.creatures[j].poisoned.max(4.0);
                }
            }
            for _ in 0..10 {
                let ang = self.rng.f32() * std::f32::consts::TAU;
                let rad = self.rng.f32() * 1.5;
                let vx = self.rng.range_f32(-0.5, 0.5);
                let vy = self.rng.range_f32(-1.0, -0.2);
                self.emit(
                    x + ang.cos() * rad,
                    y + ang.sin() * rad,
                    vx,
                    vy,
                    0.7,
                    0.3,
                    0.3,
                    0x8CD06A,
                    -0.2,
                );
            }
        }
        if tr.infect_chance() > 0.0 {
            for j in 0..self.creatures.len() {
                let o = &self.creatures[j];
                if o.hp <= 0.0 || o.infected || o.traits.immune_plague() {
                    continue;
                }
                let dx = o.x - x;
                let dy = o.y - y;
                if dx * dx + dy * dy <= 2.2 && self.rng.chance(0.35) {
                    self.creatures[j].infected = true;
                }
            }
        }
        let mut boom = 0.0f32;
        if tr.has(TraitKind::DeathBomb) {
            boom = 6.0;
        }
        if tr.has(TraitKind::DeathNuke) {
            boom = 25.0;
        }
        if boom > 0.0 {
            let nuke = tr.has(TraitKind::DeathNuke);
            let radius = if nuke { 3.5 } else { 1.8 };
            let r2 = radius * radius;
            for j in 0..self.creatures.len() {
                let o = &self.creatures[j];
                if o.hp <= 0.0 {
                    continue;
                }
                let dx = o.x - x;
                let dy = o.y - y;
                if dx * dx + dy * dy <= r2 {
                    self.creatures[j].hp -= boom;
                }
            }
            let n = radius.ceil() as i32;
            for dy in -n..=n {
                for dx in -n..=n {
                    let tx = ix + dx;
                    let ty = iy + dy;
                    if in_bounds(tx, ty) && (dx * dx + dy * dy) as f32 <= r2 {
                        self.ignite(ty as usize * world_w() + tx as usize);
                    }
                }
            }
            self.shake = self.shake.max(if nuke { 0.6 } else { 0.25 });
            for _ in 0..18 {
                let ang = self.rng.f32() * std::f32::consts::TAU;
                let sp = 1.0 + self.rng.f32() * 3.0;
                let col = [0xFFB23E, 0xFF7A2E, 0x4A4A52][self.rng.index(3)];
                self.emit(x, y, ang.cos() * sp, ang.sin() * sp, 0.5, 0.35, 0.35, col, 2.0);
            }
        }
        if tr.has(TraitKind::Energized) {
            let tx = ix as f32 + 0.5;
            let ty = iy as f32 + 0.5;
            let mut pts = Vec::with_capacity(9);
            for s in 0..=8 {
                let f = s as f32 / 8.0;
                let jitter = if s == 0 || s == 8 {
                    0.0
                } else {
                    (self.rng.f32() * 2.0 - 1.0) * 2.2 * (1.0 - f * 0.6)
                };
                pts.push((tx + jitter, f * ty));
            }
            self.bolts.push(LightningBolt {
                points: pts,
                life: 0.3,
                max_life: 0.3,
            });
            for j in 0..self.creatures.len() {
                let o = &self.creatures[j];
                if o.hp <= 0.0 {
                    continue;
                }
                let dx = o.x - x;
                let dy = o.y - y;
                if dx * dx + dy * dy <= 2.25 {
                    self.creatures[j].hp -= 8.0;
                }
            }
        }
    }

    fn strike(&mut self, attacker: usize, victim: usize) {
        let atraits = self.creatures[attacker].traits;
        if !atraits.can_attack() {
            self.creatures[attacker].attack_cd = 0.2;
            return;
        }
        let vtraits = self.creatures[victim].traits;
        let weapon = self.creatures[attacker].weapon;
        let blessed = self.creatures[attacker].blessed > 0.0;
        let armor = self.creatures[victim].armor_total();
        let level_bonus = self.creatures[attacker].level.saturating_sub(1) as f32 * 2.0;
        let a_cul = self.creatures[attacker].culture;
        let a_rel = self.creatures[attacker].religion;
        let a_lang = self.creatures[attacker].language;
        let a_role = self.creatures[attacker].role;
        let mut atk_mul = 1.0f32;
        if self.culture_bits(a_cul) & 1 != 0 {
            atk_mul += 0.10; // WARLIKE
        }
        if self.religion_bits(a_rel) & (1 << 2) != 0 {
            atk_mul += 0.10; // WAR
        }
        if self.language_bits(a_lang) & (1 << 4) != 0 {
            atk_mul += 0.08; // HARSH
        }
        if a_role == Role::Civilian && self.laws.get(Law::AngryVillagers) {
            atk_mul += 0.25;
        }
        let mut dmg = (weapon.damage()
            + self.creatures[attacker].gear_attack()
            + atraits.damage_add()
            + level_bonus)
            * atraits.damage_mul()
            * atk_mul
            * if blessed { 1.35 } else { 1.0 }
            * (1.0 - (armor * 0.04).min(0.6));
        if self.creatures[victim].favorite {
            dmg *= 0.7;
        }
        let ax = self.creatures[attacker].x;
        let ay = self.creatures[attacker].y;
        let vx = self.creatures[victim].x;
        let vy = self.creatures[victim].y;
        if weapon == Weapon::Bow {
            for k in 0..4 {
                let t = k as f32 / 4.0;
                let px = ax + (vx - ax) * t;
                let py = ay + (vy - ay) * t;
                self.emit(px, py, 0.0, 0.0, 0.18, 0.24, 0.24, 0xE8E2D0, 0.0);
            }
        }
        let mut blocked = false;
        let block = vtraits.block_chance();
        if block > 0.0 && self.rng.chance(block) {
            blocked = true;
            dmg = 0.0;
        }
        if !blocked && self.rng.chance(atraits.crit_chance()) {
            dmg *= 2.0;
            self.add_text(vx, vy - 0.8, "CRIT!", 0xF2C14E);
        }
        if blocked {
            self.add_text(vx, vy - 0.8, "BLOCK", 0x9CCBEA);
        }
        self.creatures[victim].hp -= dmg;
        self.apply_hit_traits(attacker, victim, dmg);
        let vt = self.creatures[victim].traits;
        match weapon {
            Weapon::Sword => {
                if self.rng.chance(0.45) {
                    self.creatures[victim].bleeding = self.creatures[victim].bleeding.max(3.5);
                }
            }
            Weapon::Axe => {
                if self.rng.chance(0.60) {
                    self.creatures[victim].bleeding = self.creatures[victim].bleeding.max(4.5);
                }
            }
            Weapon::Bow => {
                if self.rng.chance(0.55) && !vt.immune_poison() {
                    self.creatures[victim].poisoned = self.creatures[victim].poisoned.max(5.0);
                }
            }
            Weapon::Warhammer => {
                if self.rng.chance(0.45) && !vt.immune_stun() {
                    self.creatures[victim].stunned = self.creatures[victim].stunned.max(1.2);
                }
            }
            Weapon::Fists => {}
        }
        self.emit_blood(vx, vy, if weapon == Weapon::Fists { 2 } else { 3 });
    }

    fn wander_person(&mut self, i: usize, dt: f32) {
        if self.creatures[i].think <= 0.0 {
            let k = self.creatures[i].kingdom;
            let cidx = self.creatures[i].city;
            let cur_x = self.creatures[i].x;
            let cur_y = self.creatures[i].y;
            let mut tx = cur_x;
            let mut ty = cur_y;
            let mut found = false;
            if k != 0
                && cidx != NO_CITY
                && cidx < self.cities.len()
                && self.cities[cidx].alive
            {
                let ccx = self.cities[cidx].cx as f32 + 0.5;
                let ccy = self.cities[cidx].cy as f32 + 0.5;
                for _ in 0..10 {
                    let ang = self.rng.f32() * std::f32::consts::TAU;
                    let rad = 0.8 + self.rng.f32() * 6.0;
                    let nx = ccx + ang.cos() * rad;
                    let ny = ccy + ang.sin() * rad;
                    if nx < 0.5 || ny < 0.5 || nx >= world_w() as f32 - 0.5 || ny >= world_h() as f32 - 0.5 {
                        continue;
                    }
                    let ix = nx.floor() as usize;
                    let iy = ny.floor() as usize;
                    let ti = iy * world_w() + ix;
                    if self.terrain[ti].is_walkable()
                        && (self.owner[ti] == k || self.owner[ti] == 0 || self.rng.chance(0.15))
                    {
                        tx = nx;
                        ty = ny;
                        found = true;
                        break;
                    }
                }
                if !found {
                    tx = ccx + self.rng.range_f32(-1.5, 1.5);
                    ty = ccy + self.rng.range_f32(-1.5, 1.5);
                }
            } else {
                for _ in 0..8 {
                    let nx = cur_x + self.rng.range_f32(-5.0, 5.0);
                    let ny = cur_y + self.rng.range_f32(-5.0, 5.0);
                    if can_stand(&self.terrain, nx, ny) {
                        tx = nx;
                        ty = ny;
                        break;
                    }
                }
            }
            self.creatures[i].tx = tx;
            self.creatures[i].ty = ty;
            self.creatures[i].think = 1.4 + self.rng.f32() * 2.8;
        }
        let tx = self.creatures[i].tx;
        let ty = self.creatures[i].ty;
        let speed =
            1.25 * self.creatures[i].traits.speed_mul() * self.tree_slow(self.creatures[i].x, self.creatures[i].y);
        let ok = move_creature(
            &mut self.creatures[i],
            tx,
            ty,
            speed,
            dt,
            &self.terrain,
            &mut self.rng,
        );
        if !ok {
            self.creatures[i].think = 0.0;
        }
    }

    fn update_species(&mut self, i: usize, dt: f32) {
        let kind = self.creatures[i].kind;
        let info = kind.info();
        let hab = info.habitat;
        let x0 = self.creatures[i].x;
        let y0 = self.creatures[i].y;
        match info.special {
            Special::Healer => {
                if self.rng.chance(0.6 * dt) {
                    for c in &mut self.creatures {
                        if c.hp > 0.0 && c.hp < c.max_hp {
                            let dx = c.x - x0;
                            let dy = c.y - y0;
                            if dx * dx + dy * dy <= 9.0 {
                                c.hp = (c.hp + 1.0).min(c.max_hp);
                            }
                        }
                    }
                }
            }
            Special::FireAura => {
                if self.rng.chance(0.12 * dt) {
                    let ix = x0.floor() as i32;
                    let iy = y0.floor() as i32;
                    if in_bounds(ix, iy) {
                        let ti = iy as usize * world_w() + ix as usize;
                        self.ignite(ti);
                    }
                }
            }
            Special::IceAura => {
                if self.rng.chance(0.15 * dt) {
                    let ix = (x0 + self.rng.range_f32(-1.5, 1.5)).floor() as i32;
                    let iy = (y0 + self.rng.range_f32(-1.5, 1.5)).floor() as i32;
                    if in_bounds(ix, iy) {
                        let ti = iy as usize * world_w() + ix as usize;
                        if matches!(self.terrain[ti], Terrain::Grass | Terrain::Sand) {
                            self.terrain[ti] = Terrain::Snow;
                        }
                    }
                }
            }
            Special::SummonSkeletons => {
                if self.rng.chance(0.15 * dt) && self.creatures.len() < MAX_CREATURES - 4 {
                    let bx = x0 + self.rng.range_f32(-1.2, 1.2);
                    let by = y0 + self.rng.range_f32(-1.2, 1.2);
                    let _ = self.add_creature(
                        CreatureKind::Skeleton,
                        bx,
                        by,
                        0,
                        NO_CITY,
                        Role::Civilian,
                        0.0,
                    );
                }
            }
            Special::TerraformSand
            | Special::TerraformGrass
            | Special::TerraformHills
            | Special::TerraformAsh
            | Special::TerraformWater
            | Special::TerraformCrater
            | Special::Printer => {
                if self.rng.chance(0.10 * dt) {
                    let ix = (x0 + self.rng.range_f32(-1.5, 1.5)).floor() as i32;
                    let iy = (y0 + self.rng.range_f32(-1.5, 1.5)).floor() as i32;
                    if in_bounds(ix, iy) {
                        let ti = iy as usize * world_w() + ix as usize;
                        if self.city_grid[ti] == 0 && self.structure[ti] == Structure::None {
                            let t = match info.special {
                                Special::TerraformSand | Special::TerraformCrater => Some(Terrain::Sand),
                                Special::TerraformGrass => Some(Terrain::Grass),
                                Special::TerraformHills => Some(Terrain::Hills),
                                Special::TerraformAsh => Some(Terrain::Ash),
                                Special::TerraformWater => Some(Terrain::Shallow),
                                Special::Printer => {
                                    let arr = [Terrain::Grass, Terrain::Sand, Terrain::Forest, Terrain::Ash];
                                    Some(arr[self.rng.index(4)])
                                }
                                _ => None,
                            };
                            if let Some(t) = t {
                                self.set_terrain_raw(ti, t);
                            }
                        }
                    }
                }
            }
            _ => {}
        }
        let peaceful = self.laws.get(Law::PeacefulMonsters);
        let hostile = info.temper == Temper::Hostile && !peaceful;
        let predator = info.temper == Temper::Predator && !peaceful;
        let atraits = self.creatures[i].traits;
        let any = atraits.attacks_any();
        if atraits.can_attack() && (hostile || predator || any) && self.creatures[i].attack_cd <= 0.0 {
            let reach = (if hab == Habitat::Air { 1.6 } else { 1.3 } + atraits.reach_add() * 0.5)
                .max(0.8);
            let mut victim: Option<usize> = None;
            let mut best = reach * reach;
            for j in 0..self.creatures.len() {
                if j == i {
                    continue;
                }
                let o = &self.creatures[j];
                if o.hp <= 0.0 {
                    continue;
                }
                if !any {
                    if o.kind == kind {
                        continue;
                    }
                    if o.kind.is_person() && o.kingdom == 0 && !hostile {
                        continue;
                    }
                    if predator && !hostile {
                        let ok = (o.kind.is_person() && o.role == Role::Civilian)
                            || (!o.kind.is_person() && o.kind.info().temper == Temper::Passive);
                        if !ok {
                            continue;
                        }
                    }
                }
                let dx = o.x - x0;
                let dy = o.y - y0;
                let d2 = dx * dx + dy * dy;
                if d2 < best {
                    best = d2;
                    victim = Some(j);
                }
            }
            if let Some(j) = victim {
                let vtraits = self.creatures[j].traits;
                let armor = self.creatures[j].armor_total();
                let mut dmg = (info.damage * atraits.damage_mul() + atraits.damage_add())
                    * if self.creatures[i].blessed > 0.0 { 1.35 } else { 1.0 }
                    * (1.0 - (armor * 0.04).min(0.6));
                if self.rng.chance(vtraits.block_chance()) {
                    dmg = 0.0;
                    self.add_text(self.creatures[j].x, self.creatures[j].y - 0.8, "BLOCK", 0x9CCBEA);
                }
                if dmg > 0.0 && self.rng.chance(atraits.crit_chance()) {
                    dmg *= 2.0;
                    self.add_text(self.creatures[j].x, self.creatures[j].y - 0.8, "CRIT!", 0xF2C14E);
                }
                let vx = self.creatures[j].x;
                let vy = self.creatures[j].y;
                let vkind_person = self.creatures[j].kind.is_person();
                self.creatures[j].hp -= dmg;
                self.creatures[i].attack_cd = 0.9 * atraits.cooldown_mul();
                self.emit_blood(vx, vy, 2);
                self.apply_hit_traits(i, j, dmg);
                match info.special {
                    Special::PlagueBite => {
                        if !self.creatures[j].infected
                            && !vtraits.immune_plague()
                            && self.rng.chance(0.35)
                        {
                            self.creatures[j].infected = true;
                        }
                    }
                    Special::ZombieBite => {
                        if vkind_person
                            && self.creatures[j].hp <= 0.0
                            && !vtraits.immune_plague()
                            && self.rng.chance(0.35)
                            && self.creatures.len() < MAX_CREATURES - 2
                        {
                            let _ = self.add_creature(
                                CreatureKind::Zombie,
                                vx,
                                vy,
                                0,
                                NO_CITY,
                                Role::Civilian,
                                0.0,
                            );
                        }
                    }
                    _ => {}
                }
            } else {
                self.creatures[i].attack_cd = 0.2;
            }
        }
        if self.creatures[i].think <= 0.0 {
            let mut tx = x0;
            let mut ty = y0;
            let mut found = false;
            if (hostile || predator || any) && atraits.can_attack() {
                let mut best = 81.0f32;
                let mut bt: Option<(f32, f32)> = None;
                for j in 0..self.creatures.len() {
                    if j == i {
                        continue;
                    }
                    let o = &self.creatures[j];
                    if o.hp <= 0.0 {
                        continue;
                    }
                    let valid = if any {
                        true
                    } else if o.kind == kind {
                        false
                    } else if hostile {
                        (o.kind.is_person() && o.kingdom != 0)
                            || (!o.kind.is_person() && o.kind.info().temper != Temper::Hostile)
                    } else {
                        (o.kind.is_person() && o.role == Role::Civilian)
                            || (!o.kind.is_person() && o.kind.info().temper == Temper::Passive)
                    };
                    if !valid {
                        continue;
                    }
                    let dx = o.x - x0;
                    let dy = o.y - y0;
                    let d2 = dx * dx + dy * dy;
                    if d2 < best {
                        best = d2;
                        bt = Some((o.x, o.y));
                    }
                }
                if let Some((px, py)) = bt {
                    tx = px;
                    ty = py;
                    found = true;
                }
            }
            if !found {
                for _ in 0..6 {
                    let ang = self.rng.f32() * std::f32::consts::TAU;
                    let rad = 1.0 + self.rng.f32() * 5.0;
                    let nx = x0 + ang.cos() * rad;
                    let ny = y0 + ang.sin() * rad;
                    if can_occupy(&self.terrain, nx, ny, hab) {
                        tx = nx;
                        ty = ny;
                        break;
                    }
                }
            }
            self.creatures[i].tx = tx;
            self.creatures[i].ty = ty;
            self.creatures[i].think = 0.8 + self.rng.f32() * 1.6;
        }
        let tx = self.creatures[i].tx;
        let ty = self.creatures[i].ty;
        let speed = info.speed
            * self.creatures[i].traits.speed_mul()
            * self.tree_slow(self.creatures[i].x, self.creatures[i].y);
        let ok = move_species(
            &mut self.creatures[i],
            tx,
            ty,
            speed,
            dt,
            &self.terrain,
            &mut self.rng,
            hab,
        );
        if !ok {
            self.creatures[i].think = 0.0;
        }
    }

    fn update_sheep(&mut self, i: usize, dt: f32) {
        if self.creatures[i].think <= 0.0 {
            let x0 = self.creatures[i].x;
            let y0 = self.creatures[i].y;
            let mut tx = x0;
            let mut ty = y0;
            for _ in 0..6 {
                let ang = self.rng.f32() * std::f32::consts::TAU;
                let rad = 1.0 + self.rng.f32() * 5.0;
                let nx = x0 + ang.cos() * rad;
                let ny = y0 + ang.sin() * rad;
                if can_stand(&self.terrain, nx, ny) {
                    tx = nx;
                    ty = ny;
                    break;
                }
            }
            self.creatures[i].tx = tx;
            self.creatures[i].ty = ty;
            self.creatures[i].think = 1.8 + self.rng.f32() * 3.2;
        }
        let tx = self.creatures[i].tx;
        let ty = self.creatures[i].ty;
        let speed = 0.65
            * self.creatures[i].traits.speed_mul()
            * self.tree_slow(self.creatures[i].x, self.creatures[i].y);
        let ok = move_creature(
            &mut self.creatures[i],
            tx,
            ty,
            speed,
            dt,
            &self.terrain,
            &mut self.rng,
        );
        if !ok {
            self.creatures[i].think = 0.0;
        }
    }

    fn update_wolf(&mut self, i: usize, dt: f32) {
        let x0 = self.creatures[i].x;
        let y0 = self.creatures[i].y;
        let atraits = self.creatures[i].traits;
        let peaceful = self.laws.get(Law::PeacefulMonsters);
        if !peaceful && self.creatures[i].attack_cd <= 0.0 && atraits.can_attack() {
            let mut victim: Option<usize> = None;
            let mut best = 1.3f32 * 1.3;
            for j in 0..self.creatures.len() {
                if j == i {
                    continue;
                }
                let o = &self.creatures[j];
                if o.hp <= 0.0 {
                    continue;
                }
                let prey = !peaceful
                    && (o.kind == CreatureKind::Sheep
                        || (o.kind.is_person() && o.role == Role::Civilian));
                if !prey {
                    continue;
                }
                let dx = o.x - x0;
                let dy = o.y - y0;
                let d2 = dx * dx + dy * dy;
                if d2 < best {
                    best = d2;
                    victim = Some(j);
                }
            }
            if let Some(j) = victim {
                let vx = self.creatures[j].x;
                let vy = self.creatures[j].y;
                let armor = self.creatures[j].armor_total();
                let mut dmg = (3.0 * atraits.damage_mul() + atraits.damage_add())
                    * if self.creatures[i].blessed > 0.0 { 1.35 } else { 1.0 }
                    * (1.0 - (armor * 0.04).min(0.6));
                if self.rng.chance(self.creatures[j].traits.block_chance()) {
                    dmg = 0.0;
                }
                self.creatures[j].hp -= dmg;
                if self.rng.chance(0.35) {
                    self.creatures[j].bleeding = self.creatures[j].bleeding.max(3.0);
                }
                self.creatures[i].attack_cd = 0.9 * atraits.cooldown_mul();
                self.emit_blood(vx, vy, 2);
                self.apply_hit_traits(i, j, dmg);
            } else {
                self.creatures[i].attack_cd = 0.15;
            }
        }
        if self.creatures[i].think <= 0.0 {
            let mut prey_target: Option<(f32, f32)> = None;
            let mut best = 11.0f32 * 11.0;
            for j in 0..self.creatures.len() {
                if j == i {
                    continue;
                }
                let o = &self.creatures[j];
                if o.hp <= 0.0 {
                    continue;
                }
                let dx = o.x - x0;
                let dy = o.y - y0;
                let d2 = dx * dx + dy * dy;
                if peaceful {
                    continue;
                }
                let score = match o.kind {
                    CreatureKind::Sheep => d2,
                    _ if o.kind.is_person() && o.role == Role::Civilian => d2 + 40.0,
                    _ => continue,
                };
                if score < best {
                    best = score;
                    prey_target = Some((o.x, o.y));
                }
            }
            let (tx, ty) = match prey_target {
                Some(p) => p,
                None => {
                    let mut tx = x0;
                    let mut ty = y0;
                    for _ in 0..6 {
                        let ang = self.rng.f32() * std::f32::consts::TAU;
                        let rad = 1.0 + self.rng.f32() * 5.0;
                        let nx = x0 + ang.cos() * rad;
                        let ny = y0 + ang.sin() * rad;
                        if can_stand(&self.terrain, nx, ny) {
                            tx = nx;
                            ty = ny;
                            break;
                        }
                    }
                    (tx, ty)
                }
            };
            self.creatures[i].tx = tx;
            self.creatures[i].ty = ty;
            self.creatures[i].think = 0.6 + self.rng.f32() * 0.6;
        }
        let tx = self.creatures[i].tx;
        let ty = self.creatures[i].ty;
        let speed = 1.8
            * self.creatures[i].traits.speed_mul()
            * self.tree_slow(self.creatures[i].x, self.creatures[i].y);
        let ok = move_creature(
            &mut self.creatures[i],
            tx,
            ty,
            speed,
            dt,
            &self.terrain,
            &mut self.rng,
        );
        if !ok {
            self.creatures[i].think = 0.0;
        }
    }
}

impl Game {
    fn update_economy(&mut self, dt: f32, season: usize) {
        self.cleanup_world();
        let soldiers = self.recalc_city_stats();
        let len = self.cities.len();
        for i in 0..len {
            if self.cities[i].alive {
                let s = soldiers.get(i).copied().unwrap_or(0);
                self.update_city(i, s, season);
            }
        }
        self.update_buildings(dt);
        self.update_settlement(dt);
        self.update_wildlife(dt);
        self.update_woodcutters(dt);
        self.recalc_city_stats();
    }

    /// Advance construction sites, tents, upgrades and abandoned buildings.
    fn update_buildings(&mut self, dt: f32) {
        let _ = dt;
        for i in 0..world_n() {
            match self.structure[i] {
                Structure::ConstructionSite => {
                    let cg = self.city_grid[i] as usize;
                    let alive = cg > 0 && cg <= self.cities.len() && self.cities[cg - 1].alive;
                    if !alive {
                        self.structure[i] = Structure::Abandoned;
                        self.site_target[i] = 0;
                        self.site_progress[i] = 0;
                        self.tier[i] = 0;
                        self.decay[i] = 20;
                        continue;
                    }
                    if self.fire[i] > 0 {
                        continue;
                    }
                    let pop = self.cities[cg - 1].pop;
                    let add = 5 + (pop / 10).min(8) as u8;
                    let p = self.site_progress[i].saturating_add(add).min(100);
                    if p >= 100 {
                        let raw = Structure::from_tag(self.site_target[i]).unwrap_or(Structure::House);
                        let target = if raw == Structure::None || raw == Structure::ConstructionSite {
                            Structure::House
                        } else {
                            raw
                        };
                        self.structure[i] = target;
                        self.site_target[i] = 0;
                        self.site_progress[i] = 0;
                        self.tier[i] = 0;
                        self.decay[i] = 0;
                        self.damage[i] = 0;
                        if target == Structure::House || target == Structure::Farm {
                            if self.terrain[i] != Terrain::Hills {
                                self.terrain[i] = Terrain::Grass;
                            }
                        } else if !matches!(self.terrain[i], Terrain::Hills | Terrain::Mountain)
                            && !self.terrain[i].is_water()
                        {
                            self.terrain[i] = Terrain::Grass;
                        }
                        let c = &mut self.cities[cg - 1];
                        c.wood = (c.wood - 0.5).max(0.0);
                    } else {
                        self.site_progress[i] = p;
                    }
                }
                Structure::Tent => {
                    let cg = self.city_grid[i] as usize;
                    let alive = cg > 0 && cg <= self.cities.len() && self.cities[cg - 1].alive;
                    if !alive {
                        self.structure[i] = Structure::Abandoned;
                        self.tier[i] = 0;
                        self.decay[i] = 20;
                        continue;
                    }
                    let x = (i % world_w()) as i32;
                    let y = (i / world_w()) as i32;
                    let roll = hash2(x, y, self.seed ^ 0x40C ^ self.tick_count as u32);
                    if self.cities[cg - 1].pop >= 8 && roll < 0.08 {
                        self.structure[i] = Structure::House;
                        self.tier[i] = 0;
                        self.damage[i] = 0;
                        if self.terrain[i] != Terrain::Hills {
                            self.terrain[i] = Terrain::Grass;
                        }
                    }
                }
                Structure::Abandoned => {
                    if self.laws.get(Law::ForeverCreep) {
                        continue;
                    }
                    if self.decay[i] > 0 {
                        self.decay[i] -= 1;
                    } else {
                        let x = (i % world_w()) as i32;
                        let y = (i / world_w()) as i32;
                        self.structure[i] = if hash2(x, y, self.seed ^ 0x409) < 0.5 {
                            Structure::Ruin
                        } else {
                            Structure::None
                        };
                        self.tier[i] = 0;
                    }
                }
                Structure::House => {
                    let cg = self.city_grid[i] as usize;
                    if cg == 0 || cg > self.cities.len() || !self.cities[cg - 1].alive {
                        continue;
                    }
                    let tier = self.tier[i];
                    let lvl = self.cities[cg - 1].level;
                    let x = (i % world_w()) as i32;
                    let y = (i / world_w()) as i32;
                    let roll = hash2(x, y, self.seed ^ 0x40D ^ self.tick_count as u32);
                    if tier < 2
                        && lvl >= tier + 2
                        && self.damage[i] == 0
                        && self.fire[i] == 0
                        && self.cities[cg - 1].gold >= 1.0
                        && self.cities[cg - 1].wood >= 0.5
                        && roll < 0.03
                    {
                        self.tier[i] = tier + 1;
                        let c = &mut self.cities[cg - 1];
                        c.gold = (c.gold - 1.0).max(0.0);
                        c.wood = (c.wood - 0.5).max(0.0);
                    }
                }
                Structure::Stockpile => {
                    let cg = self.city_grid[i] as usize;
                    let x = (i % world_w()) as i32;
                    let y = (i / world_w()) as i32;
                    if cg > 0
                        && cg <= self.cities.len()
                        && self.cities[cg - 1].alive
                        && self.cities[cg - 1].level >= 4
                        && hash2(x, y, self.seed ^ 0x40E ^ self.tick_count as u32) < 0.01
                    {
                        self.structure[i] = if hash2(x, y, self.seed ^ 0x40B) < 0.5 {
                            Structure::FireproofStockpile
                        } else {
                            Structure::AcidproofStockpile
                        };
                    }
                }
                _ => {}
            }
        }
    }

    fn update_city(&mut self, ci: usize, soldiers: u32, season: usize) {
        let mut c = self.cities[ci].clone();
        if !c.alive {
            return;
        }
        let kd = c.kingdom as usize;
        if kd == 0 || kd >= self.kingdoms.len() || !self.kingdoms[kd].alive {
            return;
        }
        let k = c.kingdom;
        let season_mult = [1.0f32, 1.15, 1.3, 0.45][season.min(3)];
        let age = self.age;
        let cul_t = self.culture_bits(c.culture);
        let rel_t = self.religion_bits(c.religion);
        let lang_t = self.language_bits(c.language);
        let amenity_prod = c.amenities[AMEN_MARKET] as f32 * 0.10
            + c.amenities[AMEN_WINDMILL] as f32 * 0.08
            + c.amenities[AMEN_DOCK] as f32 * 0.05
            + c.amenities[AMEN_WELL] as f32 * 0.04;
        let mut food_mul = age.food_mul() * self.terrain[idx(c.cx, c.cy)].fertility();
        if cul_t & (1 << 1) != 0 {
            food_mul += 0.10; // INDUSTRIOUS
        }
        if rel_t & ((1 << 0) | (1 << 3)) != 0 {
            food_mul += 0.10; // SUN or NATURE
        }
        if self.laws.get(Law::HighFloraDensity) {
            food_mul += 0.05;
        }
        if self.laws.get(Law::FastPlants) {
            food_mul += 0.10;
        }
        let production = (c.farms as f32 * 0.25 * season_mult + 0.06 + amenity_prod) * food_mul;
        let need_food = c.pop as f32 * 0.022;
        c.food = (c.food + production - need_food).clamp(0.0, 40.0);
        // Gold from taxes, markets and ore mines. Trade boats add more later.
        let mut gold_mul = 1.0f32;
        if rel_t & (1 << 7) != 0 {
            gold_mul += 0.25; // WEALTH
        }
        if lang_t & (1 << 3) != 0 {
            gold_mul += 0.20; // TRADE
        }
        let mut ore_bonus = 0.0f32;
        if c.amenities[AMEN_MINE] > 0 {
            let mut veins = 0u32;
            for dy in -5i32..=5 {
                for dx in -5i32..=5 {
                    let x = c.cx as i32 + dx;
                    let y = c.cy as i32 + dy;
                    if in_bounds(x, y) && self.ore[y as usize * world_w() + x as usize] != 0 {
                        veins += 1;
                    }
                }
            }
            let ore_mul = if self.laws.get(Law::Minerals) { 2.0 } else { 1.0 };
            ore_bonus = veins as f32 * 0.004 * ore_mul;
        }
        c.gold += ((c.pop as f32 * 0.004
            + c.amenities[AMEN_MARKET] as f32 * 0.03
            + c.amenities[AMEN_STOCKPILE] as f32 * 0.05)
            * gold_mul
            + ore_bonus)
            .min(4.0);
        c.gold = c.gold.clamp(0.0, 300.0);
        let share = c.gold * 0.02;
        c.gold -= share;
        if self.kingdoms[kd].alive {
            self.kingdoms[kd].treasury = (self.kingdoms[kd].treasury + share).min(5000.0);
        }

        let new_level = if c.pop >= 48 {
            4
        } else if c.pop >= 30 {
            3
        } else if c.pop >= 16 {
            2
        } else {
            1
        };
        if new_level > c.level {
            c.level = new_level;
            let center = idx(c.cx, c.cy);
            if self.structure[center] == Structure::TownHall {
                self.tier[center] = (new_level - 1).min(2);
            }
            self.add_text(
                c.cx as f32 + 0.5,
                c.cy as f32 + 0.5,
                format!("{} GROWS", c.name),
                0xF2C14E,
            );
        }
        let mut cap = 6 + c.houses * 2 + c.house_tiers * 2 + c.level as u32 * 3;
        if self.laws.get(Law::PopLimit100) {
            cap = cap.min(100);
        }

        if c.pop >= 4 {
            let need = 1.0 + c.territory as f32 * 0.04;
            let surplus = c.food.clamp(0.0, 6.0);
            let amenity_joy = c.amenities[AMEN_SCHOOL] as f32 * 0.010
                + c.amenities[AMEN_LIBRARY] as f32 * 0.008
                + c.amenities[AMEN_TEMPLE] as f32 * 0.006
                + c.amenities[AMEN_STATUE] as f32 * 0.004
                + c.amenities[AMEN_BONFIRE] as f32 * 0.004
                + c.amenities[AMEN_WATCHTOWER] as f32 * 0.004
                + c.amenities[AMEN_BARRACKS] as f32 * 0.004;
            let mut gm = age.growth_mul();
            if self.laws.get(Law::HandsomeMigrants) {
                gm += 0.10;
            }
            if lang_t & (1 << 5) != 0 {
                gm += 0.08; // SOFT
            }
            if rel_t & (1 << 3) != 0 {
                gm += 0.05; // NATURE
            }
            let wood_joy = (c.wood * 0.006).min(0.15);
            c.growth += (0.055
                + (c.farms as f32 * 0.045).min(0.30)
                + 0.018 * c.level as f32
                + surplus * 0.012
                + amenity_joy
                + wood_joy)
                * gm;
            if c.growth >= need {
                c.growth = 0.0;
                if !self.expand_city(ci, &mut c) {
                    c.growth = need * 0.4;
                }
            }
        }

        if c.pop > 0
            && c.pop < cap
            && c.food >= 1.5
            && self.laws.get(Law::CivBabies)
            && self.creatures.len() < MAX_CREATURES
        {
            c.birth_acc += 0.065 * season_mult.max(0.65) * age.growth_mul();
            if c.birth_acc >= 1.0 {
                c.birth_acc = 0.0;
                let kind = self.kingdoms[kd].race.kind();
                let ox = c.cx as f32 + 0.5 + self.rng.range_f32(-0.8, 0.8);
                let oy = c.cy as f32 + 0.5 + self.rng.range_f32(-0.8, 0.8);
                let cands: Vec<usize> = self
                    .creatures
                    .iter()
                    .enumerate()
                    .filter(|(_, cr)| {
                        cr.hp > 0.0
                            && cr.kind == kind
                            && cr.city == ci
                            && cr.kingdom == k
                            && cr.age >= 14.0
                    })
                    .map(|(i, _)| i)
                    .collect();
                let mut parents: Vec<TraitMask> = Vec::new();
                let mut pid_a = 0u64;
                let mut pid_b = 0u64;
                let mut p1_saved: Option<usize> = None;
                let mut mate_saved: Option<usize> = None;
                let mut meta = (
                    self.kingdoms[kd].culture,
                    self.kingdoms[kd].religion,
                    self.kingdoms[kd].language,
                    self.kingdoms[kd].clan,
                );
                if !cands.is_empty() {
                    let p1 = cands[self.rng.index(cands.len())];
                    p1_saved = Some(p1);
                    let (id1, g1, t1, cul1, rel1, lang1, cl1, pr1) = {
                        let x = &self.creatures[p1];
                        (
                            x.id, x.gender, x.traits, x.culture, x.religion, x.language, x.clan,
                            x.partner,
                        )
                    };
                    parents.push(t1);
                    pid_a = id1;
                    meta = (cul1, rel1, lang1, cl1);
                    let mut mate_idx: Option<usize> = None;
                    if pr1 != 0 {
                        mate_idx = self
                            .creatures
                            .iter()
                            .position(|cr| cr.id == pr1 && cr.hp > 0.0 && cr.kind == kind);
                    }
                    if mate_idx.is_none() {
                        let others: Vec<usize> = cands
                            .iter()
                            .copied()
                            .filter(|&j| j != p1 && self.creatures[j].gender != g1)
                            .collect();
                        if !others.is_empty() {
                            let m = others[self.rng.index(others.len())];
                            mate_idx = Some(m);
                            let mid = self.creatures[m].id;
                            self.creatures[p1].partner = mid;
                            self.creatures[m].partner = id1;
                        }
                    }
                    if let Some(m) = mate_idx {
                        pid_b = self.creatures[m].id;
                        parents.push(self.creatures[m].traits);
                    }
                    mate_saved = mate_idx;
                }
                if let Some(child) = self.add_creature(kind, ox, oy, k, ci, Role::Civilian, 0.0) {
                    let child_id = self.creatures[child].id;
                    let parent_sub = p1_saved.map(|i| self.creatures[i].subspecies).unwrap_or(0);
                    let pa_ph = p1_saved.map(|i| self.creatures[i].phenotype).unwrap_or(0);
                    let pb_ph = mate_saved.map(|i| self.creatures[i].phenotype).unwrap_or(pa_ph);
                    let mut sub = self.assign_birth_subspecies(parent_sub, kind, child_id);
                    if sub == 0 {
                        sub = self.creatures[child].subspecies;
                    }
                    let ph = self.pick_birth_phenotype(sub, pa_ph, pb_ph, child_id);
                    let (family, generation) =
                        self.assign_family_birth(p1_saved, mate_saved, kind, sub);
                    self.register_subspecies_birth(sub, child_id);
                    let sub_traits = self
                        .subspecies_by_id(sub)
                        .map(|s| s.birth_traits)
                        .unwrap_or(TraitMask::EMPTY);
                    let mut m = self.breed_traits(&parents);
                    let all = crate::traits::ALL_TRAITS;
                    for t in all {
                        if sub_traits.has(*t) && !m.has(*t) && !m.conflicts(*t) {
                            m.insert(*t);
                        }
                    }
                    if self.laws.get(Law::GeneSpaghetti) && self.rng.chance(0.5) {
                        let kk = all[self.rng.index(all.len())];
                        if !m.conflicts(kk) && !m.has(kk) {
                            m.insert(kk);
                        }
                    }
                    if self.laws.get(Law::MutantBox) && self.rng.chance(0.2) {
                        let kk = all[self.rng.index(all.len())];
                        if !m.conflicts(kk) && !m.has(kk) {
                            m.insert(kk);
                        }
                        self.creatures[child].max_hp *= 1.1;
                    }
                    self.set_traits(child, m);
                    let ch = &mut self.creatures[child];
                    ch.parent_a = pid_a;
                    ch.parent_b = pid_b;
                    ch.family = family;
                    ch.subspecies = sub;
                    ch.phenotype = ph;
                    ch.generation = generation;
                    ch.culture = meta.0;
                    ch.religion = meta.1;
                    ch.language = meta.2;
                    ch.clan = if meta.3 != 0 && self.rng.chance(0.6) {
                        meta.3
                    } else {
                        0
                    };
                    c.food = (c.food - 1.0).max(0.0);
                    c.pop += 1;
                }
            }
        } else {
            c.birth_acc = (c.birth_acc - 0.06).max(0.0);
        }

        let at_war = self.kingdom_at_war(k) && self.laws.get(Law::Armies);
        let desired_raw = if at_war {
            (((c.pop as f32) * 0.30).ceil() as u32).clamp(1, 7)
        } else {
            0
        };
        let keep_civilians = if at_war { 1 } else { 0 };
        let desired = desired_raw.min(c.pop.saturating_sub(2).max(keep_civilians));
        let mut current = soldiers;
        if current < desired {
            let mut need = desired - current;
            for ci2 in 0..self.creatures.len() {
                if need == 0 {
                    break;
                }
                let cr = &mut self.creatures[ci2];
                if cr.hp > 0.0
                    && cr.city == ci
                    && cr.kind.is_person()
                    && cr.kingdom == k
                    && cr.role == Role::Civilian
                {
                    cr.role = Role::Soldier;
                    cr.weapon = weapon_for(cr.kind, Role::Soldier);
                    let mul = cr.traits.hp_mul();
                    cr.max_hp = 18.0 * mul;
                    cr.hp = (cr.hp + 6.0).min(cr.max_hp);
                    cr.think = 0.0;
                    cr.attack_cd = 0.0;
                    need -= 1;
                }
            }
            let _ = &mut current;
        } else if current > desired {
            let mut extra = current - desired;
            for ci2 in 0..self.creatures.len() {
                if extra == 0 {
                    break;
                }
                let cr = &mut self.creatures[ci2];
                if cr.hp > 0.0
                    && cr.city == ci
                    && cr.kind.is_person()
                    && cr.role == Role::Soldier
                {
                    cr.role = Role::Civilian;
                    cr.weapon = Weapon::Fists;
                    let mul = cr.traits.hp_mul();
                    cr.max_hp = 10.0 * mul;
                    cr.hp = cr.hp.min(cr.max_hp);
                    cr.think = 0.0;
                    extra -= 1;
                }
            }
        }

        // Soldiers train at training dummies and gain experience.
        let dummies = c.amenities[AMEN_DUMMY] as f32;
        if dummies > 0.0 {
            for cr in &mut self.creatures {
                if cr.hp > 0.0
                    && cr.kind.is_person()
                    && cr.city == ci
                    && cr.kingdom == k
                    && cr.role == Role::Soldier
                {
                    cr.xp += 2.0 * dummies;
                    while cr.level < 30 && cr.xp >= Self::xp_need(cr.level) {
                        cr.xp -= Self::xp_need(cr.level);
                        cr.level += 1;
                        let mul = cr.traits.hp_mul();
                        cr.max_hp += 2.0 * mul;
                        cr.hp = cr.hp.min(cr.max_hp);
                    }
                }
            }
        }

        if c.capture_progress > 0.0 {
            c.capture_progress = (c.capture_progress - 0.02).max(0.0);
            if c.capture_progress == 0.0 {
                c.capture_by = 0;
            }
        }
        // Loyalty grows with food and amenities and falls in war and famine.
        let amenity_loy = c.amenities[AMEN_TEMPLE] as f32 * 0.05
            + c.amenities[AMEN_STATUE] as f32 * 0.04
            + c.amenities[AMEN_BONFIRE] as f32 * 0.03
            + c.amenities[AMEN_MARKET] as f32 * 0.03
            + c.amenities[AMEN_WELL] as f32 * 0.03
            + c.amenities[AMEN_SCHOOL] as f32 * 0.03;
        let mut loy = c.loyalty + age.loyalty_add() + amenity_loy;
        loy += if c.food >= 2.0 { 0.05 } else { -0.12 };
        if self.kingdom_at_war(k) {
            loy -= 0.08;
        }
        if c.capital {
            loy += 0.05;
        }
        if cul_t & (1 << 2) != 0 {
            loy += 0.04; // LOYAL
        }
        if lang_t & (1 << 2) != 0 {
            loy += 0.04; // SONG
        }
        if lang_t & (1 << 7) != 0 {
            loy += 0.03; // SECRET
        }
        if rel_t & (1 << 1) != 0 {
            loy += 0.02; // MOON
        }
        c.loyalty = loy.clamp(0.0, 100.0);
        c.wood = (c.wood - 0.015).max(0.0);
        let rebel = c.loyalty < 18.0
            && !c.capital
            && c.pop >= 5
            && self.laws.get(Law::Rebellions);
        self.cities[ci] = c;
        if rebel {
            self.rebel_city(ci);
        }
    }

    fn expand_city(&mut self, ci: usize, c: &mut City) -> bool {
        let k = c.kingdom;
        let center_x = c.cx as f32 + 0.5;
        let center_y = c.cy as f32 + 0.5;
        let rmax = (4.5 + c.level as f32 * 1.8 + c.territory as f32 / 30.0).min(14.0);
        let mut outside: Option<usize> = None;
        for _ in 0..28 {
            let ang = self.rng.f32() * std::f32::consts::TAU;
            let rad = 2.2 + self.rng.f32().sqrt() * (rmax - 2.2).max(0.1);
            let x = (center_x + ang.cos() * rad).floor() as i32;
            let y = (center_y + ang.sin() * rad).floor() as i32;
            if x < 1 || y < 1 || x >= world_w() as i32 - 1 || y >= world_h() as i32 - 1 {
                continue;
            }
            let i = y as usize * world_w() + x as usize;
            if self.owner[i] != 0
                || self.city_grid[i] != 0
                || !self.terrain[i].is_buildable()
                || self.fire[i] > 0
            {
                continue;
            }
            let mut too_close = false;
            for (j, o) in self.cities.iter().enumerate() {
                if j != ci && o.alive {
                    let dx = o.cx as f32 + 0.5 - (x as f32 + 0.5);
                    let dy = o.cy as f32 + 0.5 - (y as f32 + 0.5);
                    if dx * dx + dy * dy < 49.0 {
                        too_close = true;
                        break;
                    }
                }
            }
            if too_close {
                continue;
            }
            outside = Some(i);
            break;
        }
        let mut did = false;
        if let Some(i) = outside {
            self.owner[i] = k;
            self.city_grid[i] = (ci + 1) as u16;
            c.territory += 1;
            self.try_build(c, i);
            did = true;
        }
        if !did {
            let center_i = idx(c.cx, c.cy);
            for _ in 0..32 {
                let ang = self.rng.f32() * std::f32::consts::TAU;
                let rad = self.rng.f32().sqrt() * rmax;
                let x = (center_x + ang.cos() * rad).floor() as i32;
                let y = (center_y + ang.sin() * rad).floor() as i32;
                if !in_bounds(x, y) {
                    continue;
                }
                let i = y as usize * world_w() + x as usize;
                if i == center_i || self.city_grid[i] != (ci + 1) as u16 {
                    continue;
                }
                if !matches!(
                    self.structure[i],
                    Structure::None | Structure::Ruin | Structure::Abandoned
                ) {
                    continue;
                }
                if !self.terrain[i].is_buildable() || self.fire[i] > 0 {
                    continue;
                }
                if self.try_build(c, i) {
                    did = true;
                    break;
                }
            }
        }
        did
    }

    fn try_build(&mut self, c: &mut City, i: usize) -> bool {
        if !self.terrain[i].is_buildable() || self.fire[i] > 0 {
            return false;
        }
        let cap = 6 + c.houses * 2 + c.house_tiers * 2 + c.level as u32 * 3;
        let want_farm = c.farms * 2 < c.houses + 1;
        let need_house = c.pop + 2 >= cap;
        let roll = self.rng.f32();
        let want_bonfire = c.amenities[AMEN_BONFIRE] == 0 && c.houses >= 2;
        let s = if want_farm {
            Structure::Farm
        } else if need_house {
            Structure::House
        } else if want_bonfire && roll < 0.45 {
            Structure::Bonfire
        } else if roll < 0.36 {
            Structure::House
        } else if roll < 0.56 {
            Structure::Farm
        } else if roll < 0.80 {
            Structure::Road
        } else {
            self.pick_amenity(c)
        };
        self.tier[i] = 0;
        self.site_target[i] = 0;
        self.site_progress[i] = 0;
        self.decay[i] = 0;
        if s == Structure::Road {
            if self.terrain[i] == Terrain::Forest {
                self.terrain[i] = Terrain::Grass;
            }
            self.structure[i] = Structure::Road;
        } else {
            // Real buildings start as a construction site and finish over time.
            self.structure[i] = Structure::ConstructionSite;
            self.site_target[i] = s.tag();
            self.site_progress[i] = 0;
            self.tier[i] = 0;
            self.decay[i] = 0;
            self.damage[i] = 0;
        }
        self.fire[i] = 0;
        self.lava_ttl[i] = 0;
        self.trees[i] = 0;
        self.tree_grow[i] = 0;
        true
    }

    /// Pick the next special building a city wants for its level.
    fn pick_amenity(&mut self, c: &City) -> Structure {
        let wants: [(bool, Structure); 14] = [
            (c.amenities[AMEN_BONFIRE] == 0, Structure::Bonfire),
            (c.level >= 1 && c.amenities[AMEN_STOCKPILE] == 0, Structure::Stockpile),
            (c.level >= 2 && c.amenities[AMEN_WELL] == 0, Structure::Well),
            (c.level >= 2 && c.amenities[AMEN_STATUE] == 0, Structure::Statue),
            (c.level >= 2 && c.amenities[AMEN_TEMPLE] == 0, Structure::Temple),
            (c.level >= 2 && c.amenities[AMEN_MARKET] == 0, Structure::Market),
            (c.level >= 2 && c.amenities[AMEN_DUMMY] == 0, Structure::TrainingDummy),
            (c.level >= 3 && c.amenities[AMEN_LIBRARY] == 0, Structure::Library),
            (c.level >= 3 && c.amenities[AMEN_SCHOOL] == 0, Structure::School),
            (c.level >= 3 && c.amenities[AMEN_BARRACKS] == 0, Structure::Barracks),
            (c.level >= 3 && c.amenities[AMEN_WATCHTOWER] == 0, Structure::Watchtower),
            (c.level >= 3 && c.amenities[AMEN_MINE] == 0, Structure::Mine),
            (c.level >= 3 && c.amenities[AMEN_DOCK] == 0, Structure::Dock),
            (c.level >= 4 && c.amenities[AMEN_WINDMILL] == 0, Structure::Windmill),
        ];
        for (want, s) in wants {
            if want {
                return s;
            }
        }
        let extra = [
            Structure::House,
            Structure::Temple,
            Structure::Market,
            Structure::School,
            Structure::Well,
            Structure::Statue,
            Structure::Watchtower,
            Structure::Barracks,
            Structure::TrainingDummy,
            Structure::Stockpile,
        ];
        extra[self.rng.index(extra.len())]
    }

    fn update_settlement(&mut self, dt: f32) {
        if !self.laws.get(Law::Expansion) {
            return;
        }
        let klen = self.kingdoms.len();
        for k in 1..klen {
            if !self.kingdoms[k].alive {
                continue;
            }
            self.kingdoms[k].settle_timer -= dt;
            if self.kingdoms[k].settle_timer > 0.0 {
                continue;
            }
            self.kingdoms[k].settle_timer = 24.0 + self.rng.f32() * 20.0;
            let kid = k as u16;
            let city_count = self
                .cities
                .iter()
                .filter(|c| c.alive && c.kingdom == kid)
                .count();
            if city_count == 0 || city_count >= 5 {
                continue;
            }
            if self.cities.iter().filter(|c| c.alive).count() >= MAX_CITIES - 1 {
                continue;
            }
            if self.creatures.len() >= MAX_CREATURES - 25 {
                continue;
            }
            let origins: Vec<(usize, usize)> = self
                .cities
                .iter()
                .filter(|c| c.alive && c.kingdom == kid && c.pop >= 10)
                .map(|c| (c.cx, c.cy))
                .collect();
            if origins.is_empty() {
                continue;
            }
            let (ox, oy) = origins[self.rng.index(origins.len())];
            let race = self.kingdoms[k].race;
            let mut site: Option<(i32, i32)> = None;
            for _ in 0..70 {
                let ang = self.rng.f32() * std::f32::consts::TAU;
                let rad = 11.0 + self.rng.f32() * 13.0;
                let x = (ox as f32 + 0.5 + ang.cos() * rad).floor() as i32;
                let y = (oy as f32 + 0.5 + ang.sin() * rad).floor() as i32;
                if x < 4 || y < 4 || x >= world_w() as i32 - 4 || y >= world_h() as i32 - 4 {
                    continue;
                }
                let i = y as usize * world_w() + x as usize;
                if self.owner[i] != 0
                    || self.city_grid[i] != 0
                    || !self.terrain[i].is_buildable()
                    || self.fire[i] > 0
                {
                    continue;
                }
                let mut too_close = false;
                for c in &self.cities {
                    if c.alive {
                        let dx = c.cx as f32 + 0.5 - (x as f32 + 0.5);
                        let dy = c.cy as f32 + 0.5 - (y as f32 + 0.5);
                        if dx * dx + dy * dy < 81.0 {
                            too_close = true;
                            break;
                        }
                    }
                }
                if too_close {
                    continue;
                }
                if self.count_unowned_buildable(x, y, 3) < 10 {
                    continue;
                }
                site = Some((x, y));
                break;
            }
            if let Some((x, y)) = site {
                if let Some(ci) = self.found_city(x, y, race, Some(kid), false, 1) {
                    let cname = self.cities[ci].name.clone();
                    let cx = self.cities[ci].cx as f32 + 0.5;
                    let cy = self.cities[ci].cy as f32 + 0.5;
                    self.log.push(LogEntry {
                        text: format!("A NEW CITY: {}", cname),
                        color: LOG_GOLD,
                    });
                    self.add_text(cx, cy, format!("{} FOUNDED", cname), 0xF2C14E);
                }
            }
        }
    }

    fn update_wildlife(&mut self, dt: f32) {
        let mut ready: Vec<(usize, CreatureKind, f32, f32)> = Vec::new();
        for (i, c) in self.creatures.iter_mut().enumerate() {
            if c.hp > 0.0
                && !c.kind.is_person()
                && c.kind.info().breed
                && !c.traits.has(TraitKind::Infertile)
            {
                c.breed_cd -= dt;
                if c.breed_cd <= 0.0 {
                    ready.push((i, c.kind, c.x, c.y));
                }
            }
        }
        if ready.is_empty() {
            return;
        }
        let sheep_total = self
            .creatures
            .iter()
            .filter(|c| c.kind == CreatureKind::Sheep && c.hp > 0.0)
            .count() as u32;
        for (i, kind, x, y) in ready {
            if i >= self.creatures.len() || self.creatures[i].hp <= 0.0 {
                continue;
            }
            let info = kind.info();
            self.creatures[i].breed_cd = if kind == CreatureKind::Wolf {
                20.0 + self.rng.f32() * 12.0
            } else {
                14.0 + self.rng.f32() * 14.0
            };
            let total = self
                .creatures
                .iter()
                .filter(|c| c.kind == kind && c.hp > 0.0)
                .count() as u32;
            let cap = info.max_count as u32;
            if cap == 0 || total >= cap || self.creatures.len() >= MAX_CREATURES - 8 {
                continue;
            }
            if kind == CreatureKind::Wolf && sheep_total <= 12 {
                continue;
            }
            let base_p = if kind == CreatureKind::Sheep {
                0.75
            } else if kind == CreatureKind::Wolf {
                0.55
            } else {
                0.35
            };
            let chance_p = (base_p * self.creatures[i].traits.fertility_mul()).min(0.95);
            if !self.rng.chance(chance_p) {
                continue;
            }
            let bx = x + self.rng.range_f32(-1.5, 1.5);
            let by = y + self.rng.range_f32(-1.5, 1.5);
            let parent = self.creatures[i].traits;
            if let Some(child) = self.add_creature(kind, bx, by, 0, NO_CITY, Role::Civilian, 0.0) {
                let m = self.breed_traits(&[parent]);
                self.set_traits(child, m);
            }
        }
        // Wild animals appear on their own when the law is on.
        if self.laws.get(Law::AnimalSpawn)
            && self.tick_count % 240 == 0
            && self.rng.chance(0.5)
            && self.creatures.len() < MAX_CREATURES - 12
        {
            let kinds = [
                CreatureKind::Sheep,
                CreatureKind::Chicken,
                CreatureKind::Cow,
                CreatureKind::Rabbit,
                CreatureKind::Fox,
                CreatureKind::Bear,
                CreatureKind::Wolf,
            ];
            let kind = kinds[self.rng.index(kinds.len())];
            let cap = kind.info().max_count as u32;
            let total = self
                .creatures
                .iter()
                .filter(|c| c.kind == kind && c.hp > 0.0)
                .count() as u32;
            if cap == 0 || total < cap {
                for _ in 0..20 {
                    let x = self.rng.range_f32(2.0, world_w() as f32 - 2.0);
                    let y = self.rng.range_f32(2.0, world_h() as f32 - 2.0);
                    let i = idx(x as usize, y as usize);
                    if self.terrain[i].is_walkable()
                        && self.structure[i] == Structure::None
                        && self.fire[i] == 0
                    {
                        let _ = self.add_creature(kind, x, y, 0, NO_CITY, Role::Civilian, 2.0);
                        break;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check_consistent(g: &Game) {
        assert!(g.creatures.len() <= MAX_CREATURES);
        for (ci, c) in g.cities.iter().enumerate() {
            if c.alive {
                let center = idx(c.cx, c.cy);
                assert_eq!(g.structure[center], Structure::TownHall, "city {} lost hall", c.name);
                assert_eq!(g.city_grid[center], (ci + 1) as u16);
                assert_eq!(g.owner[center], c.kingdom);
                assert!(g.kingdoms[c.kingdom as usize].alive);
            }
        }
        for i in 0..world_n() {
            let cg = g.city_grid[i] as usize;
            if cg > 0 {
                assert!(cg <= g.cities.len());
                assert!(g.cities[cg - 1].alive);
            }
            let o = g.owner[i] as usize;
            if o > 0 {
                assert!(o < g.kingdoms.len());
                assert!(g.kingdoms[o].alive);
            }
            let tc = g.trees[i];
            if tc != 0 {
                assert!((tc & 0x3F) >= 1 && (tc & 0x3F) <= TREE_SPECIES);
                assert!((tc >> 6) <= 2);
            }
        }
        for c in &g.creatures {
            assert!(c.hp > 0.0);
            assert!(c.x.is_finite() && c.y.is_finite());
            if c.kind.is_person() && c.kingdom != 0 {
                assert!(g.kingdoms[c.kingdom as usize].alive);
                if c.city != NO_CITY {
                    assert!(g.cities[c.city].alive);
                }
            }
        }
    }

    fn first_city(g: &Game) -> (i32, i32) {
        let c = g.cities.iter().find(|c| c.alive).expect("no city");
        (c.cx as i32, c.cy as i32)
    }

    #[test]
    fn generation_has_land_and_kingdoms() {
        let _guard = lock_test_world();
        for seed in [1u32, 2, 3, 42, 1337, 98765] {
            let g = Game::new(seed);
            let land = g
                .terrain
                .iter()
                .filter(|t| t.is_buildable())
                .count() as f32
                / world_n() as f32;
            assert!(land > 0.42 && land < 0.58, "seed {} land {}", seed, land);
            let st = g.stats();
            assert!(st.kingdoms >= 3, "seed {} kingdoms {}", seed, st.kingdoms);
            assert!(st.pop >= 15, "seed {} pop {}", seed, st.pop);
            assert!(st.sheep + st.wolves > 0);
            assert_eq!(st.cities as usize, g.cities.len());
            check_consistent(&g);
        }
    }

    #[test]
    fn raising_and_lowering_works() {
        let _guard = lock_test_world();
        let mut g = Game::new(42);
        let target = (0..world_n())
            .find(|&i| g.terrain[i] == Terrain::DeepWater)
            .expect("no deep water");
        let x = (target % world_w()) as f32 + 0.5;
        let y = (target / world_w()) as f32 + 0.5;
        for _ in 0..5 {
            g.apply_tool(Tool::Raise, x, y, 1);
        }
        assert!(g.terrain[target].is_buildable(), "raise failed: {:?}", g.terrain[target]);
        for _ in 0..6 {
            g.apply_tool(Tool::Lower, x, y, 1);
        }
        assert!(g.terrain[target].is_water(), "lower failed: {:?}", g.terrain[target]);
        check_consistent(&g);
    }

    #[test]
    fn every_tool_runs() {
        let _guard = lock_test_world();
        for (n, tool) in TOOLS.iter().enumerate() {
            let mut g = Game::new(100 + n as u32);
            let (cx, cy) = first_city(&g);
            g.apply_tool(*tool, cx as f32 + 0.5, cy as f32 + 0.5, 3);
            check_consistent(&g);
            for _ in 0..40 {
                g.tick(SIM_STEP);
            }
            check_consistent(&g);
        }
    }

    #[test]
    fn meteor_burns_and_razes() {
        let _guard = lock_test_world();
        let mut g = Game::new(42);
        let (cx, cy) = first_city(&g);
        let before = g.creatures.len();
        g.apply_tool(Tool::Meteor, cx as f32 + 0.5, cy as f32 + 0.5, 3);
        assert!(g.creatures.len() < before);
        assert!(g.terrain.iter().any(|t| *t == Terrain::Lava));
        check_consistent(&g);
        for _ in 0..400 {
            g.tick(SIM_STEP);
            check_consistent(&g);
        }
    }

    #[test]
    fn weapons_and_status_effects_work() {
        let _guard = lock_test_world();
        assert_eq!(weapon_for(CreatureKind::Human, Role::Soldier), Weapon::Sword);
        assert_eq!(weapon_for(CreatureKind::Elf, Role::Soldier), Weapon::Bow);
        assert_eq!(weapon_for(CreatureKind::Dwarf, Role::Soldier), Weapon::Warhammer);
        assert_eq!(weapon_for(CreatureKind::Orc, Role::Soldier), Weapon::Axe);
        assert_eq!(weapon_for(CreatureKind::Human, Role::Civilian), Weapon::Fists);
        assert!(Weapon::Axe.damage() > Weapon::Sword.damage());
        assert!(Weapon::Bow.range() > Weapon::Sword.range());

        // Blessing marks creatures near the brush and cures status effects.
        let mut g = Game::new(42);
        let (cx, cy) = first_city(&g);
        let px = cx as f32 + 0.5;
        let py = cy as f32 + 0.5;
        for c in &mut g.creatures {
            c.burning = 4.0;
        }
        g.apply_tool(Tool::Bless, px, py, 6);
        let near: Vec<&Creature> = g
            .creatures
            .iter()
            .filter(|c| {
                let dx = c.x - px;
                let dy = c.y - py;
                dx * dx + dy * dy <= 6.3 * 6.3
            })
            .collect();
        assert!(!near.is_empty());
        assert!(near.iter().all(|c| c.blessed > 0.0 && c.burning == 0.0));

        // Fire sets nearby creatures alight.
        g.apply_tool(Tool::Fire, px, py, 6);
        assert!(g.creatures.iter().any(|c| c.burning > 0.0));

        // Damage over time lowers total health and counts down.
        let mut g2 = Game::new(43);
        let i = g2.creatures.iter().position(|c| c.kind.is_person()).unwrap();
        g2.creatures[i].burning = 5.0;
        g2.creatures[i].bleeding = 5.0;
        g2.creatures[i].poisoned = 5.0;
        let hp_before: f32 = g2.creatures.iter().map(|c| c.hp).sum();
        for _ in 0..5 {
            g2.tick(SIM_STEP);
        }
        let hp_after: f32 = g2.creatures.iter().map(|c| c.hp).sum();
        assert!(hp_after < hp_before, "status damage did not hurt");
        assert!(g2.creatures.iter().all(|c| c.bleeding < 5.0 || c.bleeding == 0.0));

        // Stunned creatures do not move and recover over time.
        let mut g3 = Game::new(44);
        let i = g3.creatures.iter().position(|c| c.kind.is_person()).unwrap();
        g3.creatures[i].stunned = 5.0;
        g3.creatures[i].tx = 200.0;
        g3.creatures[i].ty = 100.0;
        let (x0, y0) = (g3.creatures[i].x, g3.creatures[i].y);
        g3.tick(SIM_STEP);
        let c = &g3.creatures[i];
        assert_eq!((c.x, c.y), (x0, y0), "stunned creature moved");
        assert!(c.stunned < 5.0 && c.stunned > 0.0);

        // Weapons deal their own damage and can apply effects on hit.
        let mut g4 = Game::new(45);
        let a = g4.creatures.iter().position(|c| c.kind.is_person()).unwrap();
        let b = (0..g4.creatures.len())
            .find(|&j| j != a && g4.creatures[j].hp >= 8.0)
            .unwrap();
        g4.creatures[a].weapon = Weapon::Axe;
        g4.creatures[a].blessed = 0.0;
        g4.creatures[a].traits = TraitMask::EMPTY;
        g4.creatures[b].traits = TraitMask::EMPTY;
        g4.creatures[a].gear = u16::MAX;
        g4.creatures[b].gear = u16::MAX;
        g4.creatures[b].favorite = false;
        g4.creatures[a].level = 1;
        g4.creatures[a].culture = 0;
        g4.creatures[a].religion = 0;
        g4.creatures[a].language = 0;
        g4.creatures[a].role = Role::Soldier;
        g4.laws.set(Law::AngryVillagers, false);
        let hp = g4.creatures[b].hp;
        let mut mul = 1.0f32;
        if g4.culture_bits(g4.creatures[a].culture) & 1 != 0 {
            mul += 0.10;
        }
        if g4.religion_bits(g4.creatures[a].religion) & (1 << 2) != 0 {
            mul += 0.10;
        }
        if g4.language_bits(g4.creatures[a].language) & (1 << 4) != 0 {
            mul += 0.08;
        }
        g4.strike(a, b);
        assert!((hp - g4.creatures[b].hp - Weapon::Axe.damage() * mul).abs() < 0.001);
        g4.creatures[a].weapon = Weapon::Bow;
        g4.creatures[a].blessed = 0.0;
        for _ in 0..60 {
            g4.creatures[b].hp = 100.0;
            g4.strike(a, b);
            if g4.creatures[b].poisoned > 0.0 {
                break;
            }
        }
        assert!(g4.creatures[b].poisoned > 0.0, "bow did not poison");

        // Hover lookup finds the nearest creature and lists its statuses.
        let mut g5 = Game::new(46);
        let i = g5.creatures.iter().position(|c| c.kind.is_person()).unwrap();
        {
            let c = &mut g5.creatures[i];
            c.bleeding = 2.0;
            c.blessed = 3.0;
            c.infected = true;
        }
        let (hx, hy) = (g5.creatures[i].x, g5.creatures[i].y);
        let found = g5.creature_at(hx, hy, 0.5).expect("creature not found");
        let st = found.active_statuses();
        assert_eq!(st.len(), 3);
        assert!(st.iter().any(|(n, s)| *n == "BLEEDING" && *s == 2.0));
        assert!(st.iter().any(|(n, s)| *n == "BLESSED" && *s == 3.0));
        assert!(st.iter().any(|(n, s)| *n == "PLAGUE" && *s == 0.0));
        assert_eq!(found.weapon.name(), found.weapon.name());
        assert_ne!(found.id, 0);
        assert_eq!(g5.creature_by_id(found.id).unwrap().id, found.id);
        assert!(g5.creature_by_id(999_999).is_none());
        let mut ids: Vec<u64> = g5.creatures.iter().map(|c| c.id).collect();
        ids.sort_unstable();
        let count = ids.len();
        ids.dedup();
        assert_eq!(ids.len(), count, "creature ids are not unique");
        assert!(g5.next_creature_id > ids[count - 1]);
        check_consistent(&g);
    }

    #[test]
    fn catalog_creatures_and_items_work() {
        let _guard = lock_test_world();
        use crate::items::items;
        assert_eq!(ALL_SPECIES.len(), 118);
        assert_eq!(items().len(), 159);
        for (i, k) in ALL_SPECIES.iter().enumerate() {
            assert_eq!(k.tag() as usize, i);
            assert_eq!(CreatureKind::from_tag(k.tag()), Some(*k));
            assert!(!k.name().is_empty());
            assert!(k.info().hp > 0.0 && k.info().lifespan > 0.0);
        }
        assert!(CreatureKind::from_tag(255).is_none());
        let gear = items().iter().filter(|it| it.is_gear()).count();
        assert_eq!(gear, 97);
        for cat in 0..crate::items::ALL_CATS.len() {
            assert!(!crate::items::items_in_cat(cat).is_empty());
        }

        // Spawn every species where it can live, then let the world run.
        let mut g = Game::new(7);
        for kind in ALL_SPECIES {
            let hab = kind.info().habitat;
            let mut spot = (world_w() as f32 * 0.5, world_h() as f32 * 0.5);
            'find: for y in 4..world_h() - 4 {
                for x in 4..world_w() - 4 {
                    let t = g.terrain[y * world_w() + x];
                    let ok = match hab {
                        Habitat::Land => t.is_buildable(),
                        Habitat::Water | Habitat::Amphibious => t.is_water(),
                        Habitat::Air => true,
                    };
                    if ok {
                        spot = (x as f32 + 0.5, y as f32 + 0.5);
                        break 'find;
                    }
                }
            }
            let placed = g.spawn_species(kind, spot.0, spot.1, 2);
            assert!(placed >= 1, "could not spawn {}", kind.name());
        }
        check_consistent(&g);
        for _ in 0..30 {
            g.tick(SIM_STEP);
            check_consistent(&g);
        }

        // Equipment arms a creature; food heals it; resources go to a city.
        let sword = items().iter().position(|it| it.name == "IRON SWORD").unwrap();
        let armor = items().iter().position(|it| it.name == "IRON ARMOR").unwrap();
        let bread = items().iter().position(|it| it.name == "BREAD").unwrap();
        let gold = items().iter().position(|it| it.name == "GOLD").unwrap();
        let p = g.creatures.iter().position(|c| c.kind.is_person()).unwrap();
        let (px, py) = (g.creatures[p].x, g.creatures[p].y);
        assert_eq!(g.apply_item(sword, px, py, 0.8), ItemResult::Equipped);
        let armed = g.creatures.iter().find(|c| c.gear == sword as u16).unwrap();
        assert_eq!(armed.gear_attack(), items()[sword].damage);
        assert_eq!(armed.weapon, Weapon::Sword);
        let rid = armed.id;
        let (ax, ay) = (armed.x, armed.y);
        assert_eq!(g.apply_item(armor, ax, ay, 0.01), ItemResult::Equipped);
        if let Some(c) = g.creatures.iter_mut().find(|c| c.id == rid) {
            c.hp = 2.0;
            c.max_hp = 40.0;
        }
        let (bx, by) = {
            let c = g.creatures.iter().find(|c| c.id == rid).unwrap();
            (c.x, c.y)
        };
        let before_hp = g.creatures.iter().find(|c| c.id == rid).unwrap().hp;
        let _ = g.apply_item(bread, bx, by, 0.01);
        let after_hp = g.creatures.iter().find(|c| c.id == rid).unwrap().hp;
        assert!(after_hp > before_hp, "food did not heal");

        let (cx, cy) = first_city(&g);
        g.cities.iter_mut().find(|c| c.alive).unwrap().food = 0.0;
        assert_eq!(
            g.apply_item(gold, cx as f32 + 0.5, cy as f32 + 0.5, 0.001),
            ItemResult::Stored
        );
        assert!(g.cities.iter().any(|c| c.alive && c.food > 0.0));
        check_consistent(&g);
    }

    #[test]
    fn traits_work() {
        let _guard = lock_test_world();
        use crate::traits::{ALL_TRAITS, TRAIT_COUNT};
        assert_eq!(ALL_TRAITS.len(), TRAIT_COUNT);
        let mut g = Game::new(11);
        let (cx, cy) = first_city(&g);
        let id0 = g.creatures.iter().find(|c| c.kind.is_person()).unwrap().id;
        let (x, y) = {
            let c = g.creatures.iter().find(|c| c.id == id0).unwrap();
            (c.x, c.y)
        };
        let idx = g.creatures.iter().position(|c| c.id == id0).unwrap();
        g.set_traits(idx, TraitMask::default());
        let base_hp = g.creatures[idx].max_hp;
        let base_life = g.creatures[idx].lifespan;
        assert_eq!(
            g.toggle_trait_area(x, y, 0.01, TraitKind::Strong),
            TraitResult::Added
        );
        assert!(g.creatures[idx].traits.has(TraitKind::Strong));
        assert_eq!(g.creatures[idx].traits.damage_add(), 3.0);
        assert!(g.creatures[idx].max_hp > base_hp);
        assert!(g.creatures[idx].lifespan > base_life);
        assert_eq!(
            g.toggle_trait_area(x, y, 0.01, TraitKind::Strong),
            TraitResult::Removed
        );
        assert!(!g.creatures[idx].traits.has(TraitKind::Strong));
        assert!((g.creatures[idx].max_hp - base_hp).abs() < 1e-3);
        assert_eq!(
            g.toggle_trait_area(-50.0, -50.0, 0.01, TraitKind::Strong),
            TraitResult::NotFound
        );
        // Giant raises health and damage; Peaceful stops attacks.
        let mut m = TraitMask::default();
        m.insert(TraitKind::Giant);
        g.set_traits(idx, m);
        assert!((g.creatures[idx].traits.hp_mul() - 1.5).abs() < 1e-4);
        assert!(g.creatures[idx].max_hp > base_hp);
        let mut pm = TraitMask::default();
        pm.insert(TraitKind::Peaceful);
        assert!(!pm.can_attack());
        let mut am = TraitMask::default();
        am.insert(TraitKind::Bloodlust);
        assert!(am.can_attack() && am.attacks_any());
        // Fire Proof cannot burn and Immune cannot be infected.
        let mut m = TraitMask::default();
        m.insert(TraitKind::FireProof);
        m.insert(TraitKind::Immune);
        g.set_traits(idx, m);
        g.creatures[idx].burning = 3.0;
        g.tick(SIM_STEP);
        let (px, py) = {
            let c = g.creatures.iter().find(|c| c.id == id0).unwrap();
            assert_eq!(c.burning, 0.0);
            assert!(!c.infected);
            (c.x, c.y)
        };
        g.apply_plague(px, py, 1);
        let c = g.creatures.iter().find(|c| c.id == id0).unwrap();
        assert!(!c.infected, "immune creature got the plague");
        // Children can inherit parent traits.
        let mut parent = TraitMask::default();
        for k in [
            TraitKind::Fast,
            TraitKind::Strong,
            TraitKind::Lucky,
            TraitKind::Tough,
            TraitKind::Genius,
        ] {
            parent.insert(k);
        }
        let mut inherited = 0;
        for _ in 0..40 {
            let m = g.breed_traits(&[parent]);
            if m.iter().any(|k| parent.has(k)) {
                inherited += 1;
            }
        }
        assert!(inherited > 10, "traits did not inherit: {inherited}");
        // New spawns get random traits.
        for k in [CreatureKind::Sheep, CreatureKind::Wolf, CreatureKind::Human] {
            for _ in 0..30 {
                g.spawn_species(k, cx as f32 + 0.5, cy as f32 + 0.5, 1);
            }
        }
        let with_traits = g
            .creatures
            .iter()
            .filter(|c| !c.traits.is_empty())
            .count();
        assert!(with_traits > 10, "random traits missing: {with_traits}");
        for _ in 0..60 {
            g.tick(SIM_STEP);
            check_consistent(&g);
        }
    }

    #[test]
    fn simulation_grows_and_stays_stable() {
        let _guard = lock_test_world();
        for seed in [12345u32, 42, 777, 2024] {
            let mut g = Game::new(seed);
            let s0 = g.stats();
            let mut wars_seen = 0usize;
            for _ in 0..1800 {
                g.tick(SIM_STEP);
                if !g.wars.is_empty() {
                    wars_seen += 1;
                }
                if g.tick_count % 300 == 0 {
                    check_consistent(&g);
                }
            }
            let s1 = g.stats();
            eprintln!(
                "seed {} pop {}->{} cities {}->{} kingdoms {}->{} creatures {}->{} sheep {} wolves {} wars_now {} war_ticks {}",
                seed, s0.pop, s1.pop, s0.cities, s1.cities, s0.kingdoms, s1.kingdoms, s0.creatures, s1.creatures, s1.sheep, s1.wolves, g.wars.len(), wars_seen
            );
            assert!(s1.pop > s0.pop, "seed {} pop {} -> {}", seed, s0.pop, s1.pop);
            assert!(s1.cities >= s0.cities);
            assert!(s1.cities <= MAX_CITIES as u32);
            check_consistent(&g);
        }
    }

    #[test]
    fn deep_world_features_work() {
        let _guard = lock_test_world();
        let mut g = Game::new(555);
        // 199 powers, all with a unique label.
        assert_eq!(TOOLS.len(), 199);
        let mut seen = std::collections::HashSet::new();
        for tool in TOOLS {
            assert!(seen.insert(tool.label()), "duplicate label {}", tool.label());
        }
        // Laws toggle.
        let law = Law::PopLimit100;
        let before = g.laws.get(law);
        g.laws.toggle(law);
        assert_eq!(g.laws.get(law), !before);
        // Ages apply their effects.
        g.set_age(Age::Dark);
        assert!(g.age.is_dark());
        assert!(g.sunlight() <= 0.5);
        g.set_age(Age::Wonders);
        assert!(g.age.heal() > 0.0);
        // Kings, clans, cultures, religions and languages exist.
        let k = g
            .kingdoms
            .iter()
            .skip(1)
            .find(|kd| kd.alive)
            .map(|kd| kd.id)
            .expect("a kingdom");
        assert!(g.kingdom_alive(k));
        let king = g.kingdoms[k as usize].king;
        assert!(
            g.creatures.iter().any(|c| c.kingdom == k && c.id == king),
            "kingdom {} has no living king", k
        );
        assert!(!g.clans.is_empty());
        assert!(!g.cultures.is_empty());
        assert!(!g.religions.is_empty());
        assert!(!g.languages.is_empty());
        assert!(g.creatures.iter().any(|c| !c.name.is_empty()));
        // Diplomacy: opinion, alliance and war.
        let ids: Vec<u16> = g
            .kingdoms
            .iter()
            .skip(1)
            .filter(|kd| kd.alive)
            .map(|kd| kd.id)
            .collect();
        let mut pair = None;
        for ai in 0..ids.len() {
            for bi in (ai + 1)..ids.len() {
                let (a, b) = (ids[ai], ids[bi]);
                if !Game::is_at_war(&g.wars, a, b) && !g.are_allied(a, b) {
                    pair = Some((a, b));
                }
            }
        }
        if let Some((a, b)) = pair {
            g.add_opinion(a, b, 50.0);
            assert!(g.opinion(a, b) >= 50.0);
            g.form_alliance(a, b);
            assert!(g.are_allied(a, b));
            g.start_war(a, b);
            assert!(Game::is_at_war(&g.wars, a, b));
            assert!(!g.are_allied(a, b));
        }
        // A non-capital city can rebel into a new kingdom.
        let rebel_ci = g
            .cities
            .iter()
            .enumerate()
            .find(|(_, c)| c.alive && !c.capital && c.kingdom != 0)
            .map(|(i, _)| i);
        if let Some(ci) = rebel_ci {
            let old_k = g.cities[ci].kingdom;
            g.rebel_city(ci);
            let new_k = g.cities[ci].kingdom;
            assert_ne!(new_k, old_k);
            assert!(g.kingdom_alive(new_k));
            check_consistent(&g);
        }
        // Cities build special amenity buildings as they level up.
        let ci = g.cities.iter().position(|c| c.alive).unwrap();
        let mut c = g.cities[ci].clone();
        c.level = 4;
        c.pop = 50;
        c.houses = 30;
        c.farms = 30;
        c.amenities = [0; AMEN_COUNT];
        let want = g.pick_amenity(&c);
        assert!(
            want.amenity_index().is_some(),
            "expected a special building, got {:?}",
            want
        );
        let mut placed = false;
        let mut tried = 0;
        for i in 0..world_n() {
            if tried >= 200 || placed {
                break;
            }
            let orig_t = g.terrain[i];
            if g.city_grid[i] == (ci + 1) as u16
                && g.structure[i] == Structure::None
                && orig_t.is_buildable()
                && g.fire[i] == 0
                && i != idx(c.cx, c.cy)
            {
                tried += 1;
                let mut c2 = c.clone();
                if g.try_build(&mut c2, i) {
                    if g.structure[i] == Structure::ConstructionSite {
                        let target = Structure::from_tag(g.site_target[i]).unwrap_or(Structure::None);
                        if target.amenity_index().is_some() {
                            // Finish the site, then the city counts the building.
                            g.site_progress[i] = 100;
                            g.update_buildings(0.5);
                            g.recalc_city_stats();
                            assert!(g.cities[ci].amenities[target.amenity_index().unwrap()] >= 1);
                            assert!(g.structure[i].amenity_index().is_some());
                            placed = true;
                        } else {
                            g.structure[i] = Structure::None;
                            g.terrain[i] = orig_t;
                            g.tier[i] = 0;
                            g.site_target[i] = 0;
                            g.site_progress[i] = 0;
                            g.decay[i] = 0;
                        }
                    } else {
                        g.structure[i] = Structure::None;
                        g.terrain[i] = orig_t;
                    }
                }
            }
        }
        assert!(placed, "city never built an amenity building");
        // Ages change on their own and disasters run without breaking the world.
        g.age_auto = true;
        g.age_timer = AGE_LENGTH - 0.01;
        let before_age = g.age;
        g.tick(SIM_STEP);
        assert_ne!(g.age, before_age, "age did not advance");
        g.laws.set(Law::NaturalDisasters, true);
        g.laws.set(Law::OtherDisasters, true);
        g.disaster_timer = 0.5;
        g.event_timer = 0.5;
        g.laws.set(Law::Rebellions, true);
        for _ in 0..900 {
            g.tick(SIM_STEP);
            if g.tick_count % 150 == 0 {
                check_consistent(&g);
            }
        }
        check_consistent(&g);
        assert!(g.stats().creatures > 0);
    }

    #[test]
    fn clouds_cross_map_and_affect_below() {
        let _guard = lock_test_world();
        let mut g = Game::new(321);
        let w = world_w();
        let y = (world_h() / 2) as f32 + 0.5;
        // Fires across the whole map; the rain cloud must put out all of them.
        let row = (world_h() / 2) * w;
        let cols = [25usize, 90, 150, 215, 245];
        for &x in &cols {
            g.fire[row + x] = 100;
        }
        g.spawn_cloud(CloudKind::Rain, 4.0, y, 3);
        assert_eq!(g.clouds.len(), 1);
        let cl = g.clouds[0].clone();
        assert!(cl.r >= 6.0, "cloud should be bigger than before");
        assert_eq!(cl.vx, 3.0, "cloud moves right");
        let mut reach = cl.x;
        for _ in 0..400 {
            g.update_clouds(0.5);
            if let Some(cur) = g.clouds.first() {
                reach = reach.max(cur.x);
            }
        }
        assert!(
            reach > w as f32 - 5.0,
            "cloud should cross the whole map, reached {}",
            reach
        );
        assert!(g.clouds.is_empty(), "cloud should leave after crossing");
        for &x in &cols {
            assert_eq!(g.fire[row + x], 0, "rain cloud missed fire at column {}", x);
        }
    }

    #[test]
    fn spawner_powers_work() {
        let _guard = lock_test_world();
        let spawners: [(Tool, u8, CreatureKind, Option<Terrain>); 7] = [
            (Tool::IceTower, 8, CreatureKind::ColdOne, Some(Terrain::Permafrost)),
            (Tool::FlameTower, 9, CreatureKind::Demon, None),
            (Tool::AngleTower, 10, CreatureKind::Angle, None),
            (Tool::Beehive, 11, CreatureKind::Bee, None),
            (Tool::Biomass, 12, CreatureKind::Bioblob, Some(Terrain::Corrupted)),
            (Tool::Cybercore, 13, CreatureKind::Assimilator, Some(Terrain::Crystal)),
            (Tool::SuperPumpkin, 14, CreatureKind::LilPumpkin, None),
        ];
        for (n, (tool, relic_kind, want_creature, want_terrain)) in spawners.iter().enumerate() {
            // Use the default size so parallel tests keep the same global grid.
            let mut g = Game::new(900 + n as u32);
            let w = world_w();
            let place = (0..world_n()).find(|&i| {
                g.terrain[i].is_walkable() && g.structure[i] == Structure::None
            });
            let Some(place) = place else {
                panic!("no land to place spawner {:?}", tool);
            };
            let x = (place % w) as i32;
            let y = (place / w) as i32;
            g.apply_tool(*tool, x as f32 + 0.5, y as f32 + 0.5, 1);
            let placed = (0..world_n()).find(|&i| g.relic[i] == *relic_kind);
            assert!(placed.is_some(), "{:?} did not place its spawner", tool);
            let placed = placed.unwrap();
            let px = placed % w;
            let py = placed / w;
            let before = g
                .creatures
                .iter()
                .filter(|c| c.hp > 0.0 && c.kind == *want_creature)
                .count();
            g.tick_count = 90;
            g.update_relics();
            let after = g
                .creatures
                .iter()
                .filter(|c| c.hp > 0.0 && c.kind == *want_creature)
                .count();
            assert!(after > before, "{:?} did not spawn {:?}", tool, want_creature);
            if let Some(t) = want_terrain {
                let mut changed = false;
                for dy in -3i32..=3 {
                    for dx in -3i32..=3 {
                        let nx = px as i32 + dx;
                        let ny = py as i32 + dy;
                        if nx >= 0 && ny >= 0 && (nx as usize) < w && (ny as usize) < world_h() {
                            let j = ny as usize * w + nx as usize;
                            if g.terrain[j] == *t
                                || (*t == Terrain::Snow && g.terrain[j] == Terrain::Permafrost)
                            {
                                changed = true;
                            }
                        }
                    }
                }
                assert!(changed, "{:?} did not change the ground to {:?}", tool, t);
            }
            assert_eq!(g.relic[placed], *relic_kind, "{:?} spawner vanished", tool);
            check_consistent(&g);
        }
        // Lil Pumpkin spawns small pumpkin creatures directly.
        let mut g = Game::new(950);
        let w = world_w();
        let place = (0..world_n())
            .find(|&i| g.terrain[i].is_walkable() && g.structure[i] == Structure::None)
            .expect("land for lil pumpkin");
        let before = g
            .creatures
            .iter()
            .filter(|c| c.hp > 0.0 && c.kind == CreatureKind::LilPumpkin)
            .count();
        g.apply_tool(
            Tool::LilPumpkin,
            (place % w) as f32 + 0.5,
            (place / w) as f32 + 0.5,
            3,
        );
        let after = g
            .creatures
            .iter()
            .filter(|c| c.hp > 0.0 && c.kind == CreatureKind::LilPumpkin)
            .count();
        assert!(after > before, "lil pumpkin power spawned nothing");
        check_consistent(&g);
    }

    #[test]
    fn all_world_templates_and_sliders_work() {
        let _guard = lock_test_world();
        for t in WorldTemplate::ALL {
            let mut opts = WorldOptions::default();
            opts.size = WorldSize::Tiny;
            opts.template = t;
            let terrain = generate_terrain(99, opts, 128, 128);
            let land = terrain.iter().filter(|x| x.is_walkable()).count();
            if t == WorldTemplate::Empty {
                assert_eq!(land, 0, "empty world must have no land");
            } else {
                assert!(land > 100, "template {:?} has no land: {}", t, land);
            }
        }
        let mut sl = WorldSliders::default_values();
        sl.adjust(0, 100);
        assert_eq!(sl.get(0), 100);
        sl.adjust(0, -500);
        assert_eq!(sl.get(0), 0);
        let mut opts = WorldOptions::default();
        opts.size = WorldSize::Tiny;
        opts.sliders.adjust(14, 100);
        let no_mount = generate_terrain(7, opts, 128, 128);
        assert!(no_mount.iter().all(|x| *x != Terrain::Mountain));
        let pix = Game::terrain_preview(123, WorldOptions::default(), 64, 40);
        assert_eq!(pix.len(), 64 * 40);
    }

    #[test]
    fn expanded_world_features_work() {
        let _guard = lock_test_world();
        // Catalog sizes.
        assert_eq!(TOOLS.len(), 199);
        assert_eq!(ALL_LAWS.len(), 50);
        assert_eq!(ALL_BIOMES.len(), 15);
        assert_eq!(ALL_LAYERS.len(), 12);
        // Size presets map to grid dimensions.
        assert_eq!(WorldSize::ALL.len(), 8);
        assert_eq!(WorldTemplate::ALL.len(), 16);
        assert_eq!(WorldSize::Tiny.dims(), (128, 128));
        assert_eq!(WorldSize::Small.dims(), (192, 192));
        assert_eq!(WorldSize::Standard.dims(), (256, 256));
        assert_eq!(WorldSize::Large.dims(), (320, 320));
        assert_eq!(WorldSize::Iceberg.dims(), (576, 576));
        assert_eq!(WorldSize::Small.label(), "SMALL");
        assert_eq!(LandLevel::High.label(), "HIGH");
        assert_eq!(WorldShape::Islands.label(), "ISLANDS");
        // Low-land island world on the default grid.
        let low = WorldOptions {
            size: WorldSize::Standard,
            land: LandLevel::Low,
            shape: WorldShape::Islands,
            ..WorldOptions::default()
        };
        let gs = Game::new_with(77, low);
        let small_land = gs.terrain.iter().filter(|t| t.is_walkable()).count();
        assert!(small_land > 500, "island world has almost no land: {}", small_land);
        // High-land continent world.
        let high = WorldOptions {
            size: WorldSize::Standard,
            land: LandLevel::High,
            shape: WorldShape::Continents,
            ..WorldOptions::default()
        };
        let mut g = Game::new_with(88, high);
        let big_land = g.terrain.iter().filter(|t| t.is_walkable()).count();
        assert!(
            big_land > small_land && big_land > 15000,
            "high-land world too empty: {} vs {}",
            big_land,
            small_land
        );
        // Favorites: creatures and items.
        let id = g
            .creatures
            .iter()
            .find(|c| c.hp > 0.0 && c.kind.is_person())
            .map(|c| c.id)
            .expect("a person");
        assert!(g.toggle_favorite(id));
        assert!(g.creature_by_id(id).map_or(false, |c| c.favorite));
        assert!(!g.toggle_favorite(id));
        assert!(g.toggle_fav_item(0));
        assert!(g.is_fav_item(0));
        assert!(!g.toggle_fav_item(0));
        // Layers can be selected.
        for layer in ALL_LAYERS {
            g.layer = layer;
            assert_eq!(g.layer, layer);
        }
        // A fishing boat sits on water near a city and sails without errors.
        if let Some((ci, city)) = g
            .cities
            .iter()
            .enumerate()
            .find(|(_, c)| c.alive)
            .map(|(i, c)| (i, c.clone()))
        {
            if let Some((wx, wy)) = g.find_water_near(city.cx, city.cy, 16) {
                let bid = g.boat_seq.wrapping_add(1);
                g.boat_seq = bid;
                g.boats.push(Boat {
                    id: bid,
                    kind: BoatKind::Fishing,
                    kingdom: city.kingdom,
                    city: ci,
                    x: wx,
                    y: wy,
                    tx: wx,
                    ty: wy,
                    timer: 0.0,
                    mission: 0,
                    target_city: -1,
                    path: Vec::new(),
                });
            }
        }
        // Run the simulation: meta knowledge, plots and boats update cleanly.
        g.laws.set(Law::MagicRites, true);
        for _ in 0..600 {
            g.tick(SIM_STEP);
            if g.tick_count % 150 == 0 {
                check_consistent(&g);
            }
        }
        check_consistent(&g);
        assert!(g.cultures.iter().any(|c| c.alive));
        assert!(g.tick_count > 500);
    }
    #[test]
    fn trait_brush_area_works() {
        let _guard = lock_test_world();
        let mut g = Game::new(555);
        let ids: Vec<u64> = g
            .creatures
            .iter()
            .filter(|c| c.hp > 0.0)
            .take(2)
            .map(|c| c.id)
            .collect();
        assert_eq!(ids.len(), 2);
        for i in 0..g.creatures.len() {
            if ids.contains(&g.creatures[i].id) {
                g.creatures[i].x = 1.5;
                g.creatures[i].y = 1.5;
                let mut m = g.creatures[i].traits;
                m.remove(TraitKind::Strong);
                g.set_traits(i, m);
            }
        }
        assert_eq!(
            g.toggle_trait_area(1.5, 1.5, 0.6, TraitKind::Strong),
            TraitResult::Added
        );
        for id in &ids {
            assert!(g.creature_by_id(*id).unwrap().traits.has(TraitKind::Strong));
        }
        assert_eq!(
            g.toggle_trait_area(1.5, 1.5, 0.6, TraitKind::Strong),
            TraitResult::Removed
        );
        for id in &ids {
            assert!(!g.creature_by_id(*id).unwrap().traits.has(TraitKind::Strong));
        }
        assert_eq!(
            g.toggle_trait_area(-50.0, -50.0, 0.6, TraitKind::Strong),
            TraitResult::NotFound
        );
    }

    #[test]
    fn new_world_features_work() {
        let _guard = lock_test_world();
        let mut g = Game::new(555);
        // Weather cycles and changes without errors.
        assert!(matches!(g.weather, Weather::Clear));
        g.weather = Weather::Storm;
        g.weather_timer = 0.01;
        g.weather = Weather::Storm;
        g.tick(SIM_STEP);
        for _ in 0..200 {
            g.tick(SIM_STEP);
        }
        assert!(g.weather_timer >= 0.0);
        // New trait: Storm Born heals in rain and storms.
        let id = g
            .creatures
            .iter()
            .find(|c| c.hp > 0.0 && c.kind.is_person())
            .map(|c| c.id)
            .expect("person");
        let idx = g.creatures.iter().position(|c| c.id == id).unwrap();
        let mut m = TraitMask::EMPTY;
        m.insert(TraitKind::StormBorn);
        g.set_traits(idx, m);
        g.creatures[idx].hp = 5.0;
        g.weather = Weather::Storm;
        g.weather_timer = 100.0;
        g.creatures[idx].hunger = 100.0;
        for _ in 0..20 {
            g.tick(SIM_STEP);
        }
        if let Some(cr) = g.creature_by_id(id) {
            assert!(cr.hp > 0.0);
        }
        // Building damage: fire damages a house, then it becomes a ruin.
        let mut house = None;
        for i in 0..world_n() {
            if matches!(g.structure[i], Structure::House) && g.terrain[i].is_walkable() {
                house = Some(i);
                break;
            }
        }
        if let Some(hi) = house {
            g.fire[hi] = 50;
            for _ in 0..80 {
                g.tick(SIM_STEP);
            }
            assert_eq!(g.structure[hi], Structure::Ruin);
        }
        // Buildings under repair lose damage over time.
        let mut damaged = None;
        for i in 0..world_n() {
            if matches!(g.structure[i], Structure::House) && g.city_grid[i] > 0 {
                g.damage[i] = 2;
                damaged = Some(i);
                break;
            }
        }
        if let Some(di) = damaged {
            for _ in 0..220 {
                g.tick(SIM_STEP);
            }
            assert!(g.damage[di] <= 2);
        }
        // Bandit camp: raids a nearby city and can be cleared by an army.
        let (ci, city) = g
            .cities
            .iter()
            .enumerate()
            .find(|(_, c)| c.alive && c.pop >= 5)
            .map(|(i, c)| (i, c.clone()))
            .expect("a city");
        g.bandit_seq += 1;
        let bid = g.bandit_seq;
        g.bandits.push(BanditCamp {
            id: bid,
            x: city.cx as f32 + 2.5,
            y: city.cy as f32 + 0.5,
            members: 6,
            hp: 26.0,
            timer: 0.05,
        });
        let gold_before = g.cities[ci].gold;
        for _ in 0..10 {
            g.tick(SIM_STEP);
        }
        assert!(g.cities[ci].gold <= gold_before);
        let k = g.cities[ci].kingdom;
        if k != 0 && g.kingdom_alive(k) {
            g.army_seq += 1;
            let aid = g.army_seq;
            g.armies.push(Army {
                id: aid,
                kingdom: k,
                city: ci,
                target_city: -1,
                target_kingdom: k,
                x: city.cx as f32 + 2.5,
                y: city.cy as f32 + 0.5,
                tx: city.cx as f32 + 2.5,
                ty: city.cy as f32 + 0.5,
                soldiers: 12,
                loss: 0.0,
                timer: 0.0,
                phase: 1,
                name: String::from("TEST ARMY"),
                captain: 0,
                banner: 0,
            });
            for _ in 0..120 {
                g.tick(SIM_STEP);
            }
            let _ = bid;
        }
        check_consistent(&g);
    }
    #[test]
    fn comfort_features_work() {
        let _guard = lock_test_world();
        let mut g = Game::new(555);
        // Rename a creature, a city and a kingdom.
        let (cid, old_name) = g
            .creatures
            .iter()
            .find(|c| c.kind.is_person() && !c.name.is_empty())
            .map(|c| (c.id, c.name.clone()))
            .expect("person");
        assert!(g.rename_creature(cid, "sir test"));
        assert_eq!(g.creature_by_id(cid).unwrap().name, "SIR TEST");
        assert!(!g.rename_creature(cid, "   "));
        assert_eq!(g.creature_by_id(cid).unwrap().name, "SIR TEST");
        assert_ne!(old_name, "SIR TEST");
        let ci = g.cities.iter().position(|c| c.alive).unwrap();
        assert!(g.rename_city(ci, "new town"));
        assert_eq!(g.cities[ci].name, "NEW TOWN");
        assert!(!g.rename_city(ci, ""));
        let kid = g.cities[ci].kingdom;
        assert!(g.rename_kingdom(kid, "big realm!@#"));
        assert_eq!(g.kingdoms[kid as usize].name, "BIG REALM");
        // Preview has the requested size and real colors.
        let pix = Game::terrain_preview(123, WorldOptions::default(), 176, 110);
        assert_eq!(pix.len(), 176 * 110);
        assert!(pix.iter().all(|p| *p != 0));
        assert!(pix.iter().any(|p| *p != pix[0]));
        // History samples and thought bubbles appear as the world runs.
        let before = g.samples.len();
        let mut saw_thought = !g.thoughts.is_empty();
        for _ in 0..500 {
            g.tick(SIM_STEP);
            if !g.thoughts.is_empty() {
                saw_thought = true;
            }
        }
        assert!(saw_thought, "people should speak or think now and then");
        assert!(g.samples.len() > before, "history should record samples");
        assert!(g.samples.len() <= MAX_SAMPLES);
        // Old thoughts vanish on their own.
        for t in &mut g.thoughts {
            t.ttl = 0.01;
        }
        g.thought_timer = 100.0;
        for _ in 0..4 {
            g.tick(SIM_STEP);
        }
        assert!(g.thoughts.is_empty());
        check_consistent(&g);
    }

    #[test]
    fn trees_grow_spread_burn_and_get_chopped() {
        let _guard = lock_test_world();
        let mut g = Game::new(777);
        assert!(g.trees.iter().any(|t| *t != 0), "world should start with trees");
        // Find open grass tiles away from buildings for a small test plot.
        let mut plot = None;
        'outer: for y in 12..world_h() - 12 {
            for x in 12..world_w() - 12 {
                let mut clear = true;
                for dy in -5i32..=5 {
                    for dx in -5i32..=5 {
                        let i = idx((x as i32 + dx) as usize, (y as i32 + dy) as usize);
                        if g.structure[i] != Structure::None
                            || g.city_grid[i] != 0
                            || g.owner[i] != 0
                            || g.terrain[i] != Terrain::Grass
                            || g.fire[i] > 0
                            || g.lava_ttl[i] > 0
                        {
                            clear = false;
                            break;
                        }
                    }
                    if !clear {
                        break;
                    }
                }
                if clear {
                    plot = Some((x, y));
                    break 'outer;
                }
            }
        }
        let (px, py) = plot.expect("open grass plot");
        for dy in -5i32..=5 {
            for dx in -5i32..=5 {
                let i = idx((px as i32 + dx) as usize, (py as i32 + dy) as usize);
                g.trees[i] = 0;
                g.tree_grow[i] = 0;
            }
        }
        // 1. A sapling grows into a young tree, then a full tree.
        let si = idx(px, py);
        g.trees[si] = 1;
        g.tree_grow[si] = 0;
        for _ in 0..12 {
            g.update_trees(1.0);
        }
        assert!(g.trees[si] != 0 && (g.trees[si] >> 6) >= 1, "sapling should grow");
        for _ in 0..12 {
            g.update_trees(1.0);
        }
        assert_eq!(g.trees[si] >> 6, 2, "tree should become full grown");
        // 2. A full tree drops seeds onto nearby open ground.
        let mut spread = false;
        let mut lr = TreeRng::new(0xABC ^ g.seed);
        for _ in 0..200 {
            if g.try_spread_seed_with(si, &mut lr) {
                spread = true;
                break;
            }
        }
        assert!(spread, "full tree should spread a seed");
        // 3. Fire burns a tree to ash.
        let fi = idx(px + 3, py + 2);
        g.set_terrain_raw(fi, Terrain::Forest);
        g.trees[fi] = 1 | (2 << 6);
        g.tree_grow[fi] = 255;
        assert!(g.flammable(fi));
        assert!(g.ignite(fi));
        assert!(g.fire[fi] > 0);
        let mut burned = false;
        for _ in 0..80 {
            g.tick(SIM_STEP);
            if (g.trees[fi] & 0x3F) == TREE_DEAD && g.terrain[fi] == Terrain::Ash {
                burned = true;
                break;
            }
        }
        assert!(burned, "fire should kill the tree, leave a dead tree and make ash");
        assert!(!g.flammable(fi), "dead trees do not burn again");
        // Crystal trees do not burn.
        let cfi = idx(px - 3, py + 2);
        g.set_terrain_raw(cfi, Terrain::Crystal);
        g.trees[cfi] = 9 | (2 << 6);
        g.tree_grow[cfi] = 255;
        assert!(!g.flammable(cfi), "crystal trees must not burn");
        // The axe also chops dead trees.
        g.apply_tool(Tool::Axe, px as f32 + 2.5, py as f32 + 1.5, 2);
        assert_eq!(g.trees[fi], 0, "axe should clear the dead tree");
        // 4. The axe fells trees in its radius.
        let ai = idx(px - 3, py - 2);
        g.set_terrain_raw(ai, Terrain::Forest);
        g.trees[ai] = 1 | (2 << 6);
        g.tree_grow[ai] = 255;
        g.apply_tool(Tool::Axe, px as f32 - 2.5, py as f32 - 1.5, 3);
        assert_eq!(g.trees[ai], 0, "axe should fell the tree");
        // 5. Cities cannot chop celestial trees.
        let ci = g
            .cities
            .iter()
            .position(|c| c.alive && c.pop >= 3)
            .expect("living city");
        let (cx, cy) = (g.cities[ci].cx, g.cities[ci].cy);
        let rad = 3 + g.cities[ci].level as i32 * 2;
        let mut spot = None;
        for dy in -rad..=rad {
            for dx in -rad..=rad {
                let x = cx as i32 + dx;
                let y = cy as i32 + dy;
                if !in_bounds(x, y) {
                    continue;
                }
                let i = idx(x as usize, y as usize);
                if g.city_grid[i] == (ci + 1) as u16 && g.structure[i] == Structure::None {
                    spot = Some(i);
                    break;
                }
            }
            if spot.is_some() {
                break;
            }
        }
        let ci_tile = spot.expect("free city tile");
        // Clear all trees in this city's land so only the test tree is left.
        for i in 0..world_n() {
            if g.city_grid[i] == (ci + 1) as u16 {
                g.trees[i] = 0;
                g.tree_grow[i] = 0;
            }
        }
        g.set_terrain_raw(ci_tile, Terrain::Forest);
        g.trees[ci_tile] = 13 | (2 << 6);
        g.tree_grow[ci_tile] = 255;
        let before_wood = g.cities[ci].wood;
        for k in 0..80u64 {
            g.tick_count = g.tick_count.wrapping_add(k + 1);
            g.update_woodcutters(0.5);
        }
        assert_eq!(g.trees[ci_tile], 13 | (2 << 6), "celestial tree must stay");
        assert_eq!(g.tree_grow[ci_tile], 255, "celestial tree must not shake");
        assert_eq!(g.cities[ci].wood, before_wood);
        // 6. A normal tree shakes first, then falls and gives 5 wood.
        g.trees[ci_tile] = 1 | (2 << 6);
        g.tree_grow[ci_tile] = 255;
        let mut saw_shake = false;
        for k in 0..600u64 {
            g.tick_count = g.tick_count.wrapping_add(k + 1);
            g.update_woodcutters(0.5);
            if g.trees[ci_tile] != 0 && g.tree_grow[ci_tile] < 255 {
                saw_shake = true;
                break;
            }
        }
        assert!(saw_shake, "tree should shake before it falls");
        assert_ne!(g.trees[ci_tile], 0, "tree must still stand while shaking");
        assert_eq!(g.cities[ci].wood, before_wood, "wood comes when the tree falls");
        for k in 0..12u64 {
            g.tick_count = g.tick_count.wrapping_add(k + 1);
            g.update_woodcutters(0.5);
            if g.trees[ci_tile] == 0 {
                break;
            }
        }
        assert_eq!(g.trees[ci_tile], 0, "shaking tree should fall");
        assert_eq!(g.cities[ci].wood, before_wood + 5.0, "a chopped tree gives 5 wood");
        // 7. Biome tools and Fertilize plant trees.
        for dy in -5i32..=5 {
            for dx in -5i32..=5 {
                let i = idx((px as i32 + dx) as usize, (py as i32 + dy) as usize);
                g.set_terrain_raw(i, Terrain::Grass);
            }
        }
        g.apply_tool(Tool::Jungle, px as f32 + 0.5, py as f32 + 0.5, 4);
        let jungle_trees = (0..world_n())
            .filter(|&i| g.terrain[i] == Terrain::Jungle && (g.trees[i] & 0x3F) == 3)
            .count();
        assert!(jungle_trees > 0, "jungle tool should plant jungle trees");
        g.apply_tool(Tool::Maple, px as f32 + 0.5, py as f32 + 0.5, 4);
        let maple_trees = (0..world_n())
            .filter(|&i| g.terrain[i] == Terrain::Maple && (g.trees[i] & 0x3F) == 5)
            .count();
        assert!(maple_trees > 0, "maple tool should plant maple trees");
        g.apply_tool(Tool::Grass, px as f32 + 0.5, py as f32 + 0.5, 5);
        g.apply_tool(Tool::Fertilize, px as f32 + 0.5, py as f32 + 0.5, 5);
        let fert_trees = (0..world_n())
            .filter(|&i| {
                let x = (i % world_w()) as i32;
                let y = (i / world_w()) as i32;
                (x - px as i32).abs() <= 5 && (y - py as i32).abs() <= 5 && g.trees[i] != 0
            })
            .count();
        assert!(fert_trees > 0, "fertilize should plant trees");
        // Fertilize grows the tree that matches the biome.
        let biome_trees = [
            (Terrain::Forest, 1u8, "oak"),
            (Terrain::Hills, 2, "pine"),
            (Terrain::Permafrost, 2, "permafrost pine"),
            (Terrain::Savanna, 8, "acacia"),
            (Terrain::Corrupted, 10, "corrupted tree"),
            (Terrain::Celestial, 13, "celestial tree"),
            (Terrain::Lemon, 7, "lemon tree"),
            (Terrain::Maple, 5, "maple tree"),
            (Terrain::Crystal, 9, "crystal tree"),
            (Terrain::Birch, 6, "birch tree"),
            (Terrain::ArcaneDesert, 14, "desert palm"),
            (Terrain::Flower, 17, "flower tree"),
            (Terrain::Garlic, 18, "garlic tree"),
            (Terrain::Rocklands, 19, "rocklands tree"),
            (Terrain::Enchanted, 20, "enchanted tree"),
            (Terrain::Infernal, 21, "infernal tree"),
            (Terrain::Clover, 23, "clover tree"),
            (Terrain::Paradox, 24, "paradox tree"),
            (Terrain::SingularitySwamp, 25, "singularity tree"),
        ];
        for (terrain, sp, name) in biome_trees {
            for dy in -5i32..=5 {
                for dx in -5i32..=5 {
                    let i = idx((px as i32 + dx) as usize, (py as i32 + dy) as usize);
                    g.set_terrain_raw(i, terrain);
                }
            }
            g.apply_tool(Tool::Fertilize, px as f32 + 0.5, py as f32 + 0.5, 5);
            let grown = (0..world_n())
                .filter(|&i| {
                    g.terrain[i] == terrain
                        && g.trees[i] != 0
                        && (g.trees[i] & 0x3F) == sp
                })
                .count();
            assert!(grown > 0, "fertilize should plant {} here", name);
        }
        // Fertilize on sand keeps sand and plants palm or cactus.
        for dy in -5i32..=5 {
            for dx in -5i32..=5 {
                let i = idx((px as i32 + dx) as usize, (py as i32 + dy) as usize);
                g.set_terrain_raw(i, Terrain::Sand);
            }
        }
        g.apply_tool(Tool::Fertilize, px as f32 + 0.5, py as f32 + 0.5, 5);
        let sand_trees = (0..world_n())
            .filter(|&i| {
                let x = (i % world_w()) as i32;
                let y = (i / world_w()) as i32;
                (x - px as i32).abs() <= 5
                    && (y - py as i32).abs() <= 5
                    && g.terrain[i] == Terrain::Sand
                    && matches!(g.trees[i] & 0x3F, 14 | 15)
            })
            .count();
        assert!(sand_trees > 0, "fertilize should plant palm or cactus on sand");
        // Fertilize on grass keeps grass and plants oak.
        for dy in -5i32..=5 {
            for dx in -5i32..=5 {
                let i = idx((px as i32 + dx) as usize, (py as i32 + dy) as usize);
                g.set_terrain_raw(i, Terrain::Grass);
            }
        }
        g.apply_tool(Tool::Fertilize, px as f32 + 0.5, py as f32 + 0.5, 5);
        let grass_oak = (0..world_n())
            .filter(|&i| {
                let x = (i % world_w()) as i32;
                let y = (i / world_w()) as i32;
                (x - px as i32).abs() <= 5
                    && (y - py as i32).abs() <= 5
                    && g.terrain[i] == Terrain::Grass
                    && (g.trees[i] & 0x3F) == 1
            })
            .count();
        assert!(grass_oak > 0, "fertilize should keep grass and plant oak");
        // 8. Tile info shows the tree species and stage.
        let ti = idx(px, py);
        g.set_terrain_raw(ti, Terrain::Forest);
        g.trees[ti] = 1 | (2 << 6);
        g.tree_grow[ti] = 255;
        assert!(
            g.tile_info(px, py).contains("OAK TREE"),
            "tile info should show the tree"
        );
        g.trees[ti] = 5;
        g.tree_grow[ti] = 0;
        assert!(
            g.tile_info(px, py).contains("MAPLE SAPLING"),
            "tile info should show the stage"
        );
        // 9. Roots Without Borders lets seeds cross into other land.
        for dy in -3i32..=3 {
            for dx in -3i32..=3 {
                let i = idx((px as i32 + dx) as usize, (py as i32 + dy) as usize);
                g.set_terrain_raw(i, Terrain::Sand);
            }
        }
        g.set_terrain_raw(ti, Terrain::Grass);
        g.trees[ti] = 1 | (2 << 6);
        g.tree_grow[ti] = 255;
        g.laws.set(Law::RootsWithoutBorders, false);
        let mut lr2 = TreeRng::new(0x1234 ^ g.seed);
        let mut dry = 0;
        for _ in 0..300 {
            if g.try_spread_seed_with(ti, &mut lr2) {
                dry += 1;
            }
        }
        assert_eq!(dry, 0, "seeds should not cross to sand without the law");
        g.laws.set(Law::RootsWithoutBorders, true);
        let mut crossed = false;
        for _ in 0..300 {
            if g.try_spread_seed_with(ti, &mut lr2) {
                crossed = true;
                break;
            }
        }
        assert!(crossed, "roots without borders should let seeds cross");
        let crossed_tree = (-3i32..=3).any(|dy| {
            (-3i32..=3).any(|dx| {
                let i = idx((px as i32 + dx) as usize, (py as i32 + dy) as usize);
                i != ti && g.trees[i] != 0 && (g.trees[i] & 0x3F) == 1
            })
        });
        assert!(crossed_tree, "oak should grow on sand across the border");
        // 10. Random Seeds law drops new saplings on open land.
        g.laws.set(Law::RootsWithoutBorders, false);
        g.trees.fill(0);
        g.tree_grow.fill(0);
        g.laws.set(Law::RandomSeeds, true);
        for _ in 0..10 {
            g.tick_count = g.tick_count.wrapping_add(1);
            g.update_trees(1.0);
        }
        assert!(
            g.trees.iter().any(|t| *t != 0),
            "random seeds should plant new trees"
        );
        g.laws.set(Law::RandomSeeds, false);
        // 11. Trees Growth law stops growth, Fast Trees Growth speeds it up.
        let ti = idx(px, py);
        g.set_terrain_raw(ti, Terrain::Grass);
        g.trees[ti] = 1;
        g.tree_grow[ti] = 0;
        g.laws.set(Law::TreesGrowth, false);
        for _ in 0..20 {
            g.update_trees(1.0);
        }
        assert_eq!(g.trees[ti], 1, "trees should not grow while Trees Growth is off");
        g.laws.set(Law::TreesGrowth, true);
        g.laws.set(Law::FastTrees, true);
        g.update_trees(1.0);
        g.update_trees(1.0);
        assert!((g.trees[ti] >> 6) >= 1, "fast trees should grow quickly");
        g.laws.set(Law::FastTrees, false);
        // 12. Entanglewood slows creatures near trees.
        g.set_terrain_raw(ti, Terrain::Forest);
        g.trees[ti] = 1 | (2 << 6);
        g.tree_grow[ti] = 255;
        g.laws.set(Law::Entanglewood, true);
        assert!(g.tree_slow(px as f32 + 0.5, py as f32 + 0.5) < 0.9);
        g.laws.set(Law::Entanglewood, false);
        assert_eq!(g.tree_slow(px as f32 + 0.5, py as f32 + 0.5), 1.0);
        // 13. Ages: drought and frost kill trees, but some species are immune.
        let mut age_world = Game::new(777);
        age_world.laws.set(Law::RootsWithoutBorders, false);
        let dead_before = age_world
            .trees
            .iter()
            .filter(|t| (**t & 0x3F) == TREE_DEAD)
            .count();
        age_world.set_age(Age::Sun);
        age_world.tick_count = 149;
        age_world.tick(SIM_STEP);
        let dead_after = age_world
            .trees
            .iter()
            .filter(|t| (**t & 0x3F) == TREE_DEAD)
            .count();
        assert!(dead_after > dead_before, "Age of Sun should kill trees");
        age_world.set_age(Age::Ice);
        let dead_before = dead_after;
        age_world.tick_count = 299;
        age_world.tick(SIM_STEP);
        let dead_after = age_world
            .trees
            .iter()
            .filter(|t| (**t & 0x3F) == TREE_DEAD)
            .count();
        assert!(dead_after > dead_before, "Age of Ice should kill trees");
        // 14. Living Plants turns trees into units and spares celestial trees.
        for dy in -4i32..=4 {
            for dx in -4i32..=4 {
                let i = idx((px as i32 + dx) as usize, (py as i32 + dy) as usize);
                g.set_terrain_raw(i, Terrain::Forest);
                g.trees[i] = 5 | (2 << 6);
                g.tree_grow[i] = 255;
            }
        }
        let cel = idx(px + 4, py + 4);
        g.trees[cel] = 13 | (2 << 6);
        let plants_before = g
            .creatures
            .iter()
            .filter(|c| c.kind == CreatureKind::LivingPlant)
            .count();
        g.apply_tool(Tool::LivingPlants, px as f32 + 0.5, py as f32 + 0.5, 5);
        let plants_after = g
            .creatures
            .iter()
            .filter(|c| c.kind == CreatureKind::LivingPlant)
            .count();
        assert!(plants_after > plants_before, "Living Plants should wake trees");
        assert!(g.trees.iter().any(|t| *t == 0), "woken trees should be gone");
        // 15. Sponge clears burnt ground and ruins. Life Eraser removes trees.
        let sp = idx(px + 2, py - 2);
        g.set_terrain_raw(sp, Terrain::Ash);
        g.structure[sp] = Structure::Ruin;
        g.fire[sp] = 20;
        g.apply_tool(Tool::Sponge, px as f32 + 2.5, py as f32 - 1.5, 2);
        assert_eq!(g.terrain[sp], Terrain::Grass, "sponge should clear ash");
        assert_eq!(g.structure[sp], Structure::None, "sponge should clear ruins");
        assert_eq!(g.fire[sp], 0, "sponge should stop fires");
        g.set_terrain_raw(sp, Terrain::Forest);
        g.trees[sp] = 1 | (2 << 6);
        g.apply_tool(Tool::LifeEraser, px as f32 + 2.5, py as f32 - 1.5, 2);
        assert_eq!(g.trees[sp], 0, "life eraser should remove trees");
        g.set_terrain_raw(sp, Terrain::Forest);
        g.trees[sp] = TREE_DEAD | (2 << 6);
        g.tree_grow[sp] = 255;
        g.apply_tool(Tool::Sponge, px as f32 + 2.5, py as f32 - 1.5, 2);
        assert_eq!(g.trees[sp], 0, "sponge should clear dead trees");
        // Grass tool plants oak trees on the new grass.
        for dy in -5i32..=5 {
            for dx in -5i32..=5 {
                let i = idx((px as i32 + dx) as usize, (py as i32 + dy) as usize);
                g.set_terrain_raw(i, Terrain::Forest);
            }
        }
        g.apply_tool(Tool::Grass, px as f32 + 0.5, py as f32 + 0.5, 5);
        let grass_tool_oak = (0..world_n())
            .filter(|&i| {
                let x = (i % world_w()) as i32;
                let y = (i / world_w()) as i32;
                (x - px as i32).abs() <= 5
                    && (y - py as i32).abs() <= 5
                    && g.terrain[i] == Terrain::Grass
                    && (g.trees[i] & 0x3F) == 1
            })
            .count();
        assert!(grass_tool_oak > 0, "grass tool should plant oak trees");
        // Life Finds a Way (Conway) plants trees when it makes Forest.
        for dy in -4i32..=4 {
            for dx in -4i32..=4 {
                let i = idx((px as i32 + dx) as usize, (py as i32 + dy) as usize);
                g.set_terrain_raw(i, Terrain::Grass);
            }
        }
        let b00 = idx(px, py);
        let b10 = idx(px + 1, py);
        let b01 = idx(px, py + 1);
        g.set_terrain_raw(b00, Terrain::Forest);
        g.set_terrain_raw(b10, Terrain::Forest);
        g.set_terrain_raw(b01, Terrain::Forest);
        g.apply_tool(Tool::Conway, px as f32 + 0.5, py as f32 + 0.5, 3);
        let born = idx(px + 1, py + 1);
        assert_eq!(g.terrain[born], Terrain::Forest, "Conway should grow new forest");
        assert!(
            (g.trees[born] & 0x3F) == 1,
            "new forest from Life Finds a Way should have oak trees"
        );
        // 16. Small and large Celestial trees grow on Celestial land.
        for dy in -5i32..=5 {
            for dx in -5i32..=5 {
                let i = idx((px as i32 + dx) as usize, (py as i32 + dy) as usize);
                g.set_terrain_raw(i, Terrain::Grass);
            }
        }
        g.apply_tool(Tool::Celestial, px as f32 + 0.5, py as f32 + 0.5, 5);
        let small_cel = (0..world_n())
            .filter(|&i| g.terrain[i] == Terrain::Celestial && (g.trees[i] & 0x3F) == 13)
            .count();
        let big_cel = (0..world_n())
            .filter(|&i| {
                g.terrain[i] == Terrain::Celestial
                    && (g.trees[i] & 0x3F) == TREE_CELESTIAL_BIG
            })
            .count();
        assert!(small_cel > 0, "celestial land should grow small celestial trees");
        assert!(big_cel > 0, "celestial land should grow large celestial trees");
        // 17. Tree yields: big celestial 100 wood and 3 food, crystal gold,
        // palm coconut grants Shield to nearby townsfolk.
        assert_eq!(tree_yield(TREE_CELESTIAL_BIG), (100.0, 3.0, 0.0, 0.0));
        assert_eq!(tree_yield(13), (5.0, 1.0, 0.0, 0.0));
        assert_eq!(tree_yield(9).2, 2.0);
        assert_eq!(tree_yield(14).3, 8.0);
        g.set_terrain_raw(ci_tile, Terrain::Forest);
        g.trees[ci_tile] = TREE_CELESTIAL_BIG | (2 << 6);
        g.tree_grow[ci_tile] = 255;
        let wood_before = g.cities[ci].wood;
        let food_before = g.cities[ci].food;
        g.apply_tool(
            Tool::Axe,
            (ci_tile % world_w()) as f32 + 0.5,
            (ci_tile / world_w()) as f32 + 0.5,
            1,
        );
        assert_eq!(g.trees[ci_tile], 0);
        assert_eq!(g.cities[ci].wood, (wood_before + 100.0).min(120.0));
        assert_eq!(g.cities[ci].food, (food_before + 3.0).min(40.0));
        g.set_terrain_raw(ci_tile, Terrain::Forest);
        g.trees[ci_tile] = 9 | (2 << 6);
        g.tree_grow[ci_tile] = 255;
        let gold_before = g.cities[ci].gold;
        g.apply_tool(
            Tool::Axe,
            (ci_tile % world_w()) as f32 + 0.5,
            (ci_tile / world_w()) as f32 + 0.5,
            1,
        );
        assert_eq!(g.cities[ci].gold, (gold_before + 2.0).min(300.0));
        g.set_terrain_raw(ci_tile, Terrain::Forest);
        g.trees[ci_tile] = 14 | (2 << 6);
        g.tree_grow[ci_tile] = 255;
        let cpos = (
            (ci_tile % world_w()) as f32 + 0.5,
            (ci_tile / world_w()) as f32 + 0.5,
        );
        let near = g.creatures.iter().position(|c| c.hp > 0.0 && c.city == ci);
        if let Some(ci_creature) = near {
            g.creatures[ci_creature].x = cpos.0;
            g.creatures[ci_creature].y = cpos.1;
            g.creatures[ci_creature].blessed = 0.0;
        }
        g.apply_tool(Tool::Axe, cpos.0, cpos.1, 1);
        assert!(g.trees[ci_tile] == 0);
        if let Some(ci_creature) = near {
            assert!(
                g.creatures[ci_creature].blessed >= 8.0,
                "coconut should grant Shield"
            );
        }
        // 18. Singularity trees shrink by stage when killed, then vanish.
        g.set_terrain_raw(sp, Terrain::SingularitySwamp);
        g.trees[sp] = 25 | (2 << 6);
        g.tree_grow[sp] = 255;
        g.fire[sp] = 1;
        g.update_fire();
        assert_eq!(g.trees[sp] & 0x3F, 25, "singularity tree should survive fire");
        assert_eq!(g.trees[sp] >> 6, 1, "full singularity tree should shrink to young");
        assert_eq!(
            g.terrain[sp],
            Terrain::SingularitySwamp,
            "shrunk singularity tree keeps its swamp"
        );
        g.fire[sp] = 1;
        g.update_fire();
        assert_eq!(g.trees[sp] >> 6, 0, "young singularity tree should shrink to sapling");
        g.fire[sp] = 1;
        g.update_fire();
        assert_eq!(g.trees[sp], 0, "sapling singularity tree should vanish");
        // Beach palm is not drought immune, but Arcane Desert palm is.
        g.set_terrain_raw(sp, Terrain::Sand);
        g.trees[sp] = 14 | (2 << 6);
        assert!(!g.tree_immune_drought(sp), "beach palm should not resist drought");
        g.set_terrain_raw(sp, Terrain::ArcaneDesert);
        assert!(g.tree_immune_drought(sp), "Arcane Desert palm resists drought");
        g.trees[sp] = 0;
        // 19. Clouds of Life draw a visible cloud and spawn animals.
        g.laws.set(Law::CloudsOfLife, true);
        g.particles.clear();
        let animals_before = g.creatures.len();
        let mut saw_cloud = false;
        for _ in 0..30 {
            g.tick_count = 90;
            g.update_extra_laws(0.5);
            if g.particles
                .iter()
                .any(|p| p.color == 0xDDF6E2 || p.color == 0xC4ECCD)
            {
                saw_cloud = true;
                break;
            }
        }
        assert!(saw_cloud, "Clouds of Life should show a pale cloud");
        assert!(
            g.creatures.len() > animals_before,
            "Clouds of Life should spawn animals"
        );
        assert!(g.clouds.iter().any(|cl| cl.kind == CloudKind::Life), "Clouds of Life should place a moving cloud");
        // Drive clouds from left to right.
        let cloud = g
            .particles
            .iter()
            .find(|p| p.color == 0xDDF6E2 || p.color == 0xC4ECCD)
            .cloned()
            .expect("a cloud particle");
        assert!(cloud.vx > 0.0, "cloud should drift to the right");
        let x0 = cloud.x;
        let vx = cloud.vx;
        g.particles.clear();
        g.particles.push(cloud);
        g.update_particles(0.5);
        assert!(
            g.particles[0].x > x0 && (g.particles[0].x - x0 - vx * 0.5).abs() < 0.001,
            "cloud should move right by vx * dt"
        );
        // The Cloud of Life power also sends puffs to the right.
        g.particles.clear();
        let (px, py) = first_city(&g);
        g.apply_tool(Tool::CloudOfLife, px as f32 + 0.5, py as f32 + 0.5, 3);
        let puffs: Vec<_> = g
            .particles
            .iter()
            .filter(|p| p.color == 0xDDF6E2 || p.color == 0xC4ECCD)
            .collect();
        assert!(!puffs.is_empty(), "Cloud of Life should draw cloud puffs");
        assert!(puffs.iter().all(|p| p.vx > 0.0), "all cloud puffs move right");
        // Every other cloud power draws a rightward cloud body too.
        let clouds = [
            Tool::RainCloud,
            Tool::ThunderCloud,
            Tool::HellCloud,
            Tool::AcidCloud,
            Tool::LavaCloud,
            Tool::SnowCloud,
            Tool::MagicCloud,
            Tool::AshCloud,
            Tool::RageCloud,
        ];
        for tool in clouds {
            g.particles.clear();
            let clouds_before = g.clouds.len();
            g.apply_tool(tool, px as f32 + 0.5, py as f32 + 0.5, 3);
            assert!(
                g.clouds.len() > clouds_before,
                "{:?} should place a moving map cloud",
                tool
            );
            let cl = g.clouds.last().unwrap();
            assert!(cl.r >= 6.0, "{:?} cloud should be big", tool);
            assert!(cl.vx > 0.0, "{:?} cloud should move right", tool);
            let tops: Vec<_> = g.particles.iter().filter(|p| p.w >= 1.4).collect();
            assert!(!tops.is_empty(), "{:?} should draw a cloud body", tool);
            assert!(
                tops.iter().all(|p| p.vx > 0.5),
                "{:?} cloud body must drift to the right",
                tool
            );
            if tool != Tool::ThunderCloud {
                let falling: Vec<_> = g.particles.iter().filter(|p| p.w < 1.0).collect();
                assert!(
                    falling.iter().all(|p| p.vx > 0.0),
                    "{:?} rain or ash must also drift to the right",
                    tool
                );
            }
        }
        check_consistent(&g);
    }

    #[test]
    fn core_civ_armies_and_rites_work() {
        let _guard = lock_test_world();
        let mut g = Game::new(909);
        let k = g
            .kingdoms
            .iter()
            .skip(1)
            .find(|kd| kd.alive)
            .map(|kd| kd.id)
            .expect("a kingdom");
        let ci = g
            .cities
            .iter()
            .position(|c| c.alive && c.kingdom == k && c.pop >= 5)
            .expect("a city");
        let others: Vec<u16> = g
            .kingdoms
            .iter()
            .skip(1)
            .filter(|kd| kd.alive && kd.id != k)
            .map(|kd| kd.id)
            .collect();
        let mut enemy = None;
        for other in others {
            g.start_war(k, other);
            if g.spawn_army_from(ci) {
                enemy = Some(other);
                break;
            }
        }
        let enemy = enemy.expect("an army should march on a reachable enemy");
        let army = g
            .armies
            .iter()
            .rev()
            .find(|a| a.kingdom == k)
            .cloned()
            .expect("an army");
        assert!(!army.name.is_empty(), "army needs a name");
        assert!(army.banner < 6, "army needs a banner emblem");
        assert!(army.captain != 0, "army needs a captain");
        assert!(
            g.creatures
                .iter()
                .any(|c| c.id == army.captain && c.hp > 0.0),
            "captain must be a living creature"
        );
        let actor = g.kingdoms[k as usize].king;
        g.laws.set(Law::MagicRites, true);
        g.laws.set(Law::Rebellions, true);
        let rites = [
            PlotKind::RiteMercy,
            PlotKind::RiteShield,
            PlotKind::RiteAscend,
            PlotKind::RiteEntangle,
            PlotKind::RiteQuake,
            PlotKind::RiteStars,
            PlotKind::RiteStorm,
            PlotKind::RiteDemons,
            PlotKind::RitePlants,
            PlotKind::RiteSkeletons,
            PlotKind::RiteLies,
            PlotKind::RiteWrath,
            PlotKind::RiteSummon,
            PlotKind::RiteFracturedMinds,
            PlotKind::RiteTempest,
            PlotKind::RiteInfernalWrath,
            PlotKind::RiteInfiniteEdges,
            PlotKind::RiteAbyss,
            PlotKind::RiteHarvest,
            PlotKind::RiteUndead,
            PlotKind::RiteEternalBrew,
        ];
        let logs_before = g.log.len();
        for (i, kind) in rites.iter().enumerate() {
            g.finish_plot(Plot {
                id: i as u16 + 1,
                kind: *kind,
                kingdom: k,
                actor,
                target: enemy,
                city: usize::MAX,
                progress: 0.0,
                need: 1.0,
                text: String::new(),
            });
            g.cleanup_world();
            check_consistent(&g);
        }
        assert!(g.log.len() > logs_before, "rites should write world history");
    }

    #[test]
    fn building_tiers_sites_tents_and_abandoned_work() {
        let _guard = lock_test_world();
        let mut g = Game::new(1313);
        // Every structure tag round-trips.
        for tag in 0..=27u8 {
            let s = Structure::from_tag(tag).expect("structure tag");
            assert_eq!(s.tag(), tag);
        }
        let ci = g.cities.iter().position(|c| c.alive).expect("a city");
        let k = g.cities[ci].kingdom;
        let owned: Vec<usize> = (0..world_n())
            .filter(|&i| {
                g.city_grid[i] == (ci + 1) as u16
                    && g.structure[i] == Structure::None
                    && g.terrain[i].is_buildable()
                    && i != idx(g.cities[ci].cx, g.cities[ci].cy)
            })
            .collect();
        assert!(!owned.is_empty(), "city needs free tiles");
        g.cities[ci].level = 4;
        g.cities[ci].pop = 60;
        g.cities[ci].gold = 50.0;
        g.cities[ci].wood = 50.0;
        // Construction site finishes into the target building.
        let a = owned[0];
        g.structure[a] = Structure::ConstructionSite;
        g.site_target[a] = Structure::House.tag();
        g.site_progress[a] = 0;
        g.tier[a] = 0;
        for _ in 0..40 {
            g.tick_count += 1;
            g.update_buildings(0.5);
            if g.structure[a] == Structure::House {
                break;
            }
        }
        assert_eq!(g.structure[a], Structure::House, "site should finish");
        g.recalc_city_stats();
        assert!(g.cities[ci].houses >= 1);
        // House upgrades to tier 1 and 2 when the city is rich.
        let mut upgraded = false;
        for _ in 0..1500 {
            g.tick_count += 1;
            g.update_buildings(0.5);
            if g.tier[a] >= 1 {
                upgraded = true;
                break;
            }
        }
        assert!(upgraded, "house should upgrade");
        // Tent grows into a house in a growing city.
        g.cities[ci].pop = 60;
        let b = owned[1];
        g.structure[b] = Structure::Tent;
        g.tier[b] = 0;
        for _ in 0..400 {
            g.tick_count += 1;
            g.update_buildings(0.5);
            if g.structure[b] == Structure::House {
                break;
            }
        }
        assert_eq!(g.structure[b], Structure::House, "tent should become a house");
        // Abandoned buildings decay into ruins or open land.
        let c = owned[2];
        g.city_grid[c] = 0;
        g.structure[c] = Structure::Abandoned;
        g.decay[c] = 1;
        g.update_buildings(0.5);
        g.update_buildings(0.5);
        assert!(matches!(
            g.structure[c],
            Structure::Ruin | Structure::None
        ));
        // Stockpile rules: normal burns, fireproof and acidproof do not.
        let sp = owned[3];
        g.set_terrain_raw(sp, Terrain::Sand);
        g.structure[sp] = Structure::Stockpile;
        assert!(g.flammable(sp));
        g.structure[sp] = Structure::FireproofStockpile;
        assert!(!g.flammable(sp));
        g.structure[sp] = Structure::AcidproofStockpile;
        assert!(!g.flammable(sp));
        g.structure[sp] = Structure::None;
        // A fallen city leaves abandoned buildings behind.
        let victim = g
            .cities
            .iter()
            .enumerate()
            .filter(|(j, c)| c.alive && *j != ci)
            .map(|(j, _)| j)
            .next();
        if let Some(vi) = victim {
            g.destroy_city(vi);
            assert!(g
                .structure
                .iter()
                .any(|s| *s == Structure::Abandoned));
            let _ = k;
            g.cleanup_world();
            check_consistent(&g);
        }
    }

    #[test]
    fn families_subspecies_and_phenotypes_work() {
        let _guard = lock_test_world();
        let mut g = Game::new(2027);
        // Every person and breedable animal gets a subspecies and phenotype.
        let mut checked = 0;
        for c in &g.creatures {
            if c.kind.is_person() || c.kind.info().breed {
                assert!(c.subspecies != 0, "creature needs a subspecies");
                assert!((c.phenotype as usize) < PHENOTYPE_COUNT);
                let sub = g.subspecies_by_id(c.subspecies).expect("subspecies");
                assert_eq!(sub.kind, c.kind);
                assert!(
                    sub.phenotypes & (1u32 << c.phenotype) != 0,
                    "phenotype is not allowed for the subspecies"
                );
                checked += 1;
            }
        }
        assert!(checked > 0);
        // Nearby spawns inherit the same subspecies.
        let some = g
            .creatures
            .iter()
            .find(|c| c.kind.is_person())
            .cloned()
            .expect("a person");
        if let Some(idx) = g.add_creature(
            some.kind,
            some.x,
            some.y,
            some.kingdom,
            some.city,
            Role::Civilian,
            20.0,
        ) {
            assert_eq!(g.creatures[idx].subspecies, some.subspecies);
        }
        // Births create families with heads, children and generations.
        let ci = g.cities.iter().position(|c| c.alive).expect("city");
        g.cities[ci].pop = 40;
        g.cities[ci].level = 4;
        g.cities[ci].food = 40.0;
        g.cities[ci].houses = 20;
        g.cities[ci].farms = 20;
        g.laws.set(Law::CivBabies, true);
        let start_fams = g.families.len();
        for _ in 0..600 {
            g.tick(SIM_STEP);
            if g.families.len() > start_fams {
                break;
            }
        }
        assert!(g.families.len() > start_fams, "births should create families");
        let fam = g
            .families
            .iter()
            .find(|f| f.alive && f.head_a != 0)
            .cloned()
            .expect("an active family");
        assert!(!fam.name.is_empty());
        let kid = g
            .creatures
            .iter()
            .find(|c| c.family == fam.id && (c.parent_a == fam.head_a || c.parent_b == fam.head_a))
            .cloned()
            .expect("a child in the family");
        assert!(kid.generation >= 2, "child generation should be 2 or more");
        assert!(g.bloodline(&kid).len() >= 2, "bloodline should list parents");
        assert!(g.descendant_count(fam.head_a) >= 1);
        // Subspecies level up from births and gain a birth trait.
        let sub_id = kid.subspecies;
        assert!(sub_id != 0);
        for i in 0..50u64 {
            g.register_subspecies_birth(sub_id, 1000 + i);
        }
        let sub = g.subspecies_by_id(sub_id).expect("subspecies").clone();
        assert!(sub.level >= 2, "subspecies should level up");
        assert!(!sub.birth_traits.is_empty(), "subspecies should gain a birth trait");
        // Children pick a phenotype from the allowed set.
        let allowed: Vec<u8> = (0..PHENOTYPE_COUNT as u8)
            .filter(|i| sub.phenotypes & (1 << i) != 0)
            .collect();
        assert!(allowed.len() >= 2, "subspecies should allow at least two phenotypes");
        let ph = g.pick_birth_phenotype(sub.id, allowed[0], allowed[0], 99);
        assert!(sub.phenotypes & (1u32 << ph) != 0);
        // Family lookup helpers.
        assert!(g.family_by_id(fam.id).is_some());
        assert!(g.family_by_id(0).is_none());
        g.cleanup_world();
        check_consistent(&g);
    }

    #[test]
    fn missing_world_laws_work() {
        let _guard = lock_test_world();
        assert_eq!(ALL_LAWS.len(), 50);
        assert!(Law::FungiGrowth.default_on());
        for law in [
            Law::ForeverCreep,
            Law::DropOfThoughts,
            Law::PlantsTickles,
            Law::RootPranks,
            Law::NectarNap,
        ] {
            assert!(!law.default_on());
            assert!(!law.label().is_empty());
            assert!(!law.desc().is_empty());
        }
        // Plant law roll table: tickle, trip, nectar sleep, nothing.
        assert_eq!(Game::plant_law_effect(Terrain::Forest, 0.001, true, true, true), 1);
        assert_eq!(Game::plant_law_effect(Terrain::Forest, 0.005, true, true, true), 2);
        assert_eq!(Game::plant_law_effect(Terrain::Flower, 0.008, true, true, true), 3);
        assert_eq!(Game::plant_law_effect(Terrain::Flower, 0.5, true, true, true), 0);
        assert_eq!(Game::plant_law_effect(Terrain::Forest, 0.001, false, false, false), 0);
        // Forever Creep stops abandoned buildings from decaying.
        let mut g = Game::new(7);
        let ti = (0..world_n())
            .find(|&i| g.terrain[i].is_buildable() && g.structure[i] == Structure::None)
            .expect("open tile");
        g.structure[ti] = Structure::Abandoned;
        g.decay[ti] = 0;
        g.laws.set(Law::ForeverCreep, true);
        g.update_buildings(0.0);
        assert_eq!(g.structure[ti], Structure::Abandoned);
        g.laws.set(Law::ForeverCreep, false);
        g.update_buildings(0.0);
        assert_ne!(g.structure[ti], Structure::Abandoned);
        // Free people of a race gather and found a village (clouds with Drop of Thoughts).
        let mut g2 = Game::new(7);
        let (mx, my) = g2
            .find_founding_spot(world_w() as i32 / 2, world_h() as i32 / 2, 40)
            .expect("open land");
        let x = mx as f32 + 0.5;
        let y = my as f32 + 0.5;
        assert!(g2.spawn_species(CreatureKind::Human, x, y, 3) >= 2);
        g2.found_evolved_civs();
        let kd = g2
            .kingdoms
            .iter()
            .find(|k| k.alive && k.race == Race::Human)
            .expect("human kingdom from free people");
        assert!(g2.cities.iter().any(|c| c.alive && c.kingdom == kd.id));
        check_consistent(&g2);
    }

    #[test]
    fn monolith_evolves_animal_civilization() {
        let _guard = lock_test_world();
        use crate::species::EVOLUTIONS;
        assert_eq!(EVOLUTIONS.len(), 35);
        for (base, evo) in EVOLUTIONS {
            assert_eq!(base.evolved_form(), Some(evo));
            assert_eq!(evo.evolved_from(), Some(base));
            assert!(evo.is_person());
            assert_eq!(evo.race(), Some(Race::Evolved(evo)));
            assert!(!base.is_person());
        }
        let mut g = Game::new(7);
        let (mx, my) = g
            .find_founding_spot(world_w() as i32 / 2, world_h() as i32 / 2, 40)
            .expect("open land");
        let x = mx as f32 + 0.5;
        let y = my as f32 + 0.5;
        assert!(g.spawn_species(CreatureKind::Sheep, x, y, 8) >= 4);
        g.apply_tool(Tool::Monolith, x, y, 2);
        assert!((0..world_n()).any(|i| g.relic[i] == 5), "monolith placed");
        let mut evolved_seen = false;
        let mut civ_k = 0u16;
        for _ in 0..1800 {
            g.tick(SIM_STEP);
            if g.creatures
                .iter()
                .any(|c| c.kind == CreatureKind::Baakin && c.hp > 0.0)
            {
                evolved_seen = true;
            }
            if let Some(k) = g
                .kingdoms
                .iter()
                .find(|k| k.alive && k.race == Race::Evolved(CreatureKind::Baakin))
            {
                civ_k = k.id;
                break;
            }
        }
        assert!(evolved_seen, "monolith should evolve sheep into baakin");
        assert!(civ_k != 0, "baakin should found a kingdom");
        assert_eq!(
            g.cities
                .iter()
                .filter(|c| c.alive && c.kingdom == civ_k)
                .count(),
            1
        );
        assert!(g.creatures.iter().any(|c| {
            c.hp > 0.0
                && c.kind == CreatureKind::Baakin
                && c.kingdom == civ_k
                && c.city != NO_CITY
        }));
        check_consistent(&g);
    }

    #[test]
    fn family_tree_rows_links_and_dead_archive_work() {
        let _guard = lock_test_world();
        let mut g = Game::new(2027);
        let ci = g.cities.iter().position(|c| c.alive).expect("city");
        g.cities[ci].pop = 40;
        g.cities[ci].level = 4;
        g.cities[ci].food = 40.0;
        g.cities[ci].houses = 20;
        g.cities[ci].farms = 20;
        g.laws.set(Law::CivBabies, true);
        let mut kid_id = 0u64;
        for _ in 0..600 {
            g.tick(SIM_STEP);
            if let Some(k) = g
                .creatures
                .iter()
                .find(|c| c.family != 0 && c.parent_a != 0 && c.parent_b != 0)
            {
                kid_id = k.id;
                break;
            }
        }
        assert!(kid_id != 0, "a child with two parents is needed");
        let tree = g.family_tree(kid_id).expect("family tree");
        assert!(tree.rows.iter().any(|r| r.contains(&kid_id)));
        assert!(tree.links.len() >= 2, "child should link to both parents");
        for &(p, c) in &tree.links {
            let rp = tree.rows.iter().position(|r| r.contains(&p)).unwrap();
            let rc = tree.rows.iter().position(|r| r.contains(&c)).unwrap();
            assert!(rp < rc, "parents must sit above children");
        }
        // Kill a living parent: the archive keeps the node in the tree.
        let dad = tree
            .links
            .iter()
            .filter(|(_, c)| *c == kid_id)
            .map(|(p, _)| *p)
            .find(|p| g.creature_by_id(*p).is_some())
            .expect("living parent");
        if let Some(idx) = g.creatures.iter().position(|c| c.id == dad) {
            g.creatures[idx].hp = 0.0;
        }
        g.cleanup_world();
        assert!(g.creature_by_id(dad).is_none());
        assert!(g.fallen.iter().any(|f| f.id == dad));
        let tree2 = g.family_tree(kid_id).expect("tree after parent death");
        assert!(tree2.nodes.iter().any(|n| n.id == dad && !n.alive));
        assert!(tree2.links.iter().any(|(p, _)| *p == dad));
    }

    #[test]
    fn boats_stay_on_water() {
        let _guard = lock_test_world();
        let mut g = Game::new(8080);
        g.laws.set(Law::Trading, true);
        // Find two water spots with a water route between them.
        let mut spots: Vec<(usize, usize, f32, f32)> = Vec::new();
        for (i, c) in g.cities.iter().enumerate() {
            if c.alive {
                if let Some((wx, wy)) = g.find_water_near(c.cx, c.cy, 16) {
                    spots.push((i, c.kingdom as usize, wx, wy));
                }
            }
        }
        let mut trip: Option<(usize, usize, (f32, f32), (f32, f32), usize)> = None;
        'outer: for a in &spots {
            for b in &spots {
                if a.0 == b.0 {
                    continue;
                }
                if let Some(p) = g.boat_path(a.2, a.3, b.2, b.3) {
                    if p.len() >= 6 {
                        trip = Some((a.0, a.1, (a.2, a.3), (b.2, b.3), p.len()));
                        break 'outer;
                    }
                }
            }
        }
        let (ci, ki, from, goal, plen) = trip.expect("two towns should share a water route");
        g.boat_seq = g.boat_seq.wrapping_add(1);
        let bid = g.boat_seq;
        g.boats.push(Boat {
            id: bid,
            kind: BoatKind::Fishing,
            kingdom: ki as u16,
            city: ci,
            x: from.0,
            y: from.1,
            tx: goal.0,
            ty: goal.1,
            timer: 0.0,
            mission: 0,
            target_city: -1,
            path: Vec::new(),
        });
        let dist = |x: f32, y: f32| ((goal.0 - x).powi(2) + (goal.1 - y).powi(2)).sqrt();
        let start_dist = dist(from.0, from.1);
        let ticks = ((plen as f32 * 5.0) as usize).clamp(20, 300);
        for _ in 0..ticks {
            g.tick(SIM_STEP);
            for b in &g.boats {
                assert!(
                    g.water_at(b.x, b.y),
                    "boat sits on land at ({:.2}, {:.2})",
                    b.x,
                    b.y
                );
                for &(wx, wy) in &b.path {
                    let x = wx.floor() as i32;
                    let y = wy.floor() as i32;
                    assert!(g.water_cell(x, y), "boat waypoint ({}, {}) is on land", x, y);
                }
            }
        }
        let b = g
            .boats
            .iter()
            .find(|b| b.id == bid)
            .expect("boat should still sail");
        assert!(
            dist(b.x, b.y) < start_dist - 1.0,
            "boat should sail toward the water target"
        );
    }

}

// === SIMULATION ===
