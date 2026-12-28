mod audio;
mod canvas;
mod font;
mod icons;
mod items;
mod mapview;
mod render;
mod rng;
mod save;
mod species;
mod traits;
mod world;

use std::num::NonZeroU32;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use softbuffer::{Context, Surface};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, OwnedDisplayHandle};
use winit::keyboard::{Key, NamedKey};
use winit::window::{CursorIcon, Fullscreen, Window, WindowId};

use audio::Audio;
use items::ALL_CATS;
use render::{
    brush_minus_rect, brush_plus_rect, creature_pick_radius, creatures_page_count, grid_cell_rect,
    items_page_count, kingdom_row_rect, kingdom_rows, law_at, layer_at, layout, laws_page_count,
    family_tree_layout, minimap_rect, nav_next_rect, nav_prev_rect, pinned_fav_rect,
    pinned_follow_rect, pinned_rename_rect, pinned_tree_rect, powers_page_count, tab_rect, tool_at, top_action, traits_page_count,
    world_age_auto_rect, world_age_rect, world_autosave_rect, world_close_rect,
    world_del_slot_rect, world_export_rect, world_help_btn_rect, world_hideui_rect,
    world_import_rect, world_law_page_rect, world_make_world_rect, world_opt_land_rect,
    world_opt_shape_rect, world_opt_size_rect, world_opt_slider_minus_rect,
    world_opt_slider_plus_rect, world_opt_template_next_rect, world_opt_template_prev_rect,
    world_panel_rect, world_realm_city_rect,
    world_realm_row_rect, world_rename_realm_rect, world_seed_rect, world_slot_rect,
    world_sound_rect, world_tab_rect, world_toggle_rect, world_volume_rect, Camera, FrameInput,
    Layout, SidebarTab, Toast, TopAction, WorldTab, GRID_PER_PAGE, PREVIEW_H, PREVIEW_W,
    WORLD_TABS,
};
use traits::{TraitKind, ALL_TRAITS};
use world::{
    CreatureKind, Game, ItemResult, LandLevel, LogEntry, Tool, TraitResult, WorldOptions,
    WorldShape, WorldSize, WorldTemplate, ALL_AGES, ALL_LAWS, ALL_LAYERS, ALL_SPECIES, SLIDER_COUNT, LOG_GOLD, LOG_GOOD,
    LOG_INFO, LOG_WAR, SFX_CLICK, SFX_SAVE, SIM_STEP, world_h, world_w,
};

const FRAME_MS: u64 = 33;
const DEFAULT_W: f64 = 1560.0;
const DEFAULT_H: f64 = 910.0;
const MIN_W: f64 = 1320.0;
const MIN_H: f64 = 840.0;

#[derive(Default, Clone, Copy)]
struct Hover {
    hover_tool: Option<Tool>,
    hover_top: Option<TopAction>,
    brush_hover: u8,
    mouse_in_map: bool,
    hover_world: Option<(i32, i32)>,
}

#[derive(Clone, Copy)]
enum RenameTarget {
    Creature(u64),
    City(usize),
    Kingdom(u16),
}

impl RenameTarget {
    fn title(self) -> &'static str {
        match self {
            RenameTarget::Creature(_) => "RENAME CREATURE",
            RenameTarget::City(_) => "RENAME CITY",
            RenameTarget::Kingdom(_) => "RENAME KINGDOM",
        }
    }
}

/// Pick a file with zenity. Returns None when the user cancels.
/// When zenity is missing, the fixed export file is used.
fn pick_file(save: bool) -> Option<PathBuf> {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default();
    let start = home.join("rust_box_export.rbx");
    let mut cmd = std::process::Command::new("zenity");
    cmd.arg("--file-selection");
    if save {
        cmd.arg("--save");
    }
    cmd.arg(format!(
        "--title={}",
        if save { "Export Save" } else { "Import Save" }
    ));
    cmd.arg(format!("--filename={}", start.display()));
    match cmd.output() {
        Ok(out) if out.status.success() => {
            let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if s.is_empty() {
                None
            } else {
                Some(PathBuf::from(s))
            }
        }
        Ok(_) => None,
        Err(_) => Some(save::export_path()),
    }
}

struct App {
    // Field order matters for drop order: window and surface before the display context.
    window: Option<Arc<Window>>,
    surface: Option<Surface<OwnedDisplayHandle, Arc<Window>>>,
    context: Option<Context<OwnedDisplayHandle>>,
    scale: f32,
    size: (u32, u32),
    surface_size: (u32, u32),
    cursor: Option<(f32, f32)>,
    left_down: bool,
    cam: Camera,
    panning: bool,
    pan_last: Option<(f32, f32)>,
    pan_left: bool,
    pan_right: bool,
    pan_up: bool,
    pan_down: bool,
    selected: Option<Tool>,
    brush: i32,
    last_speed: u32,
    game: Game,
    last_frame: Instant,
    anim_time: f32,
    sim_accum: f32,
    paint_timer: f32,
    toast: Option<Toast>,
    seed_counter: u32,
    pinned: Option<u64>,
    pin_lost: f32,
    family_tree_open: bool,
    tab: SidebarTab,
    selected_species: Option<CreatureKind>,
    selected_item: Option<usize>,
    species_page: usize,
    item_cat: usize,
    item_page: usize,
    selected_trait: Option<TraitKind>,
    trait_page: usize,
    powers_page: usize,
    world_open: bool,
    world_tab: WorldTab,
    selected_kingdom: Option<u16>,
    laws_page: usize,
    new_opts: WorldOptions,
    slot: usize,
    autosave_on: bool,
    autosave_timer: f32,
    hide_ui: bool,
    help_open: bool,
    audio: Option<Audio>,
    fullscreen: bool,
    seed_input: String,
    seed_editing: bool,
    del_armed: bool,
    follow: bool,
    rename: Option<RenameTarget>,
    rename_input: String,
    preview: Option<(u32, WorldOptions, Vec<u32>)>,
}

fn fresh_seed(counter: u32) -> u32 {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x1234_5678);
    let s = (nanos as u32) ^ ((nanos >> 32) as u32) ^ counter.wrapping_mul(0x9E37_79B9);
    if s == 0 {
        1
    } else {
        s
    }
}

impl App {
    fn new(context: Context<OwnedDisplayHandle>, seed: u32) -> Self {
        let mut app = Self {
            window: None,
            surface: None,
            context: Some(context),
            scale: 1.0,
            size: (0, 0),
            surface_size: (0, 0),
            cursor: None,
            left_down: false,
            cam: Camera::default(),
            panning: false,
            pan_last: None,
            pan_left: false,
            pan_right: false,
            pan_up: false,
            pan_down: false,
            selected: Some(Tool::Raise),
            brush: 3,
            last_speed: 1,
            game: Game::new(seed),
            last_frame: Instant::now(),
            anim_time: 0.0,
            sim_accum: 0.0,
            paint_timer: 0.0,
            toast: None,
            seed_counter: 1,
            pinned: None,
            pin_lost: 0.0,
            family_tree_open: false,
            tab: SidebarTab::Powers,
            selected_species: None,
            selected_item: None,
            species_page: 0,
            item_cat: 0,
            item_page: 0,
            selected_trait: None,
            trait_page: 0,
            powers_page: 0,
            world_open: false,
            world_tab: WorldTab::Laws,
            selected_kingdom: None,
            laws_page: 0,
            new_opts: WorldOptions::default(),
            slot: 0,
            autosave_on: true,
            autosave_timer: 0.0,
            hide_ui: false,
            help_open: false,
            audio: None,
            fullscreen: false,
            seed_input: String::new(),
            seed_editing: false,
            del_armed: false,
            follow: false,
            rename: None,
            rename_input: String::new(),
            preview: None,
        };
        app.audio = Some(Audio::new(app.game.sound_on, app.game.volume));
        app.drain_logs();
        app
    }

    fn toggle_fullscreen(&mut self) {
        let Some(w) = &self.window else {
            return;
        };
        self.fullscreen = !self.fullscreen;
        if self.fullscreen {
            w.set_fullscreen(Some(Fullscreen::Borderless(None)));
        } else {
            w.set_fullscreen(None);
        }
    }

    fn toggle_sound(&mut self) {
        self.game.sound_on = !self.game.sound_on;
        let on = self.game.sound_on;
        if let Some(au) = &mut self.audio {
            au.set_enabled(on);
        }
        self.show_toast(if on { "SOUND ON" } else { "SOUND OFF" }, LOG_INFO);
    }

    fn cycle_volume(&mut self) {
        self.game.volume = (self.game.volume + 1) % 4;
        let v = self.game.volume;
        if let Some(au) = &mut self.audio {
            au.set_volume(v);
        }
        let name = ["LOW", "MED", "HIGH", "MAX"][v as usize];
        self.show_toast(&format!("VOLUME {}", name), LOG_INFO);
    }

    fn start_rename(&mut self, target: RenameTarget) {
        let current = match target {
            RenameTarget::Creature(id) => self
                .game
                .creature_by_id(id)
                .map(|c| c.name.clone())
                .unwrap_or_default(),
            RenameTarget::City(ci) => self
                .game
                .cities
                .get(ci)
                .map(|c| c.name.clone())
                .unwrap_or_default(),
            RenameTarget::Kingdom(k) => self
                .game
                .kingdoms
                .get(k as usize)
                .map(|c| c.name.clone())
                .unwrap_or_default(),
        };
        self.rename_input = current;
        self.rename = Some(target);
        self.seed_editing = false;
        self.left_down = false;
    }

    fn confirm_rename(&mut self) {
        let Some(target) = self.rename.take() else {
            return;
        };
        let name = self.rename_input.trim().to_string();
        self.rename_input.clear();
        if name.is_empty() {
            self.show_toast("NAME IS EMPTY - NOT CHANGED", LOG_INFO);
            return;
        }
        let ok = match target {
            RenameTarget::Creature(id) => self.game.rename_creature(id, &name),
            RenameTarget::City(ci) => self.game.rename_city(ci, &name),
            RenameTarget::Kingdom(k) => self.game.rename_kingdom(k, &name),
        };
        if ok {
            self.show_toast("NAME CHANGED", LOG_GOLD);
        } else {
            self.show_toast("COULD NOT RENAME", LOG_WAR);
        }
    }

    fn export_world(&mut self) {
        let Some(path) = pick_file(true) else {
            return;
        };
        match save::save_game(&self.game, &path) {
            Ok(()) => {
                self.play_sfx(SFX_SAVE);
                self.show_toast("WORLD EXPORTED", LOG_GOOD);
            }
            Err(_) => self.show_toast("EXPORT FAILED - COULD NOT WRITE FILE", LOG_WAR),
        }
    }

    fn import_world(&mut self) {
        let Some(path) = pick_file(false) else {
            return;
        };
        match save::load_game(&path) {
            Ok(mut g) => {
                g.fav_items_clean();
                if g.speed > 0 {
                    self.last_speed = g.speed;
                }
                self.game = g;
                self.left_down = false;
                self.panning = false;
                self.pan_last = None;
                self.sim_accum = 0.0;
                self.paint_timer = 0.0;
                self.cam = Camera::default();
                self.toast = None;
                self.pinned = None;
                self.pin_lost = 0.0;
                self.family_tree_open = false;
                self.follow = false;
                self.rename = None;
                self.rename_input.clear();
                self.selected_species = None;
                self.selected_item = None;
                self.selected_trait = None;
                self.world_open = false;
                self.selected_kingdom = None;
                self.new_opts = self.game.opts;
                let snd = self.game.sound_on;
                let vol = self.game.volume;
                if let Some(au) = &mut self.audio {
                    au.set_enabled(snd);
                    au.set_volume(vol);
                }
                self.play_sfx(SFX_SAVE);
                self.show_toast("WORLD IMPORTED", LOG_GOLD);
            }
            Err(_) => self.show_toast("IMPORT FAILED - NOT A VALID SAVE", LOG_WAR),
        }
    }

    fn play_sfx(&mut self, id: u8) {
        if let Some(au) = &mut self.audio {
            au.play(id);
        }
    }

    fn drain_sfx(&mut self) {
        if self.game.sfx.is_empty() {
            return;
        }
        let list = std::mem::take(&mut self.game.sfx);
        if let Some(au) = &mut self.audio {
            for id in list {
                au.play(id);
            }
        }
    }

    fn new_world(&mut self) {
        let typed = self.seed_input.trim().parse::<u32>().ok();
        let seed = match typed {
            Some(v) if v != 0 => v,
            _ => {
                let s = fresh_seed(self.seed_counter);
                self.seed_counter = self.seed_counter.wrapping_add(1);
                s
            }
        };
        let sound = self.game.sound_on;
        let volume = self.game.volume;
        self.game = Game::new_with(seed, self.new_opts);
        self.game.sound_on = sound;
        self.game.volume = volume;
        self.follow = false;
        self.rename = None;
        self.rename_input.clear();
        self.left_down = false;
        self.cam = Camera::default();
        self.panning = false;
        self.pan_last = None;
        self.pan_left = false;
        self.pan_right = false;
        self.pan_up = false;
        self.pan_down = false;
        self.sim_accum = 0.0;
        self.paint_timer = 0.0;
        self.toast = None;
        self.pinned = None;
        self.pin_lost = 0.0;
        self.family_tree_open = false;
        self.selected_species = None;
        self.selected_item = None;
        self.selected_trait = None;
        self.world_open = false;
        self.selected_kingdom = None;
        self.drain_logs();
    }

    fn show_toast(&mut self, text: &str, color: u32) {
        let duration = 3.2;
        self.toast = Some(Toast {
            text: text.to_string(),
            color,
            time: duration,
            duration,
        });
    }

    fn save_world(&mut self) {
        let path = save::slot_save_path(self.slot);
        match save::save_game(&self.game, &path) {
            Ok(()) => {
                self.play_sfx(SFX_SAVE);
                self.show_toast(
                    &format!("WORLD SAVED TO SLOT {}", self.slot + 1),
                    LOG_GOOD,
                )
            }
            Err(_) => self.show_toast("SAVE FAILED - COULD NOT WRITE FILE", LOG_WAR),
        }
    }

    fn load_world(&mut self) {
        let path = save::slot_save_path(self.slot);
        if !path.is_file() {
            self.show_toast("NO SAVED WORLD IN THIS SLOT", LOG_INFO);
            return;
        }
        match save::load_game(&path) {
            Ok(mut g) => {
                g.fav_items_clean();
                if g.speed > 0 {
                    self.last_speed = g.speed;
                }
                self.game = g;
                self.left_down = false;
                self.panning = false;
                self.pan_last = None;
                self.sim_accum = 0.0;
                self.paint_timer = 0.0;
                self.cam = Camera::default();
                self.toast = None;
                self.pinned = None;
                self.pin_lost = 0.0;
                self.family_tree_open = false;
                self.follow = false;
                self.rename = None;
                self.rename_input.clear();
                self.selected_species = None;
                self.selected_item = None;
                self.selected_trait = None;
                self.world_open = false;
                self.selected_kingdom = None;
                self.new_opts = self.game.opts;
                let snd = self.game.sound_on;
                let vol = self.game.volume;
                if let Some(au) = &mut self.audio {
                    au.set_enabled(snd);
                    au.set_volume(vol);
                }
                self.play_sfx(SFX_SAVE);
                self.show_toast(
                    &format!("WORLD LOADED FROM SLOT {}", self.slot + 1),
                    LOG_GOLD,
                );
            }
            Err(_) => self.show_toast("LOAD FAILED - SAVE FILE IS DAMAGED", LOG_WAR),
        }
    }

    fn drain_logs(&mut self) {
        if self.game.log.is_empty() {
            return;
        }
        let logs = std::mem::take(&mut self.game.log);
        for e in &logs {
            self.game.history.push(LogEntry {
                text: e.text.clone(),
                color: e.color,
            });
        }
        if self.game.history.len() > 200 {
            let extra = self.game.history.len() - 200;
            self.game.history.drain(0..extra);
        }
        if let Some(last) = logs.last() {
            let duration = 3.8;
            self.toast = Some(Toast {
                text: last.text.clone(),
                color: last.color,
                time: duration,
                duration,
            });
        }
    }

    fn layout(&self) -> Layout {
        let w = self.size.0 as f32 / self.scale.max(0.1);
        let h = self.size.1 as f32 / self.scale.max(0.1);
        layout(w, h, self.cam)
    }

    fn hover_info(&self, l: &Layout) -> Hover {
        let mut h = Hover::default();
        let Some((x, y)) = self.cursor else {
            return h;
        };
        h.hover_top = top_action(l, x, y);
        if self.tab == SidebarTab::Powers {
            h.hover_tool = tool_at(x, y, self.powers_page);
        }
        if brush_minus_rect().contains(x, y) {
            h.brush_hover = 1;
        } else if brush_plus_rect().contains(x, y) {
            h.brush_hover = 2;
        }
        if l.map_view.contains(x, y) {
            let wx = (x - l.map_x) / l.cell;
            let wy = (y - l.map_y) / l.cell;
            if wx >= 0.0 && wy >= 0.0 && wx < world_w() as f32 && wy < world_h() as f32 {
                h.mouse_in_map = true;
                h.hover_world = Some((wx.floor() as i32, wy.floor() as i32));
            }
        }
        h
    }

    fn toggle_pause(&mut self) {
        if self.game.speed == 0 {
            self.game.speed = self.last_speed.max(1);
        } else {
            self.last_speed = self.game.speed;
            self.game.speed = 0;
        }
    }

    fn toggle_slow(&mut self) {
        if self.game.speed == 1 {
            self.game.slow = !self.game.slow;
        } else {
            self.game.speed = 1;
            self.last_speed = 1;
            self.game.slow = true;
        }
        self.show_toast(
            if self.game.slow {
                "HALF SPEED"
            } else {
                "NORMAL SPEED"
            },
            LOG_INFO,
        );
    }

    fn set_speed(&mut self, speed: u32) {
        let speed = match speed {
            0 => 0,
            1 | 2 => speed,
            _ => 4,
        };
        if speed == 1 && self.game.speed == 1 {
            self.toggle_slow();
            return;
        }
        self.game.speed = speed;
        if speed != 1 {
            self.game.slow = false;
        }
        if speed > 0 {
            self.last_speed = speed;
        }
    }

    fn apply_at_screen(&mut self, x: f32, y: f32) {
        let l = self.layout();
        if !l.map_view.contains(x, y) {
            return;
        }
        let wx = (x - l.map_x) / l.cell;
        let wy = (y - l.map_y) / l.cell;
        if wx < 0.0 || wy < 0.0 || wx >= world_w() as f32 || wy >= world_h() as f32 {
            return;
        }
        let Some(tool) = self.selected else {
            return;
        };
        self.game.apply_tool(tool, wx, wy, self.brush);
        self.drain_logs();
        self.drain_sfx();
    }

    fn change_brush(&mut self, delta: i32) {
        self.brush = (self.brush + delta).clamp(1, 10);
    }

    fn zoom_by(&mut self, factor: f32, anchor: Option<(f32, f32)>) {
        let l = self.layout();
        self.cam.zoom_by(factor, anchor, l.map_view, l.base_cell);
    }

    fn reset_view(&mut self) {
        self.cam = Camera::default();
    }

    fn set_pan_dir(&mut self, dir: PanDir, held: bool) {
        match dir {
            PanDir::Left => self.pan_left = held,
            PanDir::Right => self.pan_right = held,
            PanDir::Up => self.pan_up = held,
            PanDir::Down => self.pan_down = held,
        }
    }

    fn handle_key(&mut self, key: &Key, event_loop: &ActiveEventLoop) {
        match key {
            Key::Named(NamedKey::Space) => self.toggle_pause(),
            Key::Named(NamedKey::F1) => self.help_open = !self.help_open,
            Key::Named(NamedKey::F10) => self.hide_ui = !self.hide_ui,
            Key::Named(NamedKey::F11) => self.toggle_fullscreen(),
            Key::Named(NamedKey::Escape) => {
                if self.help_open {
                    self.help_open = false;
                    return;
                }
                if self.hide_ui {
                    self.hide_ui = false;
                    return;
                }
                if self.family_tree_open {
                    self.family_tree_open = false;
                    return;
                }
                if self.world_open {
                    self.world_open = false;
                    return;
                }
                self.selected = None;
                self.selected_species = None;
                self.selected_item = None;
                self.selected_trait = None;
                self.left_down = false;
                self.pinned = None;
                self.pin_lost = 0.0;
                self.family_tree_open = false;
                self.follow = false;
            }
            Key::Named(NamedKey::Home) => self.reset_view(),
            Key::Named(NamedKey::Delete) | Key::Named(NamedKey::Backspace) => {
                if self.seed_editing {
                    return;
                }
                self.selected = None;
                self.selected_species = None;
                self.selected_item = None;
                self.selected_trait = None;
                self.pinned = None;
                self.pin_lost = 0.0;
                self.follow = false;
            }
            Key::Named(NamedKey::F5) => self.save_world(),
            Key::Named(NamedKey::F6) => {
                self.slot = (self.slot + 5) % 6;
                self.show_toast(&format!("SLOT {}", self.slot + 1), LOG_INFO);
            }
            Key::Named(NamedKey::F7) => {
                self.slot = (self.slot + 1) % 6;
                self.show_toast(&format!("SLOT {}", self.slot + 1), LOG_INFO);
            }
            Key::Named(NamedKey::F9) => self.load_world(),
            Key::Character(s) => {
                for ch in s.chars() {
                    match ch.to_ascii_lowercase() {
                        '1' => self.set_speed(1),
                        '2' => self.set_speed(2),
                        '3' => self.set_speed(4),
                        '4' => self.toggle_slow(),
                        '0' | 'p' => self.toggle_pause(),
                        'r' => self.new_world(),
                        'm' => self.toggle_sound(),
                        'h' => {
                            self.hide_ui = !self.hide_ui;
                            if self.hide_ui {
                                self.world_open = false;
                            }
                        }
                        'f' => {
                            if self.pinned.is_some() {
                                self.follow = !self.follow;
                            } else {
                                self.reset_view();
                            }
                        }
                        'c' => self.reset_view(),
                        '[' => self.change_brush(-1),
                        ']' => self.change_brush(1),
                        '+' | '=' => self.zoom_by(1.25, None),
                        '-' | '_' => self.zoom_by(1.0 / 1.25, None),
                        _ => {}
                    }
                }
            }
            _ => {
                let _ = event_loop;
            }
        }
    }

    fn handle_click(&mut self, button: MouseButton, state: ElementState, event_loop: &ActiveEventLoop) {
        if button == MouseButton::Middle {
            if state == ElementState::Pressed {
                if let Some((x, y)) = self.cursor {
                    let l = self.layout();
                    if l.map_view.contains(x, y) {
                        self.panning = true;
                        self.pan_last = self.cursor;
                        self.follow = false;
                    }
                }
            } else {
                self.panning = false;
                self.pan_last = None;
            }
            self.update_cursor_icon();
            return;
        }
        if button == MouseButton::Left && state == ElementState::Released {
            self.left_down = false;
            return;
        }
        if state != ElementState::Pressed {
            return;
        }
        if self.rename.is_some() {
            return;
        }
        if button == MouseButton::Right {
            if self.help_open {
                self.help_open = false;
                return;
            }
            if self.world_open {
                self.world_open = false;
                self.left_down = false;
                return;
            }
            if self.tab == SidebarTab::Items && !self.hide_ui {
                if let Some((x, y)) = self.cursor {
                    let cat = self.item_cat.min(ALL_CATS.len() - 1);
                    let pages = items_page_count(cat);
                    let ids = items::items_in_cat(cat);
                    let page = self.item_page.min(pages.saturating_sub(1));
                    for slot in 0..GRID_PER_PAGE {
                        let idx = page * GRID_PER_PAGE + slot;
                        if idx < ids.len() && grid_cell_rect(slot).contains(x, y) {
                            let id = ids[idx];
                            let on = self.game.toggle_fav_item(id);
                            let name = &items::items()[id].name;
                            let msg = if on {
                                format!("{} ADDED TO FAVORITES", name)
                            } else {
                                format!("{} REMOVED FROM FAVORITES", name)
                            };
                            self.show_toast(&msg, LOG_GOLD);
                            return;
                        }
                    }
                }
            }
            self.selected = None;
            self.selected_species = None;
            self.selected_item = None;
            self.selected_trait = None;
            self.left_down = false;
            self.pinned = None;
            self.pin_lost = 0.0;
            self.family_tree_open = false;
            self.follow = false;
            return;
        }
        if button != MouseButton::Left {
            return;
        }
        let Some((x, y)) = self.cursor else {
            return;
        };
        let l = self.layout();
        if self.help_open {
            self.help_open = false;
            return;
        }
        if self.hide_ui {
            if l.map_view.contains(x, y) && self.tab == SidebarTab::Powers {
                self.left_down = true;
                self.paint_timer = self
                    .selected
                    .map(|t| t.repeat_delay())
                    .unwrap_or(0.12);
                self.apply_at_screen(x, y);
            }
            return;
        }
        let was_del = self.del_armed;
        self.del_armed = false;
        self.play_sfx(SFX_CLICK);
        if let Some(action) = top_action(&l, x, y) {
            match action {
                TopAction::TogglePause => self.toggle_pause(),
                TopAction::SetSpeed(v) => self.set_speed(v),
                TopAction::NewWorld => self.new_world(),
                TopAction::Save => self.save_world(),
                TopAction::Load => self.load_world(),
                TopAction::World => {
                    self.world_open = !self.world_open;
                    self.seed_editing = false;
                    self.left_down = false;
                }
            }
            return;
        }
        if self.world_open {
            if world_close_rect(&l).contains(x, y) {
                self.world_open = false;
                self.seed_editing = false;
                return;
            }
            for i in 0..WORLD_TABS.len() {
                if world_tab_rect(&l, i).contains(x, y) {
                    self.world_tab = WORLD_TABS[i];
                    self.seed_editing = false;
                    return;
                }
            }
            match self.world_tab {
                WorldTab::Laws => {
                    let pages = laws_page_count();
                    if world_law_page_rect(&l, 0).contains(x, y) {
                        self.laws_page = self.laws_page.saturating_sub(1);
                        return;
                    }
                    if world_law_page_rect(&l, 1).contains(x, y) {
                        self.laws_page = (self.laws_page + 1).min(pages.saturating_sub(1));
                        return;
                    }
                    if let Some(i) = law_at(&l, x, y, self.laws_page) {
                        self.game.laws.toggle(ALL_LAWS[i]);
                        return;
                    }
                }
                WorldTab::Layers => {
                    if let Some(i) = layer_at(&l, x, y) {
                        self.game.layer = ALL_LAYERS[i];
                        return;
                    }
                }
                WorldTab::Options => {
                    if world_seed_rect(&l).contains(x, y) {
                        self.seed_editing = !self.seed_editing;
                        return;
                    }
                    if world_sound_rect(&l).contains(x, y) {
                        self.toggle_sound();
                        return;
                    }
                    if world_volume_rect(&l).contains(x, y) {
                        self.cycle_volume();
                        return;
                    }
                    if world_export_rect(&l).contains(x, y) {
                        self.export_world();
                        return;
                    }
                    if world_import_rect(&l).contains(x, y) {
                        self.import_world();
                        return;
                    }
                    if world_del_slot_rect(&l).contains(x, y) {
                        if was_del {
                            let path = save::slot_save_path(self.slot);
                            if path.is_file() {
                                match std::fs::remove_file(&path) {
                                    Ok(()) => self.show_toast(
                                        &format!("SLOT {} DELETED", self.slot + 1),
                                        LOG_INFO,
                                    ),
                                    Err(_) => self.show_toast("COULD NOT DELETE SLOT", LOG_WAR),
                                }
                            } else {
                                self.show_toast("THIS SLOT IS EMPTY", LOG_INFO);
                            }
                        } else {
                            self.del_armed = true;
                        }
                        return;
                    }
                    for (i, s) in WorldSize::ALL.iter().enumerate() {
                        if world_opt_size_rect(&l, i).contains(x, y) {
                            self.new_opts.size = *s;
                            return;
                        }
                    }
                    for (i, ld) in LandLevel::ALL.iter().enumerate() {
                        if world_opt_land_rect(&l, i).contains(x, y) {
                            self.new_opts.land = *ld;
                            return;
                        }
                    }
                    for (i, sh) in WorldShape::ALL.iter().enumerate() {
                        if world_opt_shape_rect(&l, i).contains(x, y) {
                            self.new_opts.shape = *sh;
                            return;
                        }
                    }
                    if world_opt_template_prev_rect(&l).contains(x, y) {
                        let cur = self.new_opts.template as usize;
                        self.new_opts.template = WorldTemplate::ALL[(cur + WorldTemplate::ALL.len() - 1) % WorldTemplate::ALL.len()];
                        return;
                    }
                    if world_opt_template_next_rect(&l).contains(x, y) {
                        let cur = self.new_opts.template as usize;
                        self.new_opts.template = WorldTemplate::ALL[(cur + 1) % WorldTemplate::ALL.len()];
                        return;
                    }
                    for i in 0..SLIDER_COUNT {
                        if world_opt_slider_minus_rect(&l, i).contains(x, y) {
                            self.new_opts.sliders.adjust(i, -5);
                            return;
                        }
                        if world_opt_slider_plus_rect(&l, i).contains(x, y) {
                            self.new_opts.sliders.adjust(i, 5);
                            return;
                        }
                    }
                    for s in 0..6 {
                        if world_slot_rect(&l, s).contains(x, y) {
                            self.slot = s;
                            return;
                        }
                    }
                    if world_autosave_rect(&l).contains(x, y) {
                        self.autosave_on = !self.autosave_on;
                        self.autosave_timer = 0.0;
                        return;
                    }
                    if world_hideui_rect(&l).contains(x, y) {
                        self.hide_ui = !self.hide_ui;
                        if self.hide_ui {
                            self.world_open = false;
                        }
                        return;
                    }
                    if world_help_btn_rect(&l).contains(x, y) {
                        self.help_open = true;
                        return;
                    }
                    if world_make_world_rect(&l).contains(x, y) {
                        self.world_open = false;
                        self.new_world();
                        return;
                    }
                }
                WorldTab::Ages => {
                    for (i, age) in ALL_AGES.iter().enumerate() {
                        if world_age_rect(&l, i).contains(x, y) {
                            self.game.set_age(*age);
                            self.game.age_auto = false;
                            self.drain_logs();
                            return;
                        }
                    }
                    if world_age_auto_rect(&l).contains(x, y) {
                        self.game.age_auto = !self.game.age_auto;
                        return;
                    }
                }
                WorldTab::Realms => {
                    let list = kingdom_rows(&self.game);
                    for (i, &(kid, _, _)) in list.iter().take(12).enumerate() {
                        if world_realm_row_rect(&l, i).contains(x, y) {
                            self.selected_kingdom = Some(kid);
                            return;
                        }
                    }
                    let chosen = self
                        .selected_kingdom
                        .filter(|k| {
                            self.game
                                .kingdoms
                                .get(*k as usize)
                                .map_or(false, |kd| kd.alive)
                        })
                        .or_else(|| list.first().map(|(k, _, _)| *k));
                    if let Some(kid) = chosen {
                        if world_rename_realm_rect(&l).contains(x, y) {
                            self.start_rename(RenameTarget::Kingdom(kid));
                            return;
                        }
                        let cities: Vec<usize> = self
                            .game
                            .cities
                            .iter()
                            .enumerate()
                            .filter(|(_, c)| c.alive && c.kingdom == kid)
                            .map(|(i, _)| i)
                            .take(7)
                            .collect();
                        for (row, &ci) in cities.iter().enumerate() {
                            if world_realm_city_rect(&l, row).contains(x, y) {
                                self.start_rename(RenameTarget::City(ci));
                                return;
                            }
                        }
                    }
                    if world_toggle_rect(&l, 0).contains(x, y) {
                        self.game.show_names = !self.game.show_names;
                        return;
                    }
                    if world_toggle_rect(&l, 1).contains(x, y) {
                        self.game.show_tint = !self.game.show_tint;
                        return;
                    }
                    if world_toggle_rect(&l, 2).contains(x, y) {
                        self.game.show_night = !self.game.show_night;
                        return;
                    }
                }
                _ => {}
            }
            if world_panel_rect(&l).contains(x, y) {
                if self.seed_editing {
                    self.seed_editing = false;
                }
                return;
            }
            self.world_open = false;
            self.seed_editing = false;
            return;
        }
        if let Some(id) = self.pinned {
            if let Some(r) = pinned_fav_rect(&l, &self.game, id) {
                if r.contains(x, y) {
                    let on = self.game.toggle_favorite(id);
                    self.show_toast(
                        if on {
                            "CREATURE IS NOW A FAVORITE"
                        } else {
                            "CREATURE IS NO LONGER A FAVORITE"
                        },
                        LOG_GOLD,
                    );
                    return;
                }
            }
            if let Some(r) = pinned_rename_rect(&l, &self.game, id) {
                if r.contains(x, y) {
                    self.start_rename(RenameTarget::Creature(id));
                    return;
                }
            }
            if let Some(r) = pinned_follow_rect(&l, &self.game, id) {
                if r.contains(x, y) {
                    self.follow = !self.follow;
                    self.show_toast(
                        if self.follow {
                            "CAMERA FOLLOWS THE CREATURE"
                        } else {
                            "CAMERA FOLLOW OFF"
                        },
                        LOG_INFO,
                    );
                    return;
                }
            }
            if let Some(r) = pinned_tree_rect(&l, &self.game, id) {
                if r.contains(x, y) {
                    self.family_tree_open = !self.family_tree_open;
                    return;
                }
            }
            if self.family_tree_open {
                if let Some(tl) = family_tree_layout(&l, &self.game, id) {
                    if tl.close.contains(x, y) {
                        self.family_tree_open = false;
                        return;
                    }
                    for n in &tl.nodes {
                        if n.rect.contains(x, y) {
                            if self.game.creature_by_id(n.id).is_some() {
                                if n.id != id {
                                    self.pinned = Some(n.id);
                                    self.pin_lost = 0.0;
                                }
                            } else {
                                self.show_toast("THIS CREATURE IS DEAD", LOG_INFO);
                            }
                            return;
                        }
                    }
                    if tl.panel.contains(x, y) {
                        return;
                    }
                }
            }
        }
        for i in 0..4 {
            if tab_rect(i).contains(x, y) {
                self.tab = match i {
                    0 => SidebarTab::Powers,
                    1 => SidebarTab::Creatures,
                    2 => SidebarTab::Items,
                    _ => SidebarTab::Traits,
                };
                self.left_down = false;
                self.update_cursor_icon();
                return;
            }
        }
        if matches!(
            self.tab,
            SidebarTab::Powers | SidebarTab::Creatures | SidebarTab::Traits
        ) {
            if brush_minus_rect().contains(x, y) {
                self.change_brush(-1);
                return;
            }
            if brush_plus_rect().contains(x, y) {
                self.change_brush(1);
                return;
            }
        }
        match self.tab {
            SidebarTab::Powers => {
                let pages = powers_page_count();
                if nav_prev_rect().contains(x, y) {
                    self.powers_page = self.powers_page.saturating_sub(1);
                    return;
                }
                if nav_next_rect(self.tab).contains(x, y) {
                    self.powers_page = (self.powers_page + 1).min(pages.saturating_sub(1));
                    return;
                }
                if let Some(tool) = tool_at(x, y, self.powers_page.min(pages.saturating_sub(1))) {
                    self.selected = Some(tool);
                    self.selected_species = None;
                    self.selected_item = None;
                    self.selected_trait = None;
                    return;
                }
            }
            SidebarTab::Creatures => {
                let pages = creatures_page_count();
                if nav_prev_rect().contains(x, y) {
                    self.species_page = self.species_page.saturating_sub(1);
                    return;
                }
                if nav_next_rect(self.tab).contains(x, y) {
                    self.species_page = (self.species_page + 1).min(pages.saturating_sub(1));
                    return;
                }
                let page = self.species_page.min(pages.saturating_sub(1));
                for slot in 0..GRID_PER_PAGE {
                    let idx = page * GRID_PER_PAGE + slot;
                    if idx < ALL_SPECIES.len() && grid_cell_rect(slot).contains(x, y) {
                        self.selected_species = Some(ALL_SPECIES[idx]);
                        self.selected = None;
                        self.selected_item = None;
                        self.selected_trait = None;
                        self.update_cursor_icon();
                        return;
                    }
                }
            }
            SidebarTab::Items => {
                let cat = self.item_cat.min(ALL_CATS.len() - 1);
                let pages = items_page_count(cat);
                if nav_prev_rect().contains(x, y) {
                    if self.item_page > 0 {
                        self.item_page -= 1;
                    } else {
                        self.item_cat = (cat + ALL_CATS.len() - 1) % ALL_CATS.len();
                        self.item_page = items_page_count(self.item_cat).saturating_sub(1);
                    }
                    return;
                }
                if nav_next_rect(self.tab).contains(x, y) {
                    if self.item_page + 1 < pages {
                        self.item_page += 1;
                    } else {
                        self.item_cat = (cat + 1) % ALL_CATS.len();
                        self.item_page = 0;
                    }
                    return;
                }
                let ids = items::items_in_cat(cat);
                let page = self.item_page.min(pages.saturating_sub(1));
                for slot in 0..GRID_PER_PAGE {
                    let idx = page * GRID_PER_PAGE + slot;
                    if idx < ids.len() && grid_cell_rect(slot).contains(x, y) {
                        self.selected_item = Some(ids[idx]);
                        self.selected = None;
                        self.selected_species = None;
                        self.selected_trait = None;
                        self.update_cursor_icon();
                        return;
                    }
                }
            }
            SidebarTab::Traits => {
                let pages = traits_page_count();
                if nav_prev_rect().contains(x, y) {
                    self.trait_page = self.trait_page.saturating_sub(1);
                    return;
                }
                if nav_next_rect(self.tab).contains(x, y) {
                    self.trait_page = (self.trait_page + 1).min(pages.saturating_sub(1));
                    return;
                }
                let page = self.trait_page.min(pages.saturating_sub(1));
                for slot in 0..GRID_PER_PAGE {
                    let idx = page * GRID_PER_PAGE + slot;
                    if idx < ALL_TRAITS.len() && grid_cell_rect(slot).contains(x, y) {
                        self.selected_trait = Some(ALL_TRAITS[idx]);
                        self.selected = None;
                        self.selected_species = None;
                        self.selected_item = None;
                        self.update_cursor_icon();
                        return;
                    }
                }
            }
        }
        // Clicking a kingdom row in the sidebar opens its realm page.
        let list = kingdom_rows(&self.game);
        let max_rows = l.max_kingdom_rows;
        let show_more = list.len() > max_rows;
        let shown = if show_more {
            max_rows.saturating_sub(1)
        } else {
            list.len().min(max_rows)
        };
        for (row, &(kid, _, _)) in list.iter().take(shown).enumerate() {
            if kingdom_row_rect(&l, row).contains(x, y) {
                self.selected_kingdom = Some(kid);
                self.world_open = true;
                self.world_tab = WorldTab::Realms;
                self.left_down = false;
                return;
            }
        }
        let mr = minimap_rect(&l);
        if mr.contains(x, y) {
            let tx = ((x - mr.x) / mr.w).clamp(0.0, 1.0) * world_w() as f32;
            let ty = ((y - mr.y) / mr.h).clamp(0.0, 1.0) * world_h() as f32;
            let cx = l.map_view.x + l.map_view.w * 0.5;
            let cy = l.map_view.y + l.map_view.h * 0.5;
            let dx = cx - (l.map_x + tx * l.cell);
            let dy = cy - (l.map_y + ty * l.cell);
            self.cam.pan_pixels(dx, dy, l.map_view, l.base_cell);
            self.left_down = false;
            self.follow = false;
            return;
        }
        if l.map_view.contains(x, y) {
            let wx = (x - l.map_x) / l.cell;
            let wy = (y - l.map_y) / l.cell;
            let in_world = wx >= 0.0 && wy >= 0.0 && wx < world_w() as f32 && wy < world_h() as f32;
            if in_world && self.tab == SidebarTab::Creatures {
                if let Some(kind) = self.selected_species {
                    let count = if kind.info().size > 1.25 {
                        1
                    } else {
                        1 + self.brush as u32 / 2
                    };
                    if self.game.spawn_species(kind, wx, wy, count) == 0 {
                        self.show_toast("NO ROOM FOR THIS CREATURE HERE", LOG_INFO);
                    }
                    self.drain_logs();
                    let _ = event_loop;
                    return;
                }
            }
            if in_world && self.tab == SidebarTab::Items {
                if let Some(id) = self.selected_item {
                    let pick = creature_pick_radius(l.cell) * 1.6;
                    if self.game.apply_item(id, wx, wy, pick) == ItemResult::NoTarget {
                        self.show_toast("CLICK A CREATURE OR A CITY WITH THIS ITEM", LOG_INFO);
                    }
                    let _ = event_loop;
                    return;
                }
            }
            if in_world && self.tab == SidebarTab::Traits {
                if let Some(kind) = self.selected_trait {
                    let radius = self.brush.clamp(1, 10) as f32 + 0.25;
                    if self.game.toggle_trait_area(wx, wy, radius, kind) == TraitResult::NotFound {
                        self.show_toast("NO CREATURE IN THE BRUSH AREA", LOG_INFO);
                    }
                    let _ = event_loop;
                    return;
                }
            }
            // A click on a creature pins or unpins its info panel instead of using a power.
            if let Some(id) = self.hovered_creature(&l, x, y) {
                if self.pinned == Some(id) {
                    self.pinned = None;
                } else {
                    self.pinned = Some(id);
                }
                self.family_tree_open = false;
                self.pin_lost = 0.0;
                self.left_down = false;
                self.update_cursor_icon();
                let _ = event_loop;
                return;
            }
            if self.tab != SidebarTab::Powers {
                return;
            }
            self.left_down = true;
            self.paint_timer = self
                .selected
                .map(|t| t.repeat_delay())
                .unwrap_or(0.12);
            self.apply_at_screen(x, y);
            let _ = event_loop;
        }
    }

    fn handle_wheel(&mut self, delta: MouseScrollDelta) {
        let Some((x, y)) = self.cursor else {
            return;
        };
        let l = self.layout();
        if !l.map_view.contains(x, y) {
            return;
        }
        let amount = match delta {
            MouseScrollDelta::LineDelta(_, y) => y,
            MouseScrollDelta::PixelDelta(p) => p.y as f32 / 48.0,
        };
        if amount.abs() > 0.02 {
            let factor = 1.2_f32.powf(amount.clamp(-3.0, 3.0));
            self.cam.zoom_by(factor, Some((x, y)), l.map_view, l.base_cell);
        }
    }

    fn hovered_creature(&self, l: &Layout, x: f32, y: f32) -> Option<u64> {
        if !l.map_view.contains(x, y) {
            return None;
        }
        let wx = (x - l.map_x) / l.cell;
        let wy = (y - l.map_y) / l.cell;
        if wx < 0.0 || wy < 0.0 || wx >= world_w() as f32 || wy >= world_h() as f32 {
            return None;
        }
        self.game
            .creature_at(wx, wy, creature_pick_radius(l.cell))
            .map(|c| c.id)
    }

    fn update_cursor_icon(&self) {
        let Some(window) = &self.window else {
            return;
        };
        if self.panning {
            window.set_cursor(CursorIcon::Grabbing);
            return;
        }
        let Some((x, y)) = self.cursor else {
            window.set_cursor(CursorIcon::Default);
            return;
        };
        let l = self.layout();
        if self.help_open {
            window.set_cursor(CursorIcon::Pointer);
            return;
        }
        if self.hide_ui {
            window.set_cursor(if l.map_view.contains(x, y) {
                CursorIcon::Crosshair
            } else {
                CursorIcon::Default
            });
            return;
        }
        let grid_hit = |page: usize, count: usize| -> bool {
            (0..GRID_PER_PAGE).any(|slot| {
                let idx = page * GRID_PER_PAGE + slot;
                idx < count && grid_cell_rect(slot).contains(x, y)
            })
        };
        let show_brush = matches!(
            self.tab,
            SidebarTab::Powers | SidebarTab::Creatures | SidebarTab::Traits
        );
        let panel_hit = (0..4).any(|i| tab_rect(i).contains(x, y))
            || match self.tab {
                SidebarTab::Powers => {
                    nav_prev_rect().contains(x, y)
                        || nav_next_rect(self.tab).contains(x, y)
                        || tool_at(x, y, self.powers_page).is_some()
                }
                SidebarTab::Creatures => {
                    nav_prev_rect().contains(x, y)
                        || nav_next_rect(self.tab).contains(x, y)
                        || grid_hit(self.species_page, ALL_SPECIES.len())
                }
                SidebarTab::Items => {
                    nav_prev_rect().contains(x, y)
                        || nav_next_rect(self.tab).contains(x, y)
                        || grid_hit(
                            self.item_page,
                            items::items_in_cat(self.item_cat.min(ALL_CATS.len() - 1)).len(),
                        )
                }
                SidebarTab::Traits => {
                    nav_prev_rect().contains(x, y)
                        || nav_next_rect(self.tab).contains(x, y)
                        || grid_hit(self.trait_page, ALL_TRAITS.len())
                }
            };
        let world_hit = self.world_open
            && (world_panel_rect(&l).contains(x, y) || world_close_rect(&l).contains(x, y));
        let icon = if top_action(&l, x, y).is_some()
            || panel_hit
            || world_hit
            || (!self.world_open && minimap_rect(&l).contains(x, y))
            || (show_brush
                && (brush_minus_rect().contains(x, y) || brush_plus_rect().contains(x, y)))
        {
            CursorIcon::Pointer
        } else if l.map_view.contains(x, y) {
            if self.hovered_creature(&l, x, y).is_some() {
                CursorIcon::Pointer
            } else {
                CursorIcon::Crosshair
            }
        } else {
            CursorIcon::Default
        };
        window.set_cursor(icon);
    }

    fn draw(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let Some(window) = self.window.clone() else {
            return Ok(());
        };
        let (pw, ph) = self.size;
        let (Some(nw), Some(nh)) = (NonZeroU32::new(pw), NonZeroU32::new(ph)) else {
            return Ok(());
        };
        let need_resize = self.surface_size != (pw, ph);
        let l = layout(
            pw as f32 / self.scale.max(0.1),
            ph as f32 / self.scale.max(0.1),
            self.cam,
        );
        let h = self.hover_info(&l);
        let toast_copy = self.toast.clone();
        let slot_saved = [
            save::slot_save_path(0).is_file(),
            save::slot_save_path(1).is_file(),
            save::slot_save_path(2).is_file(),
            save::slot_save_path(3).is_file(),
            save::slot_save_path(4).is_file(),
            save::slot_save_path(5).is_file(),
        ];
        if self.world_open && self.world_tab == WorldTab::Options {
            let typed = self.seed_input.trim().parse::<u32>().ok().filter(|v| *v != 0);
            let seed = match typed {
                Some(s) => s,
                None => self
                    .preview
                    .as_ref()
                    .map(|p| p.0)
                    .unwrap_or_else(|| fresh_seed(self.seed_counter)),
            };
            let stale = match &self.preview {
                Some((ps, po, _)) => *ps != seed || *po != self.new_opts,
                None => true,
            };
            if stale {
                let pix = Game::terrain_preview(seed, self.new_opts, PREVIEW_W, PREVIEW_H);
                self.preview = Some((seed, self.new_opts, pix));
            }
        }
        let ui = FrameInput {
            selected: self.selected,
            hover_tool: h.hover_tool,
            hover_top: h.hover_top,
            brush_hover: h.brush_hover,
            brush: self.brush,
            mouse: self.cursor,
            mouse_in_map: h.mouse_in_map,
            hover_world: h.hover_world,
            anim: self.anim_time,
            toast: toast_copy.as_ref(),
            pinned: self.pinned,
            tree_open: self.family_tree_open,
            tab: self.tab,
            selected_species: self.selected_species,
            selected_item: self.selected_item,
            species_page: self.species_page,
            item_cat: self.item_cat,
            item_page: self.item_page,
            selected_trait: self.selected_trait,
            trait_page: self.trait_page,
            powers_page: self.powers_page,
            world_open: self.world_open,
            world_tab: self.world_tab,
            selected_kingdom: self.selected_kingdom,
            laws_page: self.laws_page,
            new_opts: self.new_opts,
            slot: self.slot,
            autosave_on: self.autosave_on,
            hide_ui: self.hide_ui,
            help_open: self.help_open,
            sound_on: self.game.sound_on,
            seed_input: &self.seed_input,
            seed_editing: self.seed_editing,
            slot_saved,
            del_armed: self.del_armed,
            volume: self.game.volume,
            follow: self.follow,
            rename_title: self.rename.map(|t| t.title()),
            rename_input: &self.rename_input,
            preview: self.preview.as_ref().map(|(_, _, v)| v.as_slice()),
        };
        let Some(surface) = self.surface.as_mut() else {
            return Ok(());
        };
        if need_resize {
            surface.resize(nw, nh)?;
        }
        let mut buffer = surface.buffer_mut()?;
        render::render_frame(
            &mut buffer[..],
            pw as usize,
            ph as usize,
            self.scale.max(0.1),
            &self.game,
            self.cam,
            &ui,
        );
        window.pre_present_notify();
        buffer.present()?;
        self.surface_size = (pw, ph);
        Ok(())
    }
}

#[derive(Clone, Copy)]
enum PanDir {
    Left,
    Right,
    Up,
    Down,
}

fn pan_direction(key: &Key) -> Option<PanDir> {
    match key {
        Key::Named(NamedKey::ArrowLeft) => Some(PanDir::Left),
        Key::Named(NamedKey::ArrowRight) => Some(PanDir::Right),
        Key::Named(NamedKey::ArrowUp) => Some(PanDir::Up),
        Key::Named(NamedKey::ArrowDown) => Some(PanDir::Down),
        Key::Character(s) => match s.chars().next().map(|c| c.to_ascii_lowercase()) {
            Some('a') => Some(PanDir::Left),
            Some('d') => Some(PanDir::Right),
            Some('w') => Some(PanDir::Up),
            Some('s') => Some(PanDir::Down),
            _ => None,
        },
        _ => None,
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attrs = Window::default_attributes()
            .with_title("Rust Box - God Simulator")
            .with_inner_size(LogicalSize::new(DEFAULT_W, DEFAULT_H))
            .with_min_inner_size(LogicalSize::new(MIN_W, MIN_H));
        let window = match event_loop.create_window(attrs) {
            Ok(w) => Arc::new(w),
            Err(e) => {
                eprintln!("Rust Box: could not create window: {e}");
                event_loop.exit();
                return;
            }
        };
        let context = match self.context.as_ref() {
            Some(c) => c,
            None => {
                eprintln!("Rust Box: no display context");
                event_loop.exit();
                return;
            }
        };
        let surface = match Surface::new(context, window.clone()) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("Rust Box: could not create drawing surface: {e}");
                event_loop.exit();
                return;
            }
        };
        self.scale = window.scale_factor() as f32;
        let size = window.inner_size();
        self.size = (size.width, size.height);
        self.window = Some(window);
        self.surface = Some(surface);
        self.surface_size = (0, 0);
        self.last_frame = Instant::now();
        if let Some(w) = &self.window {
            w.request_redraw();
        }
        event_loop.set_control_flow(ControlFlow::WaitUntil(
            Instant::now() + Duration::from_millis(FRAME_MS),
        ));
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, window_id: WindowId, event: WindowEvent) {
        if let Some(w) = &self.window {
            if w.id() != window_id {
                return;
            }
        } else {
            return;
        }
        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::Resized(size) => {
                self.size = (size.width, size.height);
                if let Some(w) = &self.window {
                    w.request_redraw();
                }
            }
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                self.scale = scale_factor as f32;
                if let Some(w) = &self.window {
                    let s = w.inner_size();
                    self.size = (s.width, s.height);
                    w.request_redraw();
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                let next = (
                    position.x as f32 / self.scale.max(0.1),
                    position.y as f32 / self.scale.max(0.1),
                );
                if self.panning {
                    if let Some((px, py)) = self.pan_last {
                        let l = self.layout();
                        self.cam
                            .drag_pixels(next.0 - px, next.1 - py, l.map_view, l.base_cell);
                    }
                    self.pan_last = Some(next);
                }
                self.cursor = Some(next);
                self.update_cursor_icon();
            }
            WindowEvent::CursorLeft { .. } => {
                self.cursor = None;
                self.left_down = false;
                self.panning = false;
                self.pan_last = None;
            }
            WindowEvent::Focused(false) => {
                self.left_down = false;
                self.panning = false;
                self.pan_last = None;
                self.pan_left = false;
                self.pan_right = false;
                self.pan_up = false;
                self.pan_down = false;
            }
            WindowEvent::MouseInput { state, button, .. } => {
                self.handle_click(button, state, event_loop);
            }
            WindowEvent::MouseWheel { delta, .. } => {
                self.handle_wheel(delta);
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let pressed = event.state == ElementState::Pressed;
                if self.rename.is_some() {
                    if pressed && !event.repeat {
                        match &event.logical_key {
                            Key::Named(NamedKey::Backspace) => {
                                self.rename_input.pop();
                            }
                            Key::Named(NamedKey::Enter) => {
                                self.confirm_rename();
                            }
                            Key::Named(NamedKey::Escape) => {
                                self.rename = None;
                                self.rename_input.clear();
                            }
                            Key::Character(s) => {
                                for ch in s.chars() {
                                    if self.rename_input.chars().count() >= 24 {
                                        break;
                                    }
                                    if ch.is_ascii_alphanumeric()
                                        || ch == ' '
                                        || ch == '-'
                                        || ch == '\''
                                    {
                                        self.rename_input.push(ch.to_ascii_uppercase());
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                    return;
                }
                if self.seed_editing {
                    if pressed && !event.repeat {
                        match &event.logical_key {
                            Key::Named(NamedKey::Backspace) => {
                                self.seed_input.pop();
                            }
                            Key::Named(NamedKey::Enter) => {
                                self.seed_editing = false;
                                if self.seed_input.trim().is_empty() {
                                    self.show_toast("RANDOM SEED FOR THE NEXT WORLD", LOG_INFO);
                                } else {
                                    self.show_toast("NEXT NEW WORLD USES THIS SEED", LOG_GOLD);
                                }
                            }
                            Key::Named(NamedKey::Escape) => {
                                self.seed_editing = false;
                            }
                            Key::Character(s) => {
                                for ch in s.chars() {
                                    if ch.is_ascii_digit() && self.seed_input.len() < 10 {
                                        self.seed_input.push(ch);
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                    return;
                }
                if let Some(dir) = pan_direction(&event.logical_key) {
                    self.set_pan_dir(dir, pressed);
                }
                if pressed && !event.repeat {
                    self.handle_key(&event.logical_key, event_loop);
                    self.update_cursor_icon();
                }
            }
            WindowEvent::RedrawRequested => {
                if let Err(e) = self.draw() {
                    eprintln!("Rust Box: draw error: {e}");
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            return;
        }
        let frame = Duration::from_millis(FRAME_MS);
        let now = Instant::now();
        let next = self.last_frame + frame;
        if now < next {
            // Wait for the next frame slot instead of spinning on redraw events.
            event_loop.set_control_flow(ControlFlow::WaitUntil(next));
            return;
        }
        let dt = (now - self.last_frame).as_secs_f32().clamp(0.0, 0.1);
        self.last_frame = now;
        self.anim_time += dt;

        // UI toast timing runs in real time, even while the world is paused.
        if let Some(t) = &mut self.toast {
            t.time -= dt;
            if t.time <= 0.0 {
                self.toast = None;
            }
        }

        // Autosave to the autosave file every 45 seconds.
        if self.autosave_on {
            self.autosave_timer += dt;
            if self.autosave_timer >= 45.0 {
                self.autosave_timer = 0.0;
                if save::save_game(&self.game, &save::autosave_path()).is_ok() {
                    self.show_toast("AUTOSAVED", LOG_INFO);
                }
            }
        } else {
            self.autosave_timer = 0.0;
        }

        // Drop the pinned creature shortly after it dies.
        if let Some(id) = self.pinned {
            if self.game.creature_by_id(id).is_none() {
                self.pin_lost += dt;
                if self.pin_lost > 2.5 {
                    self.pinned = None;
                    self.pin_lost = 0.0;
                    self.family_tree_open = false;
                    self.follow = false;
                }
            } else {
                self.pin_lost = 0.0;
            }
        }

        // Follow the pinned creature with the camera.
        if self.follow {
            if let Some(id) = self.pinned {
                if let Some((cx, cy)) = self.game.creature_by_id(id).map(|c| (c.x, c.y)) {
                    let l = self.layout();
                    let k = (dt * 6.0).clamp(0.0, 1.0);
                    self.cam.cx += (cx - self.cam.cx) * k;
                    self.cam.cy += (cy - self.cam.cy) * k;
                    self.cam = self.cam.clamped(l.map_view, l.base_cell);
                }
            }
        }

        // Held direction keys pan the camera smoothly.
        let pan_x = self.pan_right as i32 - self.pan_left as i32;
        let pan_y = self.pan_down as i32 - self.pan_up as i32;
        if pan_x != 0 || pan_y != 0 {
            self.follow = false;
            let l = self.layout();
            let step = 430.0 * dt;
            self.cam.pan_pixels(
                pan_x as f32 * step,
                pan_y as f32 * step,
                l.map_view,
                l.base_cell,
            );
        }

        // Fixed-step simulation, with catch-up bounded to avoid stall spirals.
        if self.game.speed > 0 {
            let mult = self.game.speed as f32 * if self.game.slow { 0.5 } else { 1.0 };
            self.sim_accum += dt * mult;
            let mut steps = 0;
            while self.sim_accum >= SIM_STEP && steps < 10 {
                self.game.tick(SIM_STEP);
                self.sim_accum -= SIM_STEP;
                steps += 1;
            }
            if steps >= 10 {
                self.sim_accum = 0.0;
            }
        } else {
            self.sim_accum = 0.0;
        }

        // Held mouse button keeps painting repeatable powers.
        if self.left_down && self.tab == SidebarTab::Powers {
            if let (Some(tool), Some((x, y))) = (self.selected, self.cursor) {
                if tool.repeatable() {
                    self.paint_timer -= dt;
                    if self.paint_timer <= 0.0 {
                        self.apply_at_screen(x, y);
                        self.paint_timer = tool.repeat_delay();
                    }
                }
            }
        }
        self.drain_logs();
        self.drain_sfx();
        if let Some(au) = &mut self.audio {
            au.update();
        }

        if let Some(w) = &self.window {
            w.request_redraw();
        }
        event_loop.set_control_flow(ControlFlow::WaitUntil(now + frame));
    }

    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        self.surface = None;
        self.window = None;
        self.context = None;
    }
}

fn main() {
    let event_loop = match EventLoop::new() {
        Ok(el) => el,
        Err(e) => {
            eprintln!("Rust Box: could not start event loop: {e}");
            std::process::exit(1);
        }
    };
    let seed = fresh_seed(0);
    let context = match Context::new(event_loop.owned_display_handle()) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Rust Box: could not connect to display: {e}");
            std::process::exit(1);
        }
    };
    let mut app = App::new(context, seed);
    if let Err(e) = event_loop.run_app(&mut app) {
        eprintln!("Rust Box: event loop error: {e}");
        std::process::exit(1);
    }
}
