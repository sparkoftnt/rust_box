use std::fs;
use std::path::{Path, PathBuf};

use crate::rng::Rng;
use crate::traits::{TraitMask, TRAIT_BITS};
use crate::world::*;

const MAGIC: &[u8; 8] = b"RBOXSAVE";
const VERSION: u32 = 16;
const HEADER_LEN: usize = 20;
// An Iceberg world (576 x 576) saves to about 6 MB, so allow some headroom.
const MAX_SAVE_BYTES: u64 = 8_000_000;

/// Default save location: `$XDG_DATA_HOME/rust_box/savegame.rbx`,
/// fallback `~/.local/share/rust_box/savegame.rbx`, then `./rust_box_save.rbx`.
pub fn default_save_path() -> PathBuf {
    if let Some(dir) = std::env::var_os("XDG_DATA_HOME") {
        if !dir.is_empty() {
            return PathBuf::from(dir).join("rust_box").join("savegame.rbx");
        }
    }
    if let Some(home) = std::env::var_os("HOME") {
        if !home.is_empty() {
            return PathBuf::from(home)
                .join(".local")
                .join("share")
                .join("rust_box")
                .join("savegame.rbx");
        }
    }
    PathBuf::from("rust_box_save.rbx")
}

fn save_dir() -> PathBuf {
    let base = default_save_path();
    base.parent()
        .filter(|p| !p.as_os_str().is_empty())
        .map(|p| p.to_path_buf())
        .unwrap_or_default()
}

/// Save slot path (slot 0..5).
pub fn slot_save_path(slot: usize) -> PathBuf {
    save_dir().join(format!("savegame_slot{}.rbx", slot.min(5) + 1))
}

/// Autosave path.
pub fn autosave_path() -> PathBuf {
    save_dir().join("autosave.rbx")
}

/// Fallback export file used when no file dialog is available.
pub fn export_path() -> PathBuf {
    save_dir().join("export.rbx")
}

fn checksum32(data: &[u8]) -> u32 {
    let mut h: u32 = 0x811C_9DC5;
    for &b in data {
        h ^= b as u32;
        h = h.wrapping_mul(0x0100_0193);
    }
    h
}

struct Writer {
    d: Vec<u8>,
}

impl Writer {
    fn new() -> Self {
        Self {
            d: Vec::with_capacity(360_000),
        }
    }
    fn u8(&mut self, v: u8) {
        self.d.push(v);
    }
    fn bool(&mut self, v: bool) {
        self.u8(v as u8);
    }
    fn u16(&mut self, v: u16) {
        self.d.extend_from_slice(&v.to_le_bytes());
    }
    fn u32(&mut self, v: u32) {
        self.d.extend_from_slice(&v.to_le_bytes());
    }
    fn u64(&mut self, v: u64) {
        self.d.extend_from_slice(&v.to_le_bytes());
    }
    fn f32(&mut self, v: f32) {
        self.u32(v.to_bits());
    }
    fn text(&mut self, s: &str) {
        self.u32(s.len() as u32);
        self.d.extend_from_slice(s.as_bytes());
    }
}

struct Reader<'a> {
    d: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn new(d: &'a [u8]) -> Self {
        Self { d, pos: 0 }
    }
    fn remaining(&self) -> usize {
        self.d.len() - self.pos
    }
    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        if self.remaining() < n {
            return Err(String::from("save file is cut short"));
        }
        let s = &self.d[self.pos..self.pos + n];
        self.pos += n;
        Ok(s)
    }
    fn u8(&mut self) -> Result<u8, String> {
        Ok(self.take(1)?[0])
    }
    fn bool(&mut self) -> Result<bool, String> {
        match self.u8()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(String::from("bad flag in save file")),
        }
    }
    fn u16(&mut self) -> Result<u16, String> {
        let b = self.take(2)?;
        Ok(u16::from_le_bytes([b[0], b[1]]))
    }
    fn u32(&mut self) -> Result<u32, String> {
        let b = self.take(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }
    fn u64(&mut self) -> Result<u64, String> {
        let b = self.take(8)?;
        Ok(u64::from_le_bytes([
            b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7],
        ]))
    }
    fn f32(&mut self) -> Result<f32, String> {
        let v = f32::from_bits(self.u32()?);
        if !v.is_finite() {
            return Err(String::from("bad number in save file"));
        }
        Ok(v)
    }
    fn text(&mut self) -> Result<String, String> {
        let len = self.u32()? as usize;
        if len > 256 {
            return Err(String::from("text is too long in save file"));
        }
        let b = self.take(len)?;
        String::from_utf8(b.to_vec()).map_err(|_| String::from("bad text in save file"))
    }
    fn bytes(&mut self, n: usize) -> Result<Vec<u8>, String> {
        Ok(self.take(n)?.to_vec())
    }
    fn u16_vec(&mut self, n: usize) -> Result<Vec<u16>, String> {
        let b = self.take(n.checked_mul(2).ok_or("world is too large")?)?;
        Ok(b.chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect())
    }
}

fn terrain_tag(t: Terrain) -> u8 {
    match t {
        Terrain::DeepWater => 0,
        Terrain::Water => 1,
        Terrain::Shallow => 2,
        Terrain::Sand => 3,
        Terrain::Grass => 4,
        Terrain::Forest => 5,
        Terrain::Hills => 6,
        Terrain::Mountain => 7,
        Terrain::Snow => 8,
        Terrain::Lava => 9,
        Terrain::Ash => 10,
        Terrain::Savanna => 11,
        Terrain::Jungle => 12,
        Terrain::Swamp => 13,
        Terrain::Corrupted => 14,
        Terrain::Enchanted => 15,
        Terrain::Infernal => 16,
        Terrain::Crystal => 17,
        Terrain::Flower => 18,
        Terrain::Candy => 19,
        Terrain::Clover => 20,
        Terrain::Mushroom => 21,
        Terrain::Permafrost => 22,
        Terrain::Rocklands => 23,
        Terrain::Maple => 24,
        Terrain::Birch => 25,
        Terrain::Lemon => 26,
        Terrain::Celestial => 27,
        Terrain::ArcaneDesert => 28,
        Terrain::Garlic => 29,
        Terrain::Paradox => 30,
        Terrain::SingularitySwamp => 31,
        Terrain::Wasteland => 32,
    }
}

fn terrain_from_tag(v: u8) -> Result<Terrain, String> {
    Ok(match v {
        0 => Terrain::DeepWater,
        1 => Terrain::Water,
        2 => Terrain::Shallow,
        3 => Terrain::Sand,
        4 => Terrain::Grass,
        5 => Terrain::Forest,
        6 => Terrain::Hills,
        7 => Terrain::Mountain,
        8 => Terrain::Snow,
        9 => Terrain::Lava,
        10 => Terrain::Ash,
        11 => Terrain::Savanna,
        12 => Terrain::Jungle,
        13 => Terrain::Swamp,
        14 => Terrain::Corrupted,
        15 => Terrain::Enchanted,
        16 => Terrain::Infernal,
        17 => Terrain::Crystal,
        18 => Terrain::Flower,
        19 => Terrain::Candy,
        20 => Terrain::Clover,
        21 => Terrain::Mushroom,
        22 => Terrain::Permafrost,
        23 => Terrain::Rocklands,
        24 => Terrain::Maple,
        25 => Terrain::Birch,
        26 => Terrain::Lemon,
        27 => Terrain::Celestial,
        28 => Terrain::ArcaneDesert,
        29 => Terrain::Garlic,
        30 => Terrain::Paradox,
        31 => Terrain::SingularitySwamp,
        32 => Terrain::Wasteland,
        _ => return Err(String::from("bad terrain in save file")),
    })
}

fn structure_tag(s: Structure) -> u8 {
    s.tag()
}

fn structure_from_tag(v: u8) -> Result<Structure, String> {
    Structure::from_tag(v).ok_or_else(|| String::from("bad building in save file"))
}

fn gender_tag(g: Gender) -> u8 {
    match g {
        Gender::Male => 0,
        Gender::Female => 1,
    }
}

fn gender_from_tag(v: u8) -> Result<Gender, String> {
    Ok(match v {
        0 => Gender::Male,
        1 => Gender::Female,
        _ => return Err(String::from("bad gender in save file")),
    })
}

fn race_tag(r: Race) -> u8 {
    match r {
        Race::Human => 0,
        Race::Elf => 1,
        Race::Dwarf => 2,
        Race::Orc => 3,
        Race::Evolved(k) => 4 + k.tag(),
    }
}

fn race_from_tag(v: u8) -> Result<Race, String> {
    Ok(match v {
        0 => Race::Human,
        1 => Race::Elf,
        2 => Race::Dwarf,
        3 => Race::Orc,
        _ => {
            let kind = match CreatureKind::from_tag(v - 4) {
                Some(k) if k.evolved_from().is_some() => k,
                _ => return Err(String::from("bad race in save file")),
            };
            Race::Evolved(kind)
        }
    })
}

fn kind_tag(k: CreatureKind) -> u8 {
    k.tag()
}

fn kind_from_tag(v: u8) -> Result<CreatureKind, String> {
    CreatureKind::from_tag(v).ok_or_else(|| String::from("bad creature in save file"))
}

fn role_tag(r: Role) -> u8 {
    match r {
        Role::Civilian => 0,
        Role::Soldier => 1,
    }
}

fn role_from_tag(v: u8) -> Result<Role, String> {
    Ok(match v {
        0 => Role::Civilian,
        1 => Role::Soldier,
        _ => return Err(String::from("bad role in save file")),
    })
}

fn weapon_tag(w: Weapon) -> u8 {
    match w {
        Weapon::Fists => 0,
        Weapon::Sword => 1,
        Weapon::Bow => 2,
        Weapon::Warhammer => 3,
        Weapon::Axe => 4,
    }
}

fn weapon_from_tag(v: u8) -> Result<Weapon, String> {
    Ok(match v {
        0 => Weapon::Fists,
        1 => Weapon::Sword,
        2 => Weapon::Bow,
        3 => Weapon::Warhammer,
        4 => Weapon::Axe,
        _ => return Err(String::from("bad weapon in save file")),
    })
}

fn encode_game(g: &Game) -> Result<Vec<u8>, String> {
    if g.terrain.len() != world_n()
        || g.structure.len() != world_n()
        || g.fire.len() != world_n()
        || g.lava_ttl.len() != world_n()
        || g.owner.len() != world_n()
        || g.city_grid.len() != world_n()
        || g.ore.len() != world_n()
        || g.relic.len() != world_n()
        || g.trees.len() != world_n()
        || g.tree_grow.len() != world_n()
    {
        return Err(String::from("world arrays have the wrong size"));
    }
    if g.kingdoms.len() > 4096 || g.cities.len() > 20000 || g.wars.len() > 128 {
        return Err(String::from("world is too large to save"));
    }
    if g.cultures.len() > 4096
        || g.religions.len() > 4096
        || g.languages.len() > 4096
        || g.clans.len() > 4096
        || g.alliances.len() > 1024
        || g.relations.len() > 256
        || g.bombs.len() > 64
        || g.history.len() > 500
        || g.samples.len() > MAX_SAMPLES
    {
        return Err(String::from("world is too large to save"));
    }
    let mut w = Writer::new();
    w.u32(g.seed);
    w.u16(world_w() as u16);
    w.u16(world_h() as u16);
    w.f32(g.time);
    w.u32(g.speed);
    w.u64(g.tick_count);
    w.f32(g.econ_timer);
    w.f32(g.diplo_timer);
    w.u64(g.rng.state());
    w.u64(g.next_creature_id);
    let mut law_bits = 0u64;
    for law in ALL_LAWS {
        if g.laws.get(law) {
            law_bits |= 1u64 << (law as u32);
        }
    }
    w.u64(law_bits);
    w.u8(g.age as u8);
    w.f32(g.age_timer);
    w.bool(g.age_auto);
    w.f32(g.disaster_timer);
    w.f32(g.event_timer);
    w.bool(g.show_names);
    w.bool(g.show_tint);
    w.bool(g.show_night);
    w.u8(g.opts.size as u8);
    w.u8(g.opts.land as u8);
    w.u8(g.opts.shape as u8);
    w.u8(g.opts.template as u8);
    for s in g.opts.sliders.0.iter() {
        w.u8(*s);
    }
    w.u8(g.layer as u8);
    w.u8(terrain_tag(g.print_terrain));
    w.f32(g.meta_timer);
    w.f32(g.extra_timer);
    w.u16(g.boat_seq);
    w.u16(g.plot_seq);

    for &t in &g.terrain {
        w.u8(terrain_tag(t));
    }
    for &s in &g.structure {
        w.u8(structure_tag(s));
    }
    w.d.extend_from_slice(&g.fire);
    w.d.extend_from_slice(&g.lava_ttl);
    for &v in &g.owner {
        w.u16(v);
    }
    for &v in &g.city_grid {
        w.u16(v);
    }
    w.d.extend_from_slice(&g.ore);
    w.d.extend_from_slice(&g.relic);

    w.u32(g.kingdoms.len() as u32);
    for k in &g.kingdoms {
        w.u16(k.id);
        w.bool(k.alive);
        w.text(&k.name);
        w.u8(race_tag(k.race));
        w.u32(k.color);
        w.f32(k.settle_timer);
        w.u64(k.king);
        w.u16(k.culture);
        w.u16(k.religion);
        w.u16(k.language);
        w.u16(k.clan);
        w.f32(k.treasury);
    }

    w.u32(g.cities.len() as u32);
    for c in &g.cities {
        w.bool(c.alive);
        w.u16(c.kingdom);
        w.text(&c.name);
        w.u32(c.cx as u32);
        w.u32(c.cy as u32);
        w.u32(c.pop);
        w.f32(c.food);
        w.u32(c.territory);
        w.u32(c.houses);
        w.u32(c.house_tiers);
        w.u32(c.farms);
        w.f32(c.growth);
        w.f32(c.birth_acc);
        w.u8(c.level);
        w.bool(c.capital);
        w.f32(c.capture_progress);
        w.u16(c.capture_by);
        w.f32(c.loyalty);
        for a in c.amenities {
            w.u16(a);
        }
        w.u16(c.culture);
        w.u16(c.religion);
        w.u16(c.language);
        w.f32(c.gold);
        w.f32(c.wood);
        w.u64(c.leader);
    }

    w.u32(g.creatures.len() as u32);
    for cr in &g.creatures {
        w.u64(cr.id);
        w.u8(kind_tag(cr.kind));
        w.f32(cr.x);
        w.f32(cr.y);
        w.f32(cr.hp);
        w.f32(cr.max_hp);
        w.f32(cr.age);
        w.f32(cr.lifespan);
        w.u16(cr.kingdom);
        let city = if cr.city == NO_CITY {
            u32::MAX
        } else {
            u32::try_from(cr.city).map_err(|_| String::from("bad city index"))?
        };
        w.u32(city);
        w.u8(role_tag(cr.role));
        w.f32(cr.tx);
        w.f32(cr.ty);
        w.f32(cr.think);
        w.f32(cr.attack_cd);
        w.f32(cr.breed_cd);
        w.bool(cr.infected);
        w.u8(weapon_tag(cr.weapon));
        w.u16(cr.gear);
        w.f32(cr.burning);
        w.f32(cr.bleeding);
        w.f32(cr.poisoned);
        w.f32(cr.stunned);
        w.f32(cr.blessed);
        let bits = cr.traits.bits();
        w.u64(bits as u64);
        w.u64((bits >> 64) as u64);
        w.text(&cr.name);
        w.u8(gender_tag(cr.gender));
        w.f32(cr.hunger);
        w.f32(cr.xp);
        w.u8(cr.level);
        w.u16(cr.clan);
        w.u16(cr.culture);
        w.u16(cr.religion);
        w.u16(cr.language);
        w.bool(cr.favorite);
        w.u64(cr.parent_a);
        w.u64(cr.parent_b);
        w.u64(cr.partner);
        w.u16(cr.family);
        w.u16(cr.subspecies);
        w.u8(cr.phenotype);
        w.u16(cr.generation);
        w.u8(cr.diplo);
        w.u8(cr.warfare);
        w.u8(cr.steward);
        w.u8(cr.intel);
    }

    w.u32(g.wars.len() as u32);
    for war in &g.wars {
        w.u16(war.a);
        w.u16(war.b);
        w.f32(war.time);
        w.f32(war.length);
    }

    w.u32(g.cultures.len() as u32);
    for c in &g.cultures {
        w.u16(c.id);
        w.bool(c.alive);
        w.text(&c.name);
        w.u8(race_tag(c.race));
        w.u16(c.traits);
        w.f32(c.knowledge);
        w.u8(c.level);
    }
    w.u32(g.religions.len() as u32);
    for r in &g.religions {
        w.u16(r.id);
        w.bool(r.alive);
        w.text(&r.name);
        w.u8(race_tag(r.race));
        w.u16(r.traits);
        w.f32(r.knowledge);
        w.u8(r.level);
    }
    w.u32(g.languages.len() as u32);
    for l in &g.languages {
        w.u16(l.id);
        w.bool(l.alive);
        w.text(&l.name);
        w.u8(race_tag(l.race));
        w.u16(l.traits);
        w.f32(l.knowledge);
        w.u8(l.level);
    }
    w.u32(g.clans.len() as u32);
    for cl in &g.clans {
        w.u16(cl.id);
        w.bool(cl.alive);
        w.text(&cl.name);
        w.u8(race_tag(cl.race));
        w.u16(cl.king);
        w.u8(cl.level);
        w.f32(cl.prestige);
    }
    w.u32(g.families.len() as u32);
    for f in &g.families {
        w.u16(f.id);
        w.bool(f.alive);
        w.text(&f.name);
        w.u8(kind_tag(f.kind));
        w.u16(f.subspecies);
        w.u32(f.color);
        w.text(&f.founder_a);
        w.text(&f.founder_b);
        w.u16(f.origin_a);
        w.u16(f.origin_b);
        w.u64(f.head_a);
        w.u64(f.head_b);
        w.f32(f.founded);
    }
    w.u32(g.subspecies.len() as u32);
    for s in &g.subspecies {
        w.u16(s.id);
        w.bool(s.alive);
        w.text(&s.name);
        w.u8(kind_tag(s.kind));
        w.u16(s.parent);
        w.u32(s.phenotypes);
        let bits = s.birth_traits.bits();
        w.u64(bits as u64);
        w.u64((bits >> 64) as u64);
        w.u32(s.color);
        w.u32(s.births);
        w.u8(s.level);
    }
    w.u32(g.fallen.len() as u32);
    for f in &g.fallen {
        w.u64(f.id);
        w.text(&f.name);
        w.u8(kind_tag(f.kind));
        w.u8(gender_tag(f.gender));
        w.u16(f.generation);
        w.u64(f.parent_a);
        w.u64(f.parent_b);
        w.u16(f.family);
        w.u16(f.subspecies);
        w.u8(f.phenotype);
        w.f32(f.died_at);
    }
    w.u32(g.alliances.len() as u32);
    for al in &g.alliances {
        w.u16(al.id);
        w.bool(al.alive);
        w.text(&al.name);
        w.u16(al.members.len() as u16);
        for &m in &al.members {
            w.u16(m);
        }
    }
    w.u32(g.relations.len() as u32);
    for rel in &g.relations {
        w.u16(rel.a);
        w.u16(rel.b);
        w.f32(rel.value);
    }
    w.u32(g.bombs.len() as u32);
    for b in &g.bombs {
        w.f32(b.x);
        w.f32(b.y);
        w.f32(b.timer);
        w.u8(b.kind);
        w.f32(b.power);
    }
    w.u32(g.history.len() as u32);
    for h in &g.history {
        w.text(&h.text);
        w.u32(h.color);
    }
    w.u32(g.fav_items.len() as u32);
    for &it in &g.fav_items {
        w.u16(it);
    }
    w.u32(g.boats.len() as u32);
    for b in &g.boats {
        w.u16(b.id);
        w.u8(match b.kind {
            BoatKind::Fishing => 0,
            BoatKind::Trade => 1,
            BoatKind::Transport => 2,
        });
        w.u16(b.kingdom);
        w.u32(b.city as u32);
        w.f32(b.x);
        w.f32(b.y);
        w.f32(b.tx);
        w.f32(b.ty);
        w.f32(b.timer);
        w.u8(b.mission);
        w.u16(b.target_city as u16);
    }
    w.u32(g.plots.len() as u32);
    for p in &g.plots {
        w.u16(p.id);
        w.u8(p.kind.tag());
        w.u16(p.kingdom);
        w.u64(p.actor);
        w.u16(p.target);
        w.u32(p.city as u32);
        w.f32(p.progress);
        w.f32(p.need);
        w.text(&p.text);
    }
    // Version 8: weather, building damage, armies, bandits and sound setting.
    w.u8(g.weather.tag());
    w.f32(g.weather_timer);
    w.bool(g.sound_on);
    w.u16(g.army_seq);
    w.u16(g.bandit_seq);
    w.f32(g.bandit_timer);
    w.f32(g.rebel_timer);
    if g.damage.len() != world_n() {
        return Err(String::from("bad building damage in save"));
    }
    for &d in &g.damage {
        w.u8(d.min(3));
    }
    w.u32(g.armies.len() as u32);
    for a in &g.armies {
        w.u16(a.id);
        w.u16(a.kingdom);
        w.u32(a.city as u32);
        w.u16(a.target_city as u16);
        w.u16(a.target_kingdom);
        w.f32(a.x);
        w.f32(a.y);
        w.f32(a.tx);
        w.f32(a.ty);
        w.u16(a.soldiers);
        w.f32(a.loss);
        w.f32(a.timer);
        w.u8(a.phase);
        w.text(&a.name);
        w.u64(a.captain);
        w.u8(a.banner);
    }
    w.u32(g.bandits.len() as u32);
    for b in &g.bandits {
        w.u16(b.id);
        w.f32(b.x);
        w.f32(b.y);
        w.u16(b.members);
        w.f32(b.hp);
        w.f32(b.timer);
    }
    // Version 9: half speed, volume and the history graph samples.
    w.bool(g.slow);
    w.u8(g.volume.min(3));
    w.f32(g.history_timer);
    w.u32(g.samples.len() as u32);
    for smp in &g.samples {
        w.u32(smp.pop);
        w.u16(smp.wars);
        w.u32(smp.gold);
    }
    // Version 10: individual trees and their growth progress.
    w.f32(g.tree_timer);
    w.d.extend_from_slice(&g.trees);
    w.d.extend_from_slice(&g.tree_grow);
    // Version 11: army names, captains and banner emblems.
    // Version 12: building tiers, construction sites and abandoned timers.
    w.d.extend_from_slice(&g.tier);
    w.d.extend_from_slice(&g.site_target);
    w.d.extend_from_slice(&g.site_progress);
    w.d.extend_from_slice(&g.decay);
    // Version 16: drifting map clouds.
    w.u32(g.clouds.len() as u32);
    for cl in &g.clouds {
        w.u8(cl.kind.tag());
        w.f32(cl.x);
        w.f32(cl.y);
        w.f32(cl.r);
        w.f32(cl.vx);
        w.f32(cl.acc);
    }
    Ok(w.d)
}

fn decode_game(payload: &[u8]) -> Result<Game, String> {
    let mut r = Reader::new(payload);

    let seed = r.u32()?;
    let dw = r.u16()? as usize;
    let dh = r.u16()? as usize;
    // Accept every world up to the largest preset (Iceberg, 576 x 576).
    let max_w = WorldSize::ALL.iter().map(|s| s.dims().0).max().unwrap_or(0);
    let max_h = WorldSize::ALL.iter().map(|s| s.dims().1).max().unwrap_or(0);
    if !(96..=max_w).contains(&dw) || !(64..=max_h).contains(&dh) {
        return Err(String::from("bad world size in save file"));
    }
    set_world_dims(dw, dh);
    let time = r.f32()?;
    let speed = r.u32()?;
    let tick_count = r.u64()?;
    let econ_timer = r.f32()?;
    let diplo_timer = r.f32()?;
    let rng_state = r.u64()?;
    let next_creature_id = r.u64()?;
    if next_creature_id == 0 {
        return Err(String::from("bad creature id in save file"));
    }
    if time < 0.0 || speed > 4 {
        return Err(String::from("bad clock in save file"));
    }
    let law_bits = r.u64()?;
    if law_bits >> ALL_LAWS.len() != 0 {
        return Err(String::from("bad laws in save file"));
    }
    let mut laws = Laws::default();
    for (i, law) in ALL_LAWS.iter().enumerate() {
        laws.set(*law, law_bits & (1u64 << i) != 0);
    }
    let age = Age::from_tag(r.u8()?).ok_or_else(|| String::from("bad age in save file"))?;
    let age_timer = r.f32()?;
    let age_auto = r.bool()?;
    let disaster_timer = r.f32()?;
    let event_timer = r.f32()?;
    let show_names = r.bool()?;
    let show_tint = r.bool()?;
    let show_night = r.bool()?;
    let opts = WorldOptions {
        size: WorldSize::from_tag(r.u8()?).ok_or_else(|| String::from("bad size in save file"))?,
        land: LandLevel::from_tag(r.u8()?).ok_or_else(|| String::from("bad land level in save file"))?,
        shape: WorldShape::from_tag(r.u8()?).ok_or_else(|| String::from("bad shape in save file"))?,
        template: WorldTemplate::from_tag(r.u8()?).ok_or_else(|| String::from("bad template in save file"))?,
        sliders: {
            let mut v = [0u8; SLIDER_COUNT];
            for slot in v.iter_mut() {
                let val = r.u8()?;
                if val > 100 {
                    return Err(String::from("bad slider in save file"));
                }
                *slot = val;
            }
            WorldSliders(v)
        },
    };
    let layer = Layer::from_tag(r.u8()?);
    let print_terrain = terrain_from_tag(r.u8()?)?;
    let meta_timer = r.f32()?;
    let extra_timer = r.f32()?;
    let boat_seq = r.u16()?;
    let plot_seq = r.u16()?;
    if !(0.0..=AGE_LENGTH + 5.0).contains(&age_timer)
        || disaster_timer < -1.0
        || event_timer < -1.0
        || disaster_timer > 100_000.0
        || event_timer > 100_000.0
    {
        return Err(String::from("bad timers in save file"));
    }

    let terrain_b = r.bytes(world_n())?;
    let structure_b = r.bytes(world_n())?;
    let fire = r.bytes(world_n())?;
    let lava_ttl = r.bytes(world_n())?;
    let owner = r.u16_vec(world_n())?;
    let city_grid = r.u16_vec(world_n())?;
    let ore = r.bytes(world_n())?;
    let relic = r.bytes(world_n())?;
    if ore.iter().any(|&v| v > 6) || relic.iter().any(|&v| v > 14) {
        return Err(String::from("bad ore or relic in save file"));
    }

    let terrain = terrain_b
        .iter()
        .map(|&b| terrain_from_tag(b))
        .collect::<Result<Vec<_>, _>>()?;
    let structure = structure_b
        .iter()
        .map(|&b| structure_from_tag(b))
        .collect::<Result<Vec<_>, _>>()?;

    let kn = r.u32()? as usize;
    if kn == 0 || kn > 4096 {
        return Err(String::from("bad kingdom count in save file"));
    }
    let mut kingdoms = Vec::with_capacity(kn);
    for _ in 0..kn {
        let id = r.u16()?;
        let alive = r.bool()?;
        let name = r.text()?;
        let race = race_from_tag(r.u8()?)?;
        let color = r.u32()? & 0x00FF_FFFF;
        let settle_timer = r.f32()?;
        let king = r.u64()?;
        let culture = r.u16()?;
        let religion = r.u16()?;
        let language = r.u16()?;
        let clan = r.u16()?;
        let treasury = r.f32()?;
        if treasury < 0.0 || treasury > 1_000_000.0 {
            return Err(String::from("bad treasury in save file"));
        }
        kingdoms.push(Kingdom {
            id,
            alive,
            name,
            race,
            color,
            settle_timer,
            king,
            culture,
            religion,
            language,
            clan,
            treasury,
        });
    }
    if kingdoms[0].alive {
        return Err(String::from("bad kingdom table in save file"));
    }

    let cn = r.u32()? as usize;
    if cn > 20000 {
        return Err(String::from("bad city count in save file"));
    }
    let mut cities = Vec::with_capacity(cn);
    for _ in 0..cn {
        let alive = r.bool()?;
        let kingdom = r.u16()?;
        let name = r.text()?;
        let cx = r.u32()? as usize;
        let cy = r.u32()? as usize;
        let pop = r.u32()?;
        let food = r.f32()?;
        let territory = r.u32()?;
        let houses = r.u32()?;
        let house_tiers = r.u32()?;
        let farms = r.u32()?;
        let growth = r.f32()?;
        let birth_acc = r.f32()?;
        let level = r.u8()?;
        let capital = r.bool()?;
        let capture_progress = r.f32()?;
        let capture_by = r.u16()?;
        let loyalty = r.f32()?;
        let mut amenities = [0u16; AMEN_COUNT];
        for a in amenities.iter_mut() {
            *a = r.u16()?;
        }
        let culture = r.u16()?;
        let religion = r.u16()?;
        let language = r.u16()?;
        let gold = r.f32()?;
        let wood = r.f32()?;
        let leader = r.u64()?;
        if !(0.0..=10_000.0).contains(&gold) {
            return Err(String::from("bad gold in save file"));
        }
        if !(0.0..=1000.0).contains(&wood) {
            return Err(String::from("bad wood in save file"));
        }
        if cx >= world_w() || cy >= world_h() {
            return Err(String::from("city outside the world in save file"));
        }
        if !(0.0..=100.0).contains(&loyalty) {
            return Err(String::from("bad loyalty in save file"));
        }
        cities.push(City {
            alive,
            kingdom,
            name,
            cx,
            cy,
            pop,
            food,
            territory,
            houses,
            house_tiers,
            farms,
            growth,
            birth_acc,
            level,
            capital,
            capture_progress,
            capture_by,
            loyalty,
            amenities,
            culture,
            religion,
            language,
            gold,
            wood,
            leader,
        });
    }

    let creature_count = r.u32()? as usize;
    if creature_count > MAX_CREATURES {
        return Err(String::from("bad creature count in save file"));
    }
    let mut creatures = Vec::with_capacity(creature_count);
    for _ in 0..creature_count {
        let id = r.u64()?;
        if id == 0 {
            return Err(String::from("bad creature id in save file"));
        }
        let kind = kind_from_tag(r.u8()?)?;
        let x = r.f32()?;
        let y = r.f32()?;
        let hp = r.f32()?;
        let max_hp = r.f32()?;
        let age = r.f32()?;
        let lifespan = r.f32()?;
        let kingdom = r.u16()?;
        let city_raw = r.u32()?;
        let city = if city_raw == u32::MAX {
            NO_CITY
        } else {
            city_raw as usize
        };
        let role = role_from_tag(r.u8()?)?;
        let tx = r.f32()?;
        let ty = r.f32()?;
        let think = r.f32()?;
        let attack_cd = r.f32()?;
        let breed_cd = r.f32()?;
        let infected = r.bool()?;
        let weapon = weapon_from_tag(r.u8()?)?;
        let gear = r.u16()?;
        if gear != u16::MAX && gear as usize >= crate::items::items().len() {
            return Err(String::from("bad item in save file"));
        }
        let burning = r.f32()?;
        let bleeding = r.f32()?;
        let poisoned = r.f32()?;
        let stunned = r.f32()?;
        let blessed = r.f32()?;
        for v in [burning, bleeding, poisoned, stunned, blessed] {
            if !(0.0..=600.0).contains(&v) {
                return Err(String::from("bad status effect in save file"));
            }
        }
        let bits_lo = r.u64()?;
        let bits_hi = r.u64()?;
        let bits = ((bits_hi as u128) << 64) | bits_lo as u128;
        if bits & !TRAIT_BITS != 0 {
            return Err(String::from("bad traits in save file"));
        }
        let traits = TraitMask::from_bits(bits);
        let name = r.text()?;
        let gender = gender_from_tag(r.u8()?)?;
        let hunger = r.f32()?;
        let xp = r.f32()?;
        let level = r.u8()?;
        let clan = r.u16()?;
        let culture = r.u16()?;
        let religion = r.u16()?;
        let language = r.u16()?;
        let favorite = r.bool()?;
        let parent_a = r.u64()?;
        let parent_b = r.u64()?;
        let partner = r.u64()?;
        let family = r.u16()?;
        let subspecies = r.u16()?;
        let phenotype = r.u8()?;
        let generation = r.u16()?;
        if family as usize > MAX_FAMILIES
            || subspecies as usize > MAX_SUBSPECIES
            || phenotype as usize >= PHENOTYPE_COUNT
            || generation > 999
        {
            return Err(String::from("bad creature family in save file"));
        }
        let diplo = r.u8()?;
        let warfare = r.u8()?;
        let steward = r.u8()?;
        let intel = r.u8()?;
        if diplo > 20 || warfare > 20 || steward > 20 || intel > 20 {
            return Err(String::from("bad leader stats in save file"));
        }
        if !(0.0..=100.0).contains(&hunger) || xp < 0.0 || level == 0 || level > 30 {
            return Err(String::from("bad creature growth in save file"));
        }
        if x < -0.5 || y < -0.5 || x > world_w() as f32 + 0.5 || y > world_h() as f32 + 0.5 {
            return Err(String::from("creature outside the world in save file"));
        }
        if hp <= 0.0 || max_hp <= 0.0 || age < 0.0 || lifespan < 0.0 {
            return Err(String::from("bad creature stats in save file"));
        }
        if kingdom as usize >= kingdoms.len() {
            return Err(String::from("creature has a bad kingdom in save file"));
        }
        if kingdom != 0 && !kingdoms[kingdom as usize].alive {
            return Err(String::from("creature serves a dead kingdom"));
        }
        if city != NO_CITY && city >= cities.len() {
            return Err(String::from("creature has a bad city in save file"));
        }
        creatures.push(Creature {
            id,
            kind,
            x,
            y,
            hp,
            max_hp,
            age,
            lifespan,
            kingdom,
            city,
            role,
            tx,
            ty,
            think,
            attack_cd,
            breed_cd,
            infected,
            weapon,
            gear,
            traits,
            burning,
            bleeding,
            poisoned,
            stunned,
            blessed,
            name,
            gender,
            hunger,
            xp,
            level,
            clan,
            culture,
            religion,
            language,
            favorite,
            parent_a,
            parent_b,
            partner,
            family,
            subspecies,
            phenotype,
            generation,
            diplo,
            warfare,
            steward,
            intel,
        });
    }

    let mut ids: Vec<u64> = creatures.iter().map(|c| c.id).collect();
    ids.sort_unstable();
    let id_count = ids.len();
    ids.dedup();
    if ids.len() != id_count || ids.last().map_or(false, |&m| next_creature_id <= m) {
        return Err(String::from("bad creature id in save file"));
    }

    let war_count = r.u32()? as usize;
    if war_count > 128 {
        return Err(String::from("bad war count in save file"));
    }
    let mut wars = Vec::with_capacity(war_count);
    for _ in 0..war_count {
        let a = r.u16()?;
        let b = r.u16()?;
        let war_time = r.f32()?;
        let length = r.f32()?;
        if a == 0
            || b == 0
            || a == b
            || a as usize >= kingdoms.len()
            || b as usize >= kingdoms.len()
            || !kingdoms[a as usize].alive
            || !kingdoms[b as usize].alive
            || war_time < 0.0
            || length <= 0.0
        {
            return Err(String::from("bad war in save file"));
        }
        wars.push(War {
            a,
            b,
            time: war_time,
            length,
        });
    }

    let cul_n = r.u32()? as usize;
    if cul_n > 4096 {
        return Err(String::from("bad culture count in save file"));
    }
    let mut cultures = Vec::with_capacity(cul_n);
    for _ in 0..cul_n {
        let id = r.u16()?;
        let alive = r.bool()?;
        let name = r.text()?;
        let race = race_from_tag(r.u8()?)?;
        let traits = r.u16()?;
        let knowledge = r.f32()?;
        let level = r.u8()?;
        if level == 0 || level > 20 || !(0.0..=1_000_000.0).contains(&knowledge) {
            return Err(String::from("bad culture in save file"));
        }
        cultures.push(Culture {
            id,
            alive,
            name,
            race,
            traits,
            knowledge,
            level,
        });
    }
    let rel_n = r.u32()? as usize;
    if rel_n > 4096 {
        return Err(String::from("bad religion count in save file"));
    }
    let mut religions = Vec::with_capacity(rel_n);
    for _ in 0..rel_n {
        let id = r.u16()?;
        let alive = r.bool()?;
        let name = r.text()?;
        let race = race_from_tag(r.u8()?)?;
        let traits = r.u16()?;
        let knowledge = r.f32()?;
        let level = r.u8()?;
        if level == 0 || level > 20 || !(0.0..=1_000_000.0).contains(&knowledge) {
            return Err(String::from("bad religion in save file"));
        }
        religions.push(Religion {
            id,
            alive,
            name,
            race,
            traits,
            knowledge,
            level,
        });
    }
    let lang_n = r.u32()? as usize;
    if lang_n > 4096 {
        return Err(String::from("bad language count in save file"));
    }
    let mut languages = Vec::with_capacity(lang_n);
    for _ in 0..lang_n {
        let id = r.u16()?;
        let alive = r.bool()?;
        let name = r.text()?;
        let race = race_from_tag(r.u8()?)?;
        let traits = r.u16()?;
        let knowledge = r.f32()?;
        let level = r.u8()?;
        if level == 0 || level > 20 || !(0.0..=1_000_000.0).contains(&knowledge) {
            return Err(String::from("bad language in save file"));
        }
        languages.push(Language {
            id,
            alive,
            name,
            race,
            traits,
            knowledge,
            level,
        });
    }
    let clan_n = r.u32()? as usize;
    if clan_n > 4096 {
        return Err(String::from("bad clan count in save file"));
    }
    let mut clans = Vec::with_capacity(clan_n);
    for _ in 0..clan_n {
        let id = r.u16()?;
        let alive = r.bool()?;
        let name = r.text()?;
        let race = race_from_tag(r.u8()?)?;
        let king = r.u16()?;
        let level = r.u8()?;
        let prestige = r.f32()?;
        if level == 0 || level > 30 || !(0.0..=1_000_000.0).contains(&prestige) {
            return Err(String::from("bad clan in save file"));
        }
        clans.push(Clan {
            id,
            alive,
            name,
            race,
            king,
            level,
            prestige,
        });
    }
    let fam_n = r.u32()? as usize;
    if fam_n > MAX_FAMILIES {
        return Err(String::from("bad family count in save file"));
    }
    let mut families = Vec::with_capacity(fam_n);
    for _ in 0..fam_n {
        let id = r.u16()?;
        let alive = r.bool()?;
        let name = r.text()?;
        let kind = kind_from_tag(r.u8()?)?;
        let subspecies = r.u16()?;
        let color = r.u32()?;
        let founder_a = r.text()?;
        let founder_b = r.text()?;
        let origin_a = r.u16()?;
        let origin_b = r.u16()?;
        let head_a = r.u64()?;
        let head_b = r.u64()?;
        let founded = r.f32()?;
        if id == 0
            || name.is_empty()
            || name.chars().count() > 64
            || founder_a.chars().count() > 64
            || founder_b.chars().count() > 64
            || origin_a as usize > fam_n
            || origin_b as usize > fam_n
            || head_a >= next_creature_id
            || head_b >= next_creature_id
            || !founded.is_finite()
            || founded < 0.0
        {
            return Err(String::from("bad family in save file"));
        }
        families.push(Family {
            id,
            alive,
            name,
            kind,
            subspecies,
            color,
            founder_a,
            founder_b,
            origin_a,
            origin_b,
            head_a,
            head_b,
            founded,
        });
    }
    let sub_n = r.u32()? as usize;
    if sub_n > MAX_SUBSPECIES {
        return Err(String::from("bad subspecies count in save file"));
    }
    let mut subspecies_list = Vec::with_capacity(sub_n);
    for _ in 0..sub_n {
        let id = r.u16()?;
        let alive = r.bool()?;
        let name = r.text()?;
        let kind = kind_from_tag(r.u8()?)?;
        let parent = r.u16()?;
        let phenotypes = r.u32()?;
        let bits_lo = r.u64()?;
        let bits_hi = r.u64()?;
        let bits = ((bits_hi as u128) << 64) | bits_lo as u128;
        let birth_traits = TraitMask::from_bits(bits);
        let color = r.u32()?;
        let births = r.u32()?;
        let level = r.u8()?;
        if id == 0
            || name.is_empty()
            || name.chars().count() > 64
            || phenotypes & !0xFFFF != 0
            || bits & !TRAIT_BITS != 0
            || parent >= id
            || level == 0
            || level > 5
            || births > 100_000
        {
            return Err(String::from("bad subspecies in save file"));
        }
        subspecies_list.push(Subspecies {
            id,
            alive,
            name,
            kind,
            parent,
            phenotypes,
            birth_traits,
            color,
            births,
            level,
        });
    }
    let fallen_n = r.u32()? as usize;
    if fallen_n > 2048 {
        return Err(String::from("bad fallen count in save file"));
    }
    let mut fallen = Vec::with_capacity(fallen_n);
    for _ in 0..fallen_n {
        let id = r.u64()?;
        let name = r.text()?;
        let kind = kind_from_tag(r.u8()?)?;
        let gender = gender_from_tag(r.u8()?)?;
        let generation = r.u16()?;
        let parent_a = r.u64()?;
        let parent_b = r.u64()?;
        let family = r.u16()?;
        let subspecies = r.u16()?;
        let phenotype = r.u8()?;
        let died_at = r.f32()?;
        if id == 0
            || id >= next_creature_id
            || name.chars().count() > 64
            || generation > 999
            || family as usize > fam_n
            || subspecies as usize > sub_n
            || phenotype as usize >= PHENOTYPE_COUNT
            || !died_at.is_finite()
            || died_at < 0.0
        {
            return Err(String::from("bad fallen creature in save file"));
        }
        fallen.push(Fallen {
            id,
            name,
            kind,
            gender,
            generation,
            parent_a,
            parent_b,
            family,
            subspecies,
            phenotype,
            died_at,
        });
    }
    let al_n = r.u32()? as usize;
    if al_n > 1024 {
        return Err(String::from("bad alliance count in save file"));
    }
    let mut alliances = Vec::with_capacity(al_n);
    for _ in 0..al_n {
        let id = r.u16()?;
        let alive = r.bool()?;
        let name = r.text()?;
        let mn = r.u16()? as usize;
        if mn > 64 {
            return Err(String::from("bad alliance in save file"));
        }
        let mut members = Vec::with_capacity(mn);
        for _ in 0..mn {
            let m = r.u16()?;
            if m == 0 || m as usize >= kingdoms.len() {
                return Err(String::from("bad alliance member in save file"));
            }
            members.push(m);
        }
        alliances.push(Alliance {
            id,
            alive,
            name,
            members,
        });
    }
    let rels_n = r.u32()? as usize;
    if rels_n > 256 {
        return Err(String::from("bad relation count in save file"));
    }
    let mut relations = Vec::with_capacity(rels_n);
    for _ in 0..rels_n {
        let a = r.u16()?;
        let b = r.u16()?;
        let value = r.f32()?;
        if a == 0
            || b == 0
            || a == b
            || a as usize >= kingdoms.len()
            || b as usize >= kingdoms.len()
            || !(-100.0..=100.0).contains(&value)
        {
            return Err(String::from("bad relation in save file"));
        }
        relations.push(Relation { a, b, value });
    }
    let bomb_n = r.u32()? as usize;
    if bomb_n > 64 {
        return Err(String::from("bad bomb count in save file"));
    }
    let mut bombs = Vec::with_capacity(bomb_n);
    for _ in 0..bomb_n {
        let x = r.f32()?;
        let y = r.f32()?;
        let timer = r.f32()?;
        let kind = r.u8()?;
        let power = r.f32()?;
        if !(0.0..=world_w() as f32).contains(&x)
            || !(0.0..=world_h() as f32).contains(&y)
            || !(-1.0..=30.0).contains(&timer)
            || kind > 9
            || !(0.0..=60.0).contains(&power)
        {
            return Err(String::from("bad bomb in save file"));
        }
        bombs.push(PendingBomb {
            x,
            y,
            timer,
            kind,
            power,
        });
    }
    let hist_n = r.u32()? as usize;
    if hist_n > 500 {
        return Err(String::from("bad history count in save file"));
    }
    let mut history = Vec::with_capacity(hist_n);
    for _ in 0..hist_n {
        let text = r.text()?;
        let color = r.u32()?;
        history.push(LogEntry { text, color });
    }
    let fav_n = r.u32()? as usize;
    if fav_n > 512 {
        return Err(String::from("bad favorites in save file"));
    }
    let mut fav_items = Vec::with_capacity(fav_n);
    for _ in 0..fav_n {
        let it = r.u16()?;
        if it as usize >= crate::items::items().len() {
            return Err(String::from("bad favorite item in save file"));
        }
        fav_items.push(it);
    }
    let boat_n = r.u32()? as usize;
    if boat_n > 256 {
        return Err(String::from("bad boats in save file"));
    }
    let mut boats = Vec::with_capacity(boat_n);
    for _ in 0..boat_n {
        let id = r.u16()?;
        let kind = match r.u8()? {
            0 => BoatKind::Fishing,
            1 => BoatKind::Trade,
            2 => BoatKind::Transport,
            _ => return Err(String::from("bad boat in save file")),
        };
        let kingdom = r.u16()?;
        let city = r.u32()? as usize;
        let x = r.f32()?;
        let y = r.f32()?;
        let tx = r.f32()?;
        let ty = r.f32()?;
        let timer = r.f32()?;
        let mission = r.u8()?;
        let target_city = r.u16()? as i16;
        if kingdom as usize >= kingdoms.len()
            || city >= cities.len()
            || missions_bad(mission)
            || x < -0.5
            || y < -0.5
            || x > world_w() as f32 + 0.5
            || y > world_h() as f32 + 0.5
            || tx < -0.5
            || ty < -0.5
            || tx > world_w() as f32 + 0.5
            || ty > world_h() as f32 + 0.5
            || !(0.0..=1000.0).contains(&timer)
        {
            return Err(String::from("bad boat in save file"));
        }
        if target_city >= 0 && target_city as usize >= cities.len() {
            return Err(String::from("bad boat target in save file"));
        }
        boats.push(Boat {
            id,
            kind,
            kingdom,
            city,
            x,
            y,
            tx,
            ty,
            timer,
            mission,
            target_city,
            path: Vec::new(),
        });
    }
    let plot_n = r.u32()? as usize;
    if plot_n > 64 {
        return Err(String::from("bad plots in save file"));
    }
    let mut plots = Vec::with_capacity(plot_n);
    for _ in 0..plot_n {
        let id = r.u16()?;
        let kind_b = r.u8()?;
        if kind_b > 29 {
            return Err(String::from("bad plot kind in save file"));
        }
        let kind = PlotKind::from_tag(kind_b);
        let kingdom = r.u16()?;
        let actor = r.u64()?;
        let target = r.u16()?;
        let city_raw = r.u32()?;
        let city = if city_raw == u32::MAX {
            usize::MAX
        } else {
            city_raw as usize
        };
        let progress = r.f32()?;
        let need = r.f32()?;
        let text = r.text()?;
        if kingdom as usize >= kingdoms.len()
            || target as usize >= kingdoms.len()
            || (city != usize::MAX && city >= cities.len())
            || progress < 0.0
            || need <= 0.0
            || need > 1000.0
        {
            return Err(String::from("bad plot in save file"));
        }
        plots.push(Plot {
            id,
            kind,
            kingdom,
            actor,
            target,
            city,
            progress,
            need,
            text,
        });
    }

    // Version 8: weather, building damage, armies, bandits and sound setting.
    let weather_raw = r.u8()?;
    if weather_raw > 3 {
        return Err(String::from("bad weather in save file"));
    }
    let weather = Weather::from_tag(weather_raw);
    let weather_timer = r.f32()?;
    if !(0.0..=1000.0).contains(&weather_timer) {
        return Err(String::from("bad weather timer in save file"));
    }
    let sound_on = r.bool()?;
    let army_seq = r.u16()?;
    let bandit_seq = r.u16()?;
    let bandit_timer = r.f32()?;
    let rebel_timer = r.f32()?;
    if !(0.0..=1000.0).contains(&bandit_timer) || !(0.0..=1000.0).contains(&rebel_timer) {
        return Err(String::from("bad event timer in save file"));
    }
    let nn = world_w() * world_h();
    let mut damage = Vec::with_capacity(nn);
    for _ in 0..nn {
        let d = r.u8()?;
        if d > 3 {
            return Err(String::from("bad building damage in save file"));
        }
        damage.push(d);
    }
    let army_n = r.u32()? as usize;
    if army_n > 64 {
        return Err(String::from("bad armies in save file"));
    }
    let mut armies = Vec::with_capacity(army_n);
    for _ in 0..army_n {
        let id = r.u16()?;
        let kingdom = r.u16()?;
        let city = r.u32()? as usize;
        let target_city = r.u16()? as i16;
        let target_kingdom = r.u16()?;
        let x = r.f32()?;
        let y = r.f32()?;
        let tx = r.f32()?;
        let ty = r.f32()?;
        let soldiers = r.u16()?;
        let loss = r.f32()?;
        let timer = r.f32()?;
        let phase = r.u8()?;
        let name = r.text()?;
        let captain = r.u64()?;
        let banner = r.u8()?;
        if name.is_empty()
            || name.chars().count() > 64
            || banner > 5
            || (captain != 0 && captain >= next_creature_id)
        {
            return Err(String::from("bad army leader in save file"));
        }
        if kingdom as usize >= kingdoms.len()
            || !kingdoms[kingdom as usize].alive
            || city >= cities.len()
            || phase > 3
            || soldiers == 0
            || soldiers > 200
            || x < -1.0
            || y < -1.0
            || x > world_w() as f32 + 1.0
            || y > world_h() as f32 + 1.0
            || tx < -1.0
            || ty < -1.0
            || tx > world_w() as f32 + 1.0
            || ty > world_h() as f32 + 1.0
            || !loss.is_finite()
            || !timer.is_finite()
            || target_kingdom as usize >= kingdoms.len()
        {
            return Err(String::from("bad army in save file"));
        }
        if target_city >= 0 && target_city as usize >= cities.len() {
            return Err(String::from("bad army target in save file"));
        }
        armies.push(Army {
            id,
            kingdom,
            city,
            target_city,
            target_kingdom,
            x,
            y,
            tx,
            ty,
            soldiers,
            loss,
            timer,
            phase,
            name,
            captain,
            banner,
        });
    }
    let bandit_n = r.u32()? as usize;
    if bandit_n > 32 {
        return Err(String::from("bad bandits in save file"));
    }
    let mut bandits = Vec::with_capacity(bandit_n);
    for _ in 0..bandit_n {
        let id = r.u16()?;
        let x = r.f32()?;
        let y = r.f32()?;
        let members = r.u16()?;
        let hp = r.f32()?;
        let timer = r.f32()?;
        if x < 0.0
            || y < 0.0
            || x > world_w() as f32
            || y > world_h() as f32
            || members == 0
            || members > 100
            || !hp.is_finite()
            || hp <= 0.0
            || !timer.is_finite()
        {
            return Err(String::from("bad bandit camp in save file"));
        }
        bandits.push(BanditCamp {
            id,
            x,
            y,
            members,
            hp,
            timer,
        });
    }

    // Version 9: half speed, volume and the history graph samples.
    let slow = r.bool()?;
    let volume_raw = r.u8()?;
    if volume_raw > 3 {
        return Err(String::from("bad volume in save file"));
    }
    let volume = volume_raw;
    let history_timer = r.f32()?;
    if !(0.0..=SAMPLE_EVERY + 1.0).contains(&history_timer) {
        return Err(String::from("bad history timer in save file"));
    }
    let smp_n = r.u32()? as usize;
    if smp_n > MAX_SAMPLES {
        return Err(String::from("bad history samples in save file"));
    }
    let mut samples = Vec::with_capacity(smp_n);
    for _ in 0..smp_n {
        let pop = r.u32()?;
        let wars = r.u16()?;
        let gold = r.u32()?;
        samples.push(Sample { pop, wars, gold });
    }

    // Version 10: individual trees and their growth progress.
    let tree_timer = r.f32()?;
    if !(0.0..=4.0).contains(&tree_timer) {
        return Err(String::from("bad tree timer in save file"));
    }
    let trees = r.bytes(nn)?;
    let tree_grow = r.bytes(nn)?;
    for &code in &trees {
        if (code & 0x3F) > TREE_SPECIES || (code >> 6) > 2 {
            return Err(String::from("bad tree in save file"));
        }
    }
    // Version 12: building tiers, construction sites and abandoned timers.
    let tier = r.bytes(nn)?;
    let site_target = r.bytes(nn)?;
    let site_progress = r.bytes(nn)?;
    let decay = r.bytes(nn)?;
    let cloud_n = r.u32()? as usize;
    if cloud_n > 64 {
        return Err(String::from("bad clouds in save file"));
    }
    let mut clouds = Vec::with_capacity(cloud_n);
    for _ in 0..cloud_n {
        let kind = CloudKind::from_tag(r.u8()?).ok_or_else(|| String::from("bad cloud kind in save file"))?;
        let x = r.f32()?;
        let y = r.f32()?;
        let radius = r.f32()?;
        let vx = r.f32()?;
        let acc = r.f32()?;
        if !x.is_finite() || !y.is_finite() || !radius.is_finite() || !vx.is_finite() || !acc.is_finite() {
            return Err(String::from("bad cloud in save file"));
        }
        clouds.push(Cloud { kind, x, y, r: radius, vx, acc });
    }
    for k in 0..nn {
        if tier[k] > 2 || Structure::from_tag(site_target[k]).is_none() || site_progress[k] > 100 {
            return Err(String::from("bad building state in save file"));
        }
    }

    if r.remaining() != 0 {
        return Err(String::from("extra data at the end of the save file"));
    }

    for &o in &owner {
        let o = o as usize;
        if o >= kingdoms.len() || (o != 0 && !kingdoms[o].alive) {
            return Err(String::from("bad land owner in save file"));
        }
    }
    for &cg in &city_grid {
        let cg = cg as usize;
        if cg > cities.len() || (cg != 0 && !cities[cg - 1].alive) {
            return Err(String::from("bad city land in save file"));
        }
    }
    for (ci, c) in cities.iter().enumerate() {
        if c.alive {
            if c.kingdom == 0
                || c.kingdom as usize >= kingdoms.len()
                || !kingdoms[c.kingdom as usize].alive
            {
                return Err(String::from("city has a bad kingdom in save file"));
            }
            let center = c.cy * world_w() + c.cx;
            if ci + 1 > u16::MAX as usize
                || structure[center] != Structure::TownHall
                || city_grid[center] as usize != ci + 1
                || owner[center] != c.kingdom
            {
                return Err(String::from("city center is damaged in save file"));
            }
        }
    }
    for cr in &creatures {
        if cr.kind.is_person() && cr.kingdom != 0 && cr.city != NO_CITY {
            if !cities[cr.city].alive || cities[cr.city].kingdom != cr.kingdom {
                return Err(String::from("creature city is damaged in save file"));
            }
        }
    }
    let ok_idx = |v: u16, n: usize| v == 0 || (v as usize) < n;
    for k in &kingdoms {
        if !ok_idx(k.culture, cultures.len())
            || !ok_idx(k.religion, religions.len())
            || !ok_idx(k.language, languages.len())
            || !ok_idx(k.clan, clans.len())
        {
            return Err(String::from("kingdom has bad culture in save file"));
        }
    }
    for c in &cities {
        if !ok_idx(c.culture, cultures.len())
            || !ok_idx(c.religion, religions.len())
            || !ok_idx(c.language, languages.len())
        {
            return Err(String::from("city has bad culture in save file"));
        }
    }
    for cr in &creatures {
        if !ok_idx(cr.clan, clans.len())
            || !ok_idx(cr.culture, cultures.len())
            || !ok_idx(cr.religion, religions.len())
            || !ok_idx(cr.language, languages.len())
            || (cr.family != 0 && cr.family as usize > families.len())
            || (cr.subspecies != 0 && cr.subspecies as usize > subspecies_list.len())
        {
            return Err(String::from("creature has bad culture in save file"));
        }
    }
    for f in &families {
        if (f.subspecies != 0 && f.subspecies as usize > subspecies_list.len())
            || (f.origin_a != 0 && f.origin_a as usize > families.len())
            || (f.origin_b != 0 && f.origin_b as usize > families.len())
        {
            return Err(String::from("family has bad link in save file"));
        }
    }

    Ok(Game {
        seed,
        terrain,
        structure,
        fire,
        lava_ttl,
        owner,
        city_grid,
        kingdoms,
        cities,
        creatures,
        wars,
        particles: Vec::new(),
        texts: Vec::new(),
        bolts: Vec::new(),
        log: Vec::new(),
        time,
        speed,
        tick_count,
        shake: 0.0,
        rng: Rng::from_state(rng_state),
        econ_timer,
        diplo_timer,
        next_creature_id,
        laws,
        age,
        age_timer,
        age_auto,
        cultures,
        religions,
        languages,
        clans,
        families,
        subspecies: subspecies_list,
        fallen,
        alliances,
        relations,
        history,
        bombs,
        disaster_timer,
        event_timer,
        show_names,
        show_tint,
        show_night,
        opts,
        layer,
        fav_items,
        ore,
        relic,
        boats,
        clouds,
        plots,
        print_terrain,
        boat_seq,
        plot_seq,
        meta_timer,
        extra_timer,
        armies,
        bandits,
        weather,
        weather_timer,
        damage,
        sound_on,
        sfx: Vec::new(),
        army_seq,
        bandit_seq,
        bandit_timer,
        rebel_timer,
        slow,
        volume,
        thoughts: Vec::new(),
        thought_timer: 1.5,
        samples,
        history_timer,
        trees,
        tree_grow,
        tree_timer,
        tier,
        site_target,
        site_progress,
        decay,
    })
}

fn missions_bad(m: u8) -> bool {
    m > 3
}

pub fn save_game(game: &Game, path: &Path) -> Result<(), String> {
    let payload = encode_game(game)?;
    let checksum = checksum32(&payload);
    let mut file = Vec::with_capacity(HEADER_LEN + payload.len());
    file.extend_from_slice(MAGIC);
    file.extend_from_slice(&VERSION.to_le_bytes());
    file.extend_from_slice(&checksum.to_le_bytes());
    file.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    file.extend_from_slice(&payload);

    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|e| format!("{e}"))?;
        }
    }
    let mut tmp = path.as_os_str().to_os_string();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    fs::write(&tmp, &file).map_err(|e| format!("{e}"))?;
    if let Err(e) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("{e}"));
    }
    Ok(())
}

pub fn load_game(path: &Path) -> Result<Game, String> {
    let meta = fs::metadata(path).map_err(|e| format!("{e}"))?;
    if meta.len() > MAX_SAVE_BYTES {
        return Err(String::from("save file is too large"));
    }
    let bytes = fs::read(path).map_err(|e| format!("{e}"))?;
    if bytes.len() < HEADER_LEN || &bytes[0..8] != MAGIC {
        return Err(String::from("not a Rust Box save file"));
    }
    let version = u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]);
    if version != VERSION {
        return Err(format!("unsupported save version {version}"));
    }
    let checksum = u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]);
    let len = u32::from_le_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]) as usize;
    if bytes.len() != HEADER_LEN + len {
        return Err(String::from("save file length is wrong"));
    }
    let payload = &bytes[HEADER_LEN..];
    if checksum32(payload) != checksum {
        return Err(String::from("save file checksum is wrong"));
    }
    decode_game(payload)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn test_path(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        std::env::temp_dir().join(format!(
            "rust_box_save_test_{}_{}_{}.rbx",
            std::process::id(),
            tag,
            nanos
        ))
    }

    #[test]
    fn evolved_races_round_trip() {
        for r in Race::ALL {
            assert_eq!(race_from_tag(race_tag(r)).unwrap(), r);
        }
        for (_, evo) in crate::species::EVOLUTIONS {
            let r = Race::Evolved(evo);
            assert_eq!(race_from_tag(race_tag(r)).unwrap(), r);
        }
        assert!(race_from_tag(250).is_err());
        for r in Race::ALL {
            assert!(race_from_tag(4 + r.kind().tag()).is_err());
        }
    }

    #[test]
    fn round_trip_continues_deterministically() {
        let _guard = crate::world::lock_test_world();
        let mut g = Game::new(4242);
        for _ in 0..650 {
            g.tick(SIM_STEP);
        }
        // Leave terrain edits, fire, lava and a damaged city in the save.
        let (cx, cy) = g
            .cities
            .iter()
            .find(|c| c.alive)
            .map(|c| (c.cx as f32 + 0.5, c.cy as f32 + 0.5))
            .unwrap();
        let (fx, fy) = g
            .cities
            .iter()
            .filter(|c| c.alive)
            .nth(1)
            .map(|c| (c.cx as f32 + 0.5, c.cy as f32 + 0.5))
            .unwrap_or((cx, cy));
        g.apply_tool(Tool::Raise, 20.5, 20.5, 4);
        g.apply_tool(Tool::Forest, 30.5, 30.5, 4);
        g.apply_tool(Tool::Fire, fx, fy, 4);
        g.apply_tool(Tool::Meteor, cx, cy, 3);
        assert!(g.terrain.iter().any(|t| *t == Terrain::Lava));
        assert!(g.fire.iter().any(|f| *f > 0));
        if let Some(c) = g.creatures.iter_mut().find(|c| c.kind.is_person()) {
            c.weapon = Weapon::Axe;
            c.gear = 1;
            c.bleeding = 3.0;
            c.blessed = 4.0;
            c.traits.insert(crate::traits::TraitKind::Genius);
            c.traits.insert(crate::traits::TraitKind::FireProof);
        }

        g.slow = true;
        g.volume = 1;
        g.apply_tool(Tool::DelayedTNT, cx + 2.0, cy + 2.0, 2);
        g.apply_tool(Tool::Crown, cx, cy, 3);
        g.apply_tool(Tool::Unity, cx, cy, 3);
        g.laws.toggle(Law::PopLimit100);
        g.laws.set(Law::GaiaCovenant, true);
        g.set_age(Age::Wonders);
        g.age_timer = 12.5;
        g.age_auto = false;
        g.history.push(LogEntry {
            text: String::from("A TEST ERA"),
            color: 0xF2C14E,
        });
        let ids: Vec<u16> = g
            .kingdoms
            .iter()
            .skip(1)
            .filter(|k| k.alive)
            .map(|k| k.id)
            .collect();
        if ids.len() >= 2 {
            g.add_opinion(ids[0], ids[1], 15.0);
            g.form_alliance(ids[0], ids[1]);
        }

        let path = test_path("roundtrip");
        save_game(&g, &path).expect("save failed");
        let mut loaded = load_game(&path).expect("load failed");
        let _ = fs::remove_file(&path);

        assert!(loaded.terrain.iter().any(|t| *t == Terrain::Lava));
        assert!(loaded.fire.iter().any(|f| *f > 0));
        assert!(loaded.slow);
        assert_eq!(loaded.volume, 1);
        assert!(!loaded.samples.is_empty());
        assert!(loaded.trees.iter().any(|t| *t != 0));
        assert!(loaded.terrain != Game::new(999).terrain);
        assert!(loaded.creatures.iter().any(|c| {
            c.traits.has(crate::traits::TraitKind::Genius)
                && c.traits.has(crate::traits::TraitKind::FireProof)
        }));
        assert_eq!(encode_game(&g).unwrap(), encode_game(&loaded).unwrap());
        assert_eq!(
            g.creatures.iter().map(|c| c.id).collect::<Vec<_>>(),
            loaded.creatures.iter().map(|c| c.id).collect::<Vec<_>>()
        );
        let max_id = loaded.creatures.iter().map(|c| c.id).max().unwrap_or(0);
        assert!(loaded.next_creature_id > max_id);
        for _ in 0..300 {
            g.tick(SIM_STEP);
            loaded.tick(SIM_STEP);
        }
        assert_eq!(
            encode_game(&g).unwrap(),
            encode_game(&loaded).unwrap(),
            "loaded game drifted from the original"
        );
        let after = loaded.stats();
        assert!(after.cities > 0);
        assert!(after.pop > 0);
    }

    #[test]
    fn save_overwrites_and_bad_files_are_rejected() {
        let _guard = crate::world::lock_test_world();
        let path = test_path("overwrite");
        let g1 = Game::new(11);
        let g2 = Game::new(22);
        save_game(&g1, &path).expect("save 1 failed");
        save_game(&g2, &path).expect("save 2 failed");
        let loaded = load_game(&path).expect("load failed");
        assert_eq!(loaded.seed, 22);
        let tmp = PathBuf::from(format!("{}.tmp", path.display()));
        assert!(!tmp.exists(), "temporary save file was left behind");

        let good = fs::read(&path).unwrap();
        fs::write(&path, &good[..good.len() - 1]).unwrap();
        assert!(load_game(&path).is_err(), "truncated file was accepted");
        fs::write(&path, b"not a save file at all").unwrap();
        assert!(load_game(&path).is_err(), "bad magic was accepted");

        let mut flipped = good.clone();
        let last = flipped.len() - 1;
        flipped[last] ^= 0x5A;
        fs::write(&path, &flipped).unwrap();
        assert!(load_game(&path).is_err(), "corrupt bytes were accepted");
        let _ = fs::remove_file(&path);

        assert!(load_game(&path).is_err(), "missing file was accepted");
    }

    #[test]
    fn iceberg_world_saves_and_loads() {
        let _guard = crate::world::lock_test_world();
        let opts = WorldOptions {
            size: WorldSize::Iceberg,
            ..WorldOptions::default()
        };
        let mut g = Game::new_with(576576, opts);
        assert_eq!((world_w(), world_h()), (576, 576));
        assert_eq!(g.terrain.len(), 576 * 576);
        for _ in 0..80 {
            g.tick(SIM_STEP);
        }

        let path = test_path("iceberg");
        save_game(&g, &path).expect("iceberg save failed");
        let size = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        assert!(size > 0, "iceberg save file is empty");
        assert!(
            size <= MAX_SAVE_BYTES,
            "iceberg save is too large: {size} bytes"
        );
        let mut loaded = load_game(&path).expect("iceberg load failed");
        let _ = fs::remove_file(&path);

        assert_eq!((world_w(), world_h()), (576, 576));
        assert_eq!(loaded.terrain.len(), 576 * 576);
        assert_eq!(loaded.opts.size, WorldSize::Iceberg);
        assert_eq!(loaded.seed, 576576);
        assert_eq!(encode_game(&g).unwrap(), encode_game(&loaded).unwrap());
        for _ in 0..60 {
            g.tick(SIM_STEP);
            loaded.tick(SIM_STEP);
        }
        assert_eq!(
            encode_game(&g).unwrap(),
            encode_game(&loaded).unwrap(),
            "loaded iceberg world drifted from the original"
        );
    }

    #[test]
    fn default_path_ends_with_savegame() {
        let p = default_save_path();
        assert_eq!(p.file_name().unwrap(), "savegame.rbx");
    }
}
