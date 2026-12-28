use crate::canvas::{mix, shade, Canvas, Rect};
use crate::font::{
    draw_text, draw_text_center, draw_text_right, draw_text_shadow, fit_text, text_width, wrap_text,
};
use crate::icons::{draw_icon, draw_item_icon, draw_logo_badge, draw_species_icon, draw_trait_icon};
use crate::items::{self, ALL_CATS};
use crate::traits::{self, TraitKind, TraitMask};
use crate::mapview::render_map;
use crate::world::*;

pub const SIDEBAR_W: f32 = 260.0;
pub const TOP_H: f32 = 56.0;
pub const BOTTOM_H: f32 = 28.0;
pub const PREVIEW_W: usize = 176;
pub const PREVIEW_H: usize = 110;

// Palette
const BG: u32 = 0x0D1318;
const TOP_BG: u32 = 0x131A20;
const BOTTOM_BG: u32 = 0x0E1419;
const PANEL: u32 = 0x182127;
const KINGDOM_BOX: u32 = 0x141C22;
const INFO_BG: u32 = 0x1B262E;
const TILE: u32 = 0x202C35;
const TILE_HOVER: u32 = 0x2A3A46;
const TILE_SEL: u32 = 0x324652;
const BORDER: u32 = 0x2D3C47;
const BORDER_LIGHT: u32 = 0x455C6B;
const ACCENT: u32 = 0xE07B3E;
const ACCENT_BRIGHT: u32 = 0xF29A62;
const CREAM: u32 = 0xF4E8D0;
const TEXT_DIM: u32 = 0x92A5B0;
const TEXT_FAINT: u32 = 0x657783;
const GOLD: u32 = 0xF2C14E;
const GREEN: u32 = 0x8FD88A;
const CYAN: u32 = 0x74D2E6;
const PURPLE: u32 = 0xB687F5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SidebarTab {
    Powers,
    Creatures,
    Items,
    Traits,
}

pub const GRID_COLS: usize = 2;
pub const GRID_ROWS: usize = 12;
pub const GRID_PER_PAGE: usize = GRID_COLS * GRID_ROWS;
pub const INFO_Y: f32 = 524.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TopAction {
    TogglePause,
    SetSpeed(u32),
    NewWorld,
    Save,
    Load,
    World,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorldTab {
    Laws,
    Ages,
    Realms,
    Layers,
    Plots,
    Favs,
    Stats,
    Log,
    Options,
}

pub const WORLD_TABS: [WorldTab; 9] = [
    WorldTab::Laws,
    WorldTab::Ages,
    WorldTab::Realms,
    WorldTab::Layers,
    WorldTab::Plots,
    WorldTab::Favs,
    WorldTab::Stats,
    WorldTab::Log,
    WorldTab::Options,
];

impl WorldTab {
    pub fn label(self) -> &'static str {
        match self {
            WorldTab::Laws => "LAWS",
            WorldTab::Ages => "AGES",
            WorldTab::Realms => "REALMS",
            WorldTab::Layers => "LAYERS",
            WorldTab::Plots => "PLOTS",
            WorldTab::Favs => "FAVS",
            WorldTab::Stats => "STATS",
            WorldTab::Log => "LOG",
            WorldTab::Options => "OPTIONS",
        }
    }
}

pub const MIN_ZOOM: f32 = 1.0;
pub const MAX_ZOOM: f32 = 8.0;

/// View camera over the world map. `cx`/`cy` are in world cells.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub zoom: f32,
    pub cx: f32,
    pub cy: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            zoom: 1.0,
            cx: world_w() as f32 * 0.5,
            cy: world_h() as f32 * 0.5,
        }
    }
}

impl Camera {
    fn clamp_axis(center: f32, view_px: f32, cell: f32, world_len: f32) -> f32 {
        let half = view_px * 0.5 / cell;
        if half * 2.0 >= world_len {
            world_len * 0.5
        } else {
            center.clamp(half, world_len - half)
        }
    }

    /// Clamp zoom and center so the map always covers the view where possible.
    pub fn clamped(self, view: Rect, base_cell: f32) -> Self {
        let zoom = if self.zoom.is_finite() {
            self.zoom.clamp(MIN_ZOOM, MAX_ZOOM)
        } else {
            MIN_ZOOM
        };
        let cell = base_cell * zoom;
        let cx = if self.cx.is_finite() {
            Self::clamp_axis(self.cx, view.w, cell, world_w() as f32)
        } else {
            world_w() as f32 * 0.5
        };
        let cy = if self.cy.is_finite() {
            Self::clamp_axis(self.cy, view.h, cell, world_h() as f32)
        } else {
            world_h() as f32 * 0.5
        };
        Self { zoom, cx, cy }
    }

    /// Zoom by `factor`. If `anchor` is given, the world point under it stays put.
    pub fn zoom_by(
        &mut self,
        factor: f32,
        anchor: Option<(f32, f32)>,
        view: Rect,
        base_cell: f32,
    ) {
        let factor = if factor.is_finite() {
            factor.clamp(0.05, 20.0)
        } else {
            1.0
        };
        let cur = self.clamped(view, base_cell);
        let old_cell = base_cell * cur.zoom;
        let vx = view.x + view.w * 0.5;
        let vy = view.y + view.h * 0.5;
        let (ax, ay) = anchor.unwrap_or((vx, vy));
        let wx = cur.cx + (ax - vx) / old_cell;
        let wy = cur.cy + (ay - vy) / old_cell;
        let zoom = (cur.zoom * factor).clamp(MIN_ZOOM, MAX_ZOOM);
        let cell = base_cell * zoom;
        *self = Self {
            zoom,
            cx: wx - (ax - vx) / cell,
            cy: wy - (ay - vy) / cell,
        }
        .clamped(view, base_cell);
    }

    /// Drag the map with the pointer: moving right/down moves the content too.
    pub fn drag_pixels(&mut self, dx: f32, dy: f32, view: Rect, base_cell: f32) {
        let cur = self.clamped(view, base_cell);
        let cell = base_cell * cur.zoom;
        *self = Self {
            cx: cur.cx - dx / cell,
            cy: cur.cy - dy / cell,
            ..cur
        }
        .clamped(view, base_cell);
    }

    /// Move the camera by a screen-space delta, e.g. for keyboard panning.
    pub fn pan_pixels(&mut self, dx: f32, dy: f32, view: Rect, base_cell: f32) {
        let cur = self.clamped(view, base_cell);
        let cell = base_cell * cur.zoom;
        *self = Self {
            cx: cur.cx + dx / cell,
            cy: cur.cy + dy / cell,
            ..cur
        }
        .clamped(view, base_cell);
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Layout {
    pub w: f32,
    pub h: f32,
    pub map_view: Rect,
    pub map_x: f32,
    pub map_y: f32,
    pub cell: f32,
    pub base_cell: f32,
    pub zoom: f32,
    pub sidebar: Rect,
    pub kingdoms_box: Rect,
    pub list_y: f32,
    pub max_kingdom_rows: usize,
    pub show_footer: bool,
}

#[derive(Clone, Debug)]
pub struct Toast {
    pub text: String,
    pub color: u32,
    pub time: f32,
    pub duration: f32,
}

pub struct FrameInput<'a> {
    pub selected: Option<Tool>,
    pub hover_tool: Option<Tool>,
    pub hover_top: Option<TopAction>,
    pub brush_hover: u8,
    pub brush: i32,
    pub mouse: Option<(f32, f32)>,
    pub mouse_in_map: bool,
    pub hover_world: Option<(i32, i32)>,
    pub anim: f32,
    pub toast: Option<&'a Toast>,
    pub pinned: Option<u64>,
    pub tree_open: bool,
    pub tab: SidebarTab,
    pub selected_species: Option<CreatureKind>,
    pub selected_item: Option<usize>,
    pub species_page: usize,
    pub powers_page: usize,
    pub item_cat: usize,
    pub item_page: usize,
    pub selected_trait: Option<TraitKind>,
    pub trait_page: usize,
    pub world_open: bool,
    pub world_tab: WorldTab,
    pub selected_kingdom: Option<u16>,
    pub laws_page: usize,
    pub new_opts: WorldOptions,
    pub slot: usize,
    pub autosave_on: bool,
    pub hide_ui: bool,
    pub help_open: bool,
    pub sound_on: bool,
    pub seed_input: &'a str,
    pub seed_editing: bool,
    pub slot_saved: [bool; 6],
    pub del_armed: bool,
    pub volume: u8,
    pub follow: bool,
    pub rename_title: Option<&'a str>,
    pub rename_input: &'a str,
    pub preview: Option<&'a [u32]>,
}

pub fn layout(w: f32, h: f32, cam: Camera) -> Layout {
    let sidebar = Rect::new(0.0, TOP_H, SIDEBAR_W, h - TOP_H - BOTTOM_H);
    let map_view = Rect::new(
        SIDEBAR_W,
        TOP_H,
        (w - SIDEBAR_W).max(10.0),
        (h - TOP_H - BOTTOM_H).max(10.0),
    );
    let base_cell = (((map_view.w - 12.0) / world_w() as f32)
        .min((map_view.h - 12.0) / world_h() as f32))
    .floor()
    .clamp(2.0, 14.0);
    let cam = cam.clamped(map_view, base_cell);
    let cell = base_cell * cam.zoom;
    let map_x = (map_view.x + map_view.w * 0.5 - cam.cx * cell).round();
    let map_y = (map_view.y + map_view.h * 0.5 - cam.cy * cell).round();
    let kbox_bottom = h - BOTTOM_H - 8.0;
    let kingdoms_box = Rect::new(8.0, 590.0, 244.0, (kbox_bottom - 590.0).max(30.0));
    let list_y = 620.0;
    let show_footer = kbox_bottom - 38.0 - list_y >= 64.0;
    let avail = if show_footer {
        kbox_bottom - 38.0 - list_y
    } else {
        kbox_bottom - 8.0 - list_y
    };
    let max_kingdom_rows = (avail / 32.0).floor().max(1.0) as usize;
    Layout {
        w,
        h,
        map_view,
        map_x,
        map_y,
        cell,
        base_cell,
        zoom: cam.zoom,
        sidebar,
        kingdoms_box,
        list_y,
        max_kingdom_rows,
        show_footer,
    }
}

/// Pointer pick radius in cells for a creature, matching the sprite scale.
pub fn creature_pick_radius(cell: f32) -> f32 {
    let u = (cell / 5.0).round().clamp(1.0, 8.0);
    (3.0 * u).max(6.0) / cell.max(0.1)
}

pub fn powers_page_count() -> usize {
    (TOOLS.len() + GRID_PER_PAGE - 1) / GRID_PER_PAGE
}

/// Cell rectangle for a tool on the given powers page, if it is on that page.
pub fn tool_rect(tool: Tool, page: usize) -> Option<Rect> {
    let idx = TOOLS.iter().position(|t| *t == tool)?;
    let slot = idx.checked_sub(page * GRID_PER_PAGE)?;
    if slot >= GRID_PER_PAGE {
        return None;
    }
    Some(grid_cell_rect(slot))
}

pub fn tab_rect(i: usize) -> Rect {
    Rect::new(8.0 + i as f32 * 60.0, 60.0, 58.0, 20.0)
}

pub fn nav_prev_rect() -> Rect {
    Rect::new(8.0, 86.0, 40.0, 18.0)
}

pub fn nav_next_rect(tab: SidebarTab) -> Rect {
    match tab {
        SidebarTab::Items => Rect::new(196.0, 86.0, 40.0, 18.0),
        _ => Rect::new(100.0, 86.0, 40.0, 18.0),
    }
}

pub fn grid_cell_rect(idx: usize) -> Rect {
    let col = idx % GRID_COLS;
    let row = idx / GRID_COLS;
    Rect::new(10.0 + col as f32 * 122.0, 112.0 + row as f32 * 34.0, 118.0, 30.0)
}

pub fn creatures_page_count() -> usize {
    (ALL_SPECIES.len() + GRID_PER_PAGE - 1) / GRID_PER_PAGE
}

pub fn items_page_count(cat: usize) -> usize {
    let n = items::items_in_cat(cat).len();
    ((n + GRID_PER_PAGE - 1) / GRID_PER_PAGE).max(1)
}

pub fn traits_page_count() -> usize {
    (traits::ALL_TRAITS.len() + GRID_PER_PAGE - 1) / GRID_PER_PAGE
}

pub fn tool_at(x: f32, y: f32, page: usize) -> Option<Tool> {
    TOOLS
        .iter()
        .copied()
        .find(|t| tool_rect(*t, page).map_or(false, |r| r.contains(x, y)))
}

/// Top bar WORLD button, left of SAVE.
pub fn world_btn(l: &Layout) -> Rect {
    Rect::new(save_btn(l).x - 12.0 - 110.0, 13.0, 110.0, 30.0)
}

/// Modal world panel, centered in the map view.
pub fn world_panel_rect(l: &Layout) -> Rect {
    let w = (l.map_view.w - 40.0).min(860.0);
    let h = (l.map_view.h - 40.0).min(560.0);
    Rect::new(
        (l.map_view.x + (l.map_view.w - w) * 0.5).round(),
        (l.map_view.y + (l.map_view.h - h) * 0.5).round(),
        w,
        h,
    )
}

pub fn world_close_rect(l: &Layout) -> Rect {
    let p = world_panel_rect(l);
    Rect::new(p.x + p.w - 38.0, p.y + 10.0, 28.0, 22.0)
}

pub fn world_tab_rect(l: &Layout, i: usize) -> Rect {
    let p = world_panel_rect(l);
    let tw = (p.w - 28.0) / WORLD_TABS.len() as f32;
    Rect::new(p.x + 14.0 + i as f32 * tw, p.y + 42.0, tw - 6.0, 24.0)
}

pub const LAWS_PER_PAGE: usize = 20;

pub fn laws_page_count() -> usize {
    (ALL_LAWS.len() + LAWS_PER_PAGE - 1) / LAWS_PER_PAGE
}

/// Law entry card on the LAWS tab (2 columns, 10 rows per page).
pub fn world_law_rect(l: &Layout, slot: usize) -> Rect {
    let p = world_panel_rect(l);
    let colw = (p.w - 32.0) * 0.5;
    let col = slot / 10;
    let row = slot % 10;
    Rect::new(p.x + 16.0 + col as f32 * colw, p.y + 80.0 + row as f32 * 40.0, colw - 10.0, 36.0)
}

pub fn world_law_page_rect(l: &Layout, dir: usize) -> Rect {
    let p = world_panel_rect(l);
    Rect::new(p.x + 16.0 + dir as f32 * 76.0, p.y + p.h - 34.0, 70.0, 24.0)
}

pub fn law_at(l: &Layout, x: f32, y: f32, page: usize) -> Option<usize> {
    let start = page.min(laws_page_count().saturating_sub(1)) * LAWS_PER_PAGE;
    for slot in 0..LAWS_PER_PAGE {
        let i = start + slot;
        if i >= ALL_LAWS.len() {
            break;
        }
        if world_law_rect(l, slot).contains(x, y) {
            return Some(i);
        }
    }
    None
}

/// Layer buttons on the LAYERS tab.
pub fn world_layer_rect(l: &Layout, i: usize) -> Rect {
    let p = world_panel_rect(l);
    let col = i % 2;
    let row = i / 2;
    Rect::new(p.x + 24.0 + col as f32 * 190.0, p.y + 96.0 + row as f32 * 34.0, 180.0, 28.0)
}

pub fn layer_at(l: &Layout, x: f32, y: f32) -> Option<usize> {
    (0..ALL_LAYERS.len()).find(|&i| world_layer_rect(l, i).contains(x, y))
}

/// Row rectangles used by PLOTS and FAVS lists.
pub fn world_list_row_rect(l: &Layout, i: usize) -> Rect {
    let p = world_panel_rect(l);
    Rect::new(p.x + 16.0, p.y + 92.0 + i as f32 * 30.0, p.w - 32.0, 28.0)
}

/// Options controls (new world, save slot, autosave, hide ui, help).
pub fn world_opt_size_rect(l: &Layout, i: usize) -> Rect {
    let p = world_panel_rect(l);
    let col = i % 4;
    let row = i / 4;
    Rect::new(p.x + 24.0 + col as f32 * 100.0, p.y + 104.0 + row as f32 * 24.0, 94.0, 22.0)
}

pub fn world_opt_template_prev_rect(l: &Layout) -> Rect {
    let p = world_panel_rect(l);
    Rect::new(p.x + 24.0, p.y + 170.0, 26.0, 24.0)
}

pub fn world_opt_template_next_rect(l: &Layout) -> Rect {
    let p = world_panel_rect(l);
    Rect::new(p.x + 386.0, p.y + 170.0, 26.0, 24.0)
}

pub fn world_opt_land_rect(l: &Layout, i: usize) -> Rect {
    let p = world_panel_rect(l);
    Rect::new(p.x + 24.0 + i as f32 * 100.0, p.y + 214.0, 94.0, 22.0)
}

pub fn world_opt_shape_rect(l: &Layout, i: usize) -> Rect {
    let p = world_panel_rect(l);
    Rect::new(p.x + 24.0 + i as f32 * 150.0, p.y + 256.0, 144.0, 22.0)
}

pub fn world_opt_slider_row(l: &Layout, i: usize) -> Rect {
    let p = world_panel_rect(l);
    let col = i % 2;
    let row = i / 2;
    Rect::new(p.x + 24.0 + col as f32 * 196.0, p.y + 292.0 + row as f32 * 16.0, 190.0, 14.0)
}

pub fn world_opt_slider_minus_rect(l: &Layout, i: usize) -> Rect {
    let r = world_opt_slider_row(l, i);
    Rect::new(r.x, r.y, 16.0, 14.0)
}

pub fn world_opt_slider_plus_rect(l: &Layout, i: usize) -> Rect {
    let r = world_opt_slider_row(l, i);
    Rect::new(r.x + r.w - 16.0, r.y, 16.0, 14.0)
}

pub fn world_slot_rect(l: &Layout, i: usize) -> Rect {
    let p = world_panel_rect(l);
    let col = i % 3;
    let row = i / 3;
    Rect::new(p.x + 448.0 + col as f32 * 126.0, p.y + 112.0 + row as f32 * 24.0, 120.0, 22.0)
}

pub fn world_autosave_rect(l: &Layout) -> Rect {
    let p = world_panel_rect(l);
    Rect::new(p.x + 448.0, p.y + 176.0, 240.0, 26.0)
}

pub fn world_hideui_rect(l: &Layout) -> Rect {
    let p = world_panel_rect(l);
    Rect::new(p.x + 448.0, p.y + 210.0, 240.0, 26.0)
}

pub fn world_sound_rect(l: &Layout) -> Rect {
    let p = world_panel_rect(l);
    Rect::new(p.x + 448.0, p.y + 244.0, 240.0, 26.0)
}

pub fn world_volume_rect(l: &Layout) -> Rect {
    let p = world_panel_rect(l);
    Rect::new(p.x + 448.0, p.y + 278.0, 240.0, 26.0)
}

pub fn world_help_btn_rect(l: &Layout) -> Rect {
    let p = world_panel_rect(l);
    Rect::new(p.x + 448.0, p.y + 312.0, 240.0, 26.0)
}

pub fn world_del_slot_rect(l: &Layout) -> Rect {
    let p = world_panel_rect(l);
    Rect::new(p.x + 448.0, p.y + 346.0, 240.0, 26.0)
}

pub fn world_export_rect(l: &Layout) -> Rect {
    let p = world_panel_rect(l);
    Rect::new(p.x + 448.0, p.y + 380.0, 184.0, 26.0)
}

pub fn world_import_rect(l: &Layout) -> Rect {
    let p = world_panel_rect(l);
    Rect::new(p.x + 640.0, p.y + 380.0, 184.0, 26.0)
}

/// World preview box on the OPTIONS tab.
pub fn world_preview_rect(l: &Layout) -> Rect {
    let p = world_panel_rect(l);
    Rect::new(p.x + 448.0, p.y + 418.0, 360.0, 122.0)
}

/// Rename button for the chosen realm on the REALMS tab.
pub fn world_rename_realm_rect(l: &Layout) -> Rect {
    let p = world_panel_rect(l);
    Rect::new(p.x + 292.0, p.y + p.h - 94.0, 170.0, 24.0)
}

/// City row on the REALMS tab. Click it to rename that city.
pub fn world_realm_city_rect(l: &Layout, i: usize) -> Rect {
    let p = world_panel_rect(l);
    Rect::new(
        p.x + 292.0,
        p.y + p.h - 207.0 + i as f32 * 12.0,
        340.0,
        12.0,
    )
}

pub fn world_seed_rect(l: &Layout) -> Rect {
    let p = world_panel_rect(l);
    Rect::new(p.x + 150.0, p.y + 452.0, 260.0, 24.0)
}

pub fn world_make_world_rect(l: &Layout) -> Rect {
    let p = world_panel_rect(l);
    Rect::new(p.x + 24.0, p.y + 486.0, 386.0, 28.0)
}

/// Minimap in the bottom right corner of the map view.
pub fn minimap_rect(l: &Layout) -> Rect {
    let mh = 150.0 * world_h() as f32 / world_w() as f32;
    Rect::new(
        l.map_view.x + l.map_view.w - 150.0 - 10.0,
        l.map_view.y + l.map_view.h - mh - 10.0,
        150.0,
        mh,
    )
}

/// Button shown under the pinned creature panel (row 0 favorite, 1 rename, 2 follow).
fn pinned_button_rect(l: &Layout, g: &Game, id: u64, row: usize) -> Option<Rect> {
    let (lines, _, mask) = pinned_lines(g, id);
    let (bw, bh) = info_box_size(l, &lines, !mask.is_empty());
    let bx = l.map_view.x + 10.0;
    let by = l.map_view.y + 10.0;
    Some(Rect::new(
        bx + bw - 100.0,
        by + bh + 6.0 + row as f32 * 24.0,
        100.0,
        20.0,
    ))
}

/// Favorite toggle button shown under the pinned creature panel.
pub fn pinned_fav_rect(l: &Layout, g: &Game, id: u64) -> Option<Rect> {
    pinned_button_rect(l, g, id, 0)
}

pub fn pinned_rename_rect(l: &Layout, g: &Game, id: u64) -> Option<Rect> {
    pinned_button_rect(l, g, id, 1)
}

pub fn pinned_follow_rect(l: &Layout, g: &Game, id: u64) -> Option<Rect> {
    pinned_button_rect(l, g, id, 2)
}

pub fn pinned_tree_rect(l: &Layout, g: &Game, id: u64) -> Option<Rect> {
    pinned_button_rect(l, g, id, 3)
}

/// One clickable creature box in the family tree panel.
pub struct TreeNodeBox {
    pub rect: Rect,
    pub id: u64,
    pub name: String,
    pub generation: u16,
    pub alive: bool,
    pub focus: bool,
    pub color: u32,
}

/// Screen layout for the family tree panel: panel box, close button, nodes
/// and parent to child links (indices into `nodes`).
pub struct TreeLayout {
    pub panel: Rect,
    pub close: Rect,
    pub nodes: Vec<TreeNodeBox>,
    pub links: Vec<(usize, usize)>,
}

pub fn family_tree_panel_rect(l: &Layout) -> Rect {
    let w = (l.map_view.w - 80.0).clamp(300.0, 620.0);
    let h = (l.map_view.h - 80.0).clamp(220.0, 400.0);
    Rect::new(
        l.map_view.x + l.map_view.w - w - 16.0,
        l.map_view.y + 14.0,
        w,
        h,
    )
}

pub fn family_tree_layout(l: &Layout, g: &Game, focus: u64) -> Option<TreeLayout> {
    let tree = g.family_tree(focus)?;
    let panel = family_tree_panel_rect(l);
    let close = Rect::new(panel.x + panel.w - 72.0, panel.y + 10.0, 62.0, 20.0);
    let rows = tree.rows.len().max(1);
    let top = panel.y + 44.0;
    let bottom = panel.y + panel.h - 30.0;
    let row_h = ((bottom - top) / rows as f32).clamp(30.0, 52.0);
    let inner_x = panel.x + 14.0;
    let inner_w = panel.w - 28.0;
    let node_h = 26.0f32;
    let gap = 8.0f32;
    let mut nodes: Vec<TreeNodeBox> = Vec::new();
    for (ri, row) in tree.rows.iter().enumerate() {
        let n = row.len().max(1) as f32;
        let node_w = ((inner_w - (n - 1.0) * gap) / n).clamp(42.0, 104.0);
        let total = n * node_w + (n - 1.0) * gap;
        let start_x = inner_x + (inner_w - total) * 0.5;
        let cy = top + (ri as f32 + 0.5) * row_h;
        for (ci, &nid) in row.iter().enumerate() {
            let Some(info) = tree.nodes.iter().find(|x| x.id == nid) else {
                continue;
            };
            let rect = Rect::new(
                start_x + ci as f32 * (node_w + gap),
                cy - node_h * 0.5,
                node_w,
                node_h,
            );
            nodes.push(TreeNodeBox {
                rect,
                id: nid,
                name: info.name.clone(),
                generation: info.generation,
                alive: info.alive,
                focus: nid == tree.focus,
                color: info.color,
            });
        }
    }
    let mut links: Vec<(usize, usize)> = Vec::new();
    for &(p, c) in &tree.links {
        let pi = nodes.iter().position(|n| n.id == p);
        let ci = nodes.iter().position(|n| n.id == c);
        if let (Some(pi), Some(ci)) = (pi, ci) {
            links.push((pi, ci));
        }
    }
    Some(TreeLayout {
        panel,
        close,
        nodes,
        links,
    })
}

/// Age entry card on the AGES tab (2 columns, 5 rows).
pub fn world_age_rect(l: &Layout, i: usize) -> Rect {
    let p = world_panel_rect(l);
    let colw = (p.w - 32.0) * 0.5;
    let col = i / 5;
    let row = i % 5;
    Rect::new(p.x + 16.0 + col as f32 * colw, p.y + 80.0 + row as f32 * 84.0, colw - 10.0, 76.0)
}

pub fn world_age_auto_rect(l: &Layout) -> Rect {
    let p = world_panel_rect(l);
    Rect::new(p.x + 16.0, p.y + p.h - 34.0, 190.0, 24.0)
}

/// Map toggle buttons on the REALMS tab (names, tints, night).
pub fn world_toggle_rect(l: &Layout, i: usize) -> Rect {
    let p = world_panel_rect(l);
    Rect::new(p.x + p.w - 212.0, p.y + p.h - 106.0 + i as f32 * 30.0, 196.0, 26.0)
}

/// Realm list row on the REALMS tab.
pub fn world_realm_row_rect(l: &Layout, i: usize) -> Rect {
    let p = world_panel_rect(l);
    Rect::new(p.x + 14.0, p.y + 84.0 + i as f32 * 30.0, 250.0, 28.0)
}

pub fn brush_minus_rect() -> Rect {
    Rect::new(176.0, 86.0, 18.0, 18.0)
}

pub fn brush_plus_rect() -> Rect {
    Rect::new(226.0, 86.0, 18.0, 18.0)
}

pub fn new_world_btn(l: &Layout) -> Rect {
    Rect::new(l.w - 12.0 - 150.0, 13.0, 150.0, 30.0)
}

fn speed_x0(l: &Layout) -> f32 {
    l.w - 12.0 - 150.0 - 12.0 - 178.0
}

pub fn speed_btn(l: &Layout, i: usize) -> Rect {
    let x0 = speed_x0(l);
    Rect::new(x0 + i as f32 * 46.0, 13.0, 40.0, 30.0)
}

pub fn save_btn(l: &Layout) -> Rect {
    Rect::new(speed_x0(l) - 12.0 - 118.0, 13.0, 56.0, 30.0)
}

pub fn load_btn(l: &Layout) -> Rect {
    Rect::new(speed_x0(l) - 12.0 - 56.0, 13.0, 56.0, 30.0)
}

pub fn speed_slot_value(i: usize) -> u32 {
    [0u32, 1, 2, 4][i.min(3)]
}

pub fn top_action(l: &Layout, x: f32, y: f32) -> Option<TopAction> {
    if world_btn(l).contains(x, y) {
        return Some(TopAction::World);
    }
    if save_btn(l).contains(x, y) {
        return Some(TopAction::Save);
    }
    if load_btn(l).contains(x, y) {
        return Some(TopAction::Load);
    }
    if new_world_btn(l).contains(x, y) {
        return Some(TopAction::NewWorld);
    }
    for i in 0..4 {
        if speed_btn(l, i).contains(x, y) {
            return Some(if i == 0 {
                TopAction::TogglePause
            } else {
                TopAction::SetSpeed(speed_slot_value(i))
            });
        }
    }
    None
}

pub fn render_frame(
    buf: &mut [u32],
    pw: usize,
    ph: usize,
    scale: f32,
    g: &Game,
    cam: Camera,
    ui: &FrameInput,
) {
    let w = pw as f32 / scale;
    let h = ph as f32 / scale;
    let l = layout(w, h, cam);
    let mut c = Canvas::new(buf, pw, ph, scale);
    c.clear(BG);

    // Ocean-coloured margin around the world.
    c.rect(
        l.map_view.x,
        l.map_view.y,
        l.map_view.w,
        l.map_view.h,
        0x0B1B27,
    );
    draw_ocean_bg(&mut c, l.map_view, ui.anim);

    render_map(
        &mut c,
        g,
        &l,
        ui.anim,
        ui.selected,
        ui.brush,
        ui.mouse,
        ui.mouse_in_map,
        ui.pinned,
        ui.selected_kingdom,
        ui.tab == SidebarTab::Traits && ui.selected_trait.is_some(),
    );

    if ui.hide_ui {
        draw_text(
            &mut c,
            "F10 - SHOW UI",
            l.map_view.x + 10.0,
            l.map_view.y + l.map_view.h - 16.0,
            1.0,
            0x6A7C88,
        );
        return;
    }
    if !ui.world_open {
        draw_minimap(&mut c, g, &l, ui);
    }

    // Small zoom badge in the map corner while the camera is zoomed in.
    if l.zoom > 1.01 {
        let ztxt = format!("ZOOM {:.1}X", l.zoom);
        let tw = text_width(&ztxt, 1.0);
        let zw = tw + 16.0;
        let zx = l.map_view.x + l.map_view.w - zw - 10.0;
        let zy = l.map_view.y + 10.0;
        c.rect(zx + 2.0, zy + 2.0, zw, 17.0, 0x071014);
        c.rect_alpha(zx, zy, zw, 17.0, 0x0B141A, 220);
        c.rect(zx, zy, 2.0, 17.0, ACCENT);
        c.rect_alpha(zx, zy, zw, 1.0, 0x455C6B, 180);
        draw_text(&mut c, &ztxt, zx + 8.0, zy + 5.0, 1.0, CREAM);
    }

    // --- top bar ---
    draw_top_bar(&mut c, g, &l, ui);
    // --- sidebar ---
    draw_sidebar(&mut c, g, &l, ui);
    // --- bottom hint bar ---
    draw_bottom_bar(&mut c, g, &l, ui);
    // --- toast ---
    if let Some(t) = ui.toast {
        draw_toast(&mut c, g, &l, t);
    }
    // --- pinned creature panel ---
    if let Some(id) = ui.pinned {
        draw_pinned_panel(&mut c, g, &l, id, ui);
        if ui.tree_open {
            draw_family_tree_panel(&mut c, g, &l, id, ui);
        }
    }
    // --- creature hover tooltip ---
    if ui.mouse_in_map {
        if let Some((mx, my)) = ui.mouse {
            let wx = (mx - l.map_x) / l.cell;
            let wy = (my - l.map_y) / l.cell;
            if let Some(cr) = g.creature_at(wx, wy, creature_pick_radius(l.cell)) {
                if Some(cr.id) != ui.pinned {
                    draw_creature_tooltip(&mut c, g, &l, cr, mx, my);
                }
            }
        }
    }
    // --- world panel (modal over the map) ---
    if ui.world_open {
        draw_world_panel(&mut c, g, &l, ui);
    }
    // --- help overlay ---
    if ui.help_open {
        draw_help_panel(&mut c, &l);
    }
    // --- rename text prompt ---
    if let Some(title) = ui.rename_title {
        draw_rename_overlay(&mut c, &l, title, ui.rename_input);
    }
}

fn draw_ocean_bg(c: &mut Canvas, view: Rect, anim: f32) {
    let drift = ((anim * 5.0) as i32).rem_euclid(64);
    let rows = (view.h / 18.0).ceil() as i32;
    for row in 0..rows {
        let y = view.y + row as f32 * 18.0 + 7.0 + ((row * 7) % 5) as f32;
        let mut x = view.x - 64.0 + ((row * 29 + drift) % 64) as f32;
        while x < view.x + view.w {
            c.rect(x, y, 11.0, 1.0, 0x102A3A);
            c.rect(x + 14.0, y + 4.0, 5.0, 1.0, 0x0E2432);
            x += 64.0;
        }
    }
}

fn draw_disc(c: &mut Canvas, cx: f32, cy: f32, r: f32, color: u32) {
    let ri = r.ceil() as i32;
    let mut dy = -ri;
    while dy <= ri {
        let half = (r * r - (dy as f32 + 0.5) * (dy as f32 + 0.5)).max(0.0).sqrt().round();
        if half > 0.0 {
            c.rect(cx - half, cy + dy as f32, half * 2.0, 1.0, color);
        }
        dy += 1;
    }
}

fn draw_sky_icon(c: &mut Canvas, x: f32, y: f32, night: bool, anim: f32) {
    let cx = x + 8.0;
    let cy = y + 8.0;
    if !night {
        let rays = [
            (0.0, -8.0),
            (0.0, 7.0),
            (-8.0, 0.0),
            (7.0, 0.0),
            (-5.5, -5.5),
            (5.5, -5.5),
            (-5.5, 5.5),
            (5.5, 5.5),
        ];
        for (dx, dy) in rays {
            c.rect(cx + dx - 1.0, cy + dy, 2.0, 2.0, 0xFFB23E);
        }
        draw_disc(c, cx, cy, 5.0, 0xFFD45A);
        draw_disc(c, cx, cy, 3.0, 0xFFE88A);
        c.rect(cx - 1.0, cy - 2.0, 2.0, 1.0, 0xFFF6C8);
    } else {
        draw_disc(c, cx, cy, 6.0, 0xD9E6F2);
        draw_disc(c, cx + 3.0, cy - 2.0, 5.0, TOP_BG);
        let tw = ((anim * 1.7).sin() * 0.5 + 0.5) as f32;
        c.rect(cx + 4.0, cy - 5.0, 1.0, 1.0, if tw > 0.3 { 0xFFF3C4 } else { 0x8FA0AC });
        c.rect(cx + 6.0, cy + 2.0, 1.0, 1.0, 0xBFD0DC);
    }
}

fn draw_pause_icon(c: &mut Canvas, r: Rect, color: u32, playing: bool) {
    let cx = r.x + r.w * 0.5;
    let cy = r.y + r.h * 0.5;
    if playing {
        // pause bars
        c.rect(cx - 5.0, cy - 6.0, 4.0, 12.0, color);
        c.rect(cx + 1.0, cy - 6.0, 4.0, 12.0, color);
    } else {
        // play triangle
        c.rect(cx - 3.0, cy - 6.0, 2.0, 12.0, color);
        c.rect(cx - 1.0, cy - 4.0, 2.0, 8.0, color);
        c.rect(cx + 1.0, cy - 2.0, 2.0, 4.0, color);
        c.rect(cx + 3.0, cy - 1.0, 1.0, 2.0, color);
    }
}

fn draw_top_bar(c: &mut Canvas, g: &Game, l: &Layout, ui: &FrameInput) {
    c.rect(0.0, 0.0, l.w, TOP_H, TOP_BG);
    c.rect(0.0, 0.0, l.w, 2.0, 0x1E2932);
    c.rect(0.0, TOP_H - 2.0, l.w, 2.0, 0x2E3F4C);
    c.rect(0.0, TOP_H - 1.0, l.w, 1.0, 0x0A1015);
    // logo compartment
    c.rect(0.0, 0.0, SIDEBAR_W, TOP_H - 2.0, 0x11171C);
    c.rect(SIDEBAR_W - 1.0, 0.0, 1.0, TOP_H - 2.0, 0x2E3F4C);
    draw_logo_badge(c, 18.0, 16.0);
    let logo_y = 18.0;
    draw_text_shadow(c, "RUST", 54.0, logo_y, 3.0, ACCENT_BRIGHT, 0x1B0D06);
    let box_x = 54.0 + text_width("RUST", 3.0) + 18.0;
    draw_text_shadow(c, "BOX", box_x, logo_y, 3.0, CREAM, 0x1B0D06);
    c.rect(54.0, 43.0, 138.0, 2.0, 0x3A2A20);
    c.rect(54.0, 43.0, 46.0, 2.0, ACCENT);

    let st = g.stats();
    let night = g.is_night();

    // TIME with sky icon
    draw_sky_icon(c, 282.0, 20.0, night, ui.anim);
    draw_text(c, "TIME", 304.0, 10.0, 1.0, TEXT_DIM);
    let time_str = format!("{} - DAY {}", g.season_name(), g.season_day());
    draw_text(c, &time_str, 304.0, 25.0, 2.0, CREAM);
    divider(c, 484.0, 14.0);

    stat_block(c, "POPULATION", &st.pop.to_string(), 500.0, GOLD);
    divider(c, 592.0, 14.0);
    stat_block(c, "KINGDOMS", &st.kingdoms.to_string(), 606.0, CREAM);
    divider(c, 678.0, 14.0);
    stat_block(c, "CITIES", &st.cities.to_string(), 692.0, CYAN);
    divider(c, 756.0, 14.0);
    stat_block(c, "WILDLIFE", &st.wildlife().to_string(), 770.0, GREEN);

    // world panel button
    let wr = world_btn(l);
    let whover = ui.hover_top == Some(TopAction::World) || ui.world_open;
    c.rect(wr.x + 2.0, wr.y + 3.0, wr.w, wr.h, 0x090E12);
    c.rect(wr.x, wr.y, wr.w, wr.h, if whover { 0x3A5364 } else { 0x202D37 });
    c.frame(wr.x, wr.y, wr.w, wr.h, if whover { ACCENT_BRIGHT } else { 0x3E5566 }, 1.0);
    c.rect(wr.x + 1.0, wr.y + 1.0, wr.w - 2.0, 1.0, if whover { 0x5F7F93 } else { 0x304656 });
    draw_text_center(
        c,
        "WORLD",
        wr.x + wr.w * 0.5,
        wr.y + 8.0,
        2.0,
        if whover { 0xFFF8EC } else { 0xD7E1E7 },
    );

    // save and load
    for (r, label, action) in [
        (save_btn(l), "SAVE", TopAction::Save),
        (load_btn(l), "LOAD", TopAction::Load),
    ] {
        let hovered = ui.hover_top == Some(action);
        c.rect(r.x + 2.0, r.y + 3.0, r.w, r.h, 0x090E12);
        c.rect(r.x, r.y, r.w, r.h, if hovered { 0x3A5364 } else { 0x202D37 });
        c.frame(r.x, r.y, r.w, r.h, if hovered { ACCENT_BRIGHT } else { 0x3E5566 }, 1.0);
        c.rect(
            r.x + 1.0,
            r.y + 1.0,
            r.w - 2.0,
            1.0,
            if hovered { 0x5F7F93 } else { 0x304656 },
        );
        draw_text_center(
            c,
            label,
            r.x + r.w * 0.5,
            r.y + 8.0,
            2.0,
            if hovered { 0xFFF8EC } else { 0xD7E1E7 },
        );
    }

    // speed controls
    for i in 0..4 {
        let r = speed_btn(l, i);
        let action = if i == 0 {
            TopAction::TogglePause
        } else {
            TopAction::SetSpeed(speed_slot_value(i))
        };
        let active = if i == 0 {
            g.speed == 0
        } else {
            g.speed == speed_slot_value(i)
        };
        let hovered = ui.hover_top == Some(action);
        c.rect(r.x + 2.0, r.y + 3.0, r.w, r.h, 0x090E12);
        let (fill, border) = if active {
            (0xCE6A36, ACCENT_BRIGHT)
        } else if hovered {
            (0x2D414E, 0x5A7688)
        } else {
            (0x1F2B33, 0x354958)
        };
        c.rect(r.x, r.y, r.w, r.h, fill);
        c.frame(r.x, r.y, r.w, r.h, border, 1.0);
        c.rect(r.x + 1.0, r.y + 1.0, r.w - 2.0, 1.0, if active { 0xF2B183 } else { 0x3D5362 });
        let fg = if active { 0xFFF8EC } else if hovered { CREAM } else { 0xC7D3DA };
        if i == 0 {
            draw_pause_icon(c, r, fg, g.speed != 0);
        } else if speed_slot_value(i) == 1 && g.slow && g.speed != 0 {
            draw_text_center(c, "0.5X", r.x + r.w * 0.5, r.y + 10.0, 1.5, fg);
        } else {
            let label = format!("{}X", speed_slot_value(i));
            draw_text_center(c, &label, r.x + r.w * 0.5, r.y + 8.0, 2.0, fg);
        }
    }

    // new world
    let nr = new_world_btn(l);
    let nhover = ui.hover_top == Some(TopAction::NewWorld);
    c.rect(nr.x + 2.0, nr.y + 3.0, nr.w, nr.h, 0x090E12);
    c.rect(nr.x, nr.y, nr.w, nr.h, if nhover { 0x3A5364 } else { 0x283A46 });
    c.frame(nr.x, nr.y, nr.w, nr.h, if nhover { ACCENT_BRIGHT } else { 0x4D687B }, 1.0);
    c.rect(nr.x + 1.0, nr.y + 1.0, nr.w - 2.0, 1.0, if nhover { 0x5F7F93 } else { 0x3A5262 });
    draw_die_icon(c, nr.x + 10.0, nr.y + 8.0);
    draw_text(c, "NEW WORLD", nr.x + 29.0, nr.y + 8.0, 2.0, if nhover { 0xFFF8EC } else { CREAM });
}

fn divider(c: &mut Canvas, x: f32, y: f32) {
    c.rect(x, y, 1.0, 28.0, 0x273742);
    c.rect(x + 1.0, y, 1.0, 28.0, 0x10161B);
}

fn stat_block(c: &mut Canvas, caption: &str, value: &str, x: f32, color: u32) {
    draw_text(c, caption, x + 1.0, 9.0, 1.0, TEXT_DIM);
    draw_text_shadow(c, value, x, 23.0, 3.0, color, 0x0A0F13);
}

fn draw_die_icon(c: &mut Canvas, x: f32, y: f32) {
    // 14x14 die with pips
    c.rect(x, y, 14.0, 14.0, 0x1F262B);
    c.frame(x, y, 14.0, 14.0, 0xEADFC8, 1.0);
    c.frame(x + 1.0, y + 1.0, 12.0, 12.0, 0x7C8A93, 1.0);
    for (dx, dy) in [(3.0f32, 3.0f32), (9.0, 3.0), (6.0, 6.0), (3.0, 9.0), (9.0, 9.0)] {
        c.rect(x + dx, y + dy, 2.0, 2.0, ACCENT_BRIGHT);
    }
}

fn draw_grid_cell(c: &mut Canvas, r: Rect, selected: bool, hovered: bool) {
    c.rect(r.x + 1.0, r.y + 1.0, r.w, r.h, 0x0B1116);
    let (fill, border, thick) = if selected {
        (TILE_SEL, ACCENT_BRIGHT, 2.0)
    } else if hovered {
        (TILE_HOVER, BORDER_LIGHT, 1.0)
    } else {
        (TILE, BORDER, 1.0)
    };
    c.rect(r.x, r.y, r.w, r.h, fill);
    c.frame(r.x, r.y, r.w, r.h, border, thick);
    if selected {
        c.rect(r.x + 2.0, r.y + 2.0, r.w - 4.0, 1.0, 0x4A6474);
        c.rect(r.x + 2.0, r.y + r.h - 3.0, r.w - 4.0, 1.0, 0x22323D);
    } else if hovered {
        c.rect(r.x + 1.0, r.y + 1.0, r.w - 2.0, 1.0, 0x3A5060);
    }
}

fn draw_info_panel(c: &mut Canvas, info: Rect) {
    c.rect(info.x, info.y, info.w, info.h, INFO_BG);
    c.frame(info.x, info.y, info.w, info.h, 0x2E404D, 1.0);
}

fn draw_nav_button(c: &mut Canvas, r: Rect, label: &str, hovered: bool) {
    let (fill, border) = if hovered {
        (0x314653, ACCENT_BRIGHT)
    } else {
        (0x1F2B33, 0x3B4F5D)
    };
    c.rect(r.x, r.y, r.w, r.h, fill);
    c.frame(r.x, r.y, r.w, r.h, border, 1.0);
    draw_text_center(c, label, r.x + r.w * 0.5, r.y + 6.0, 1.0, CREAM);
}

fn draw_brush_row(c: &mut Canvas, ui: &FrameInput) {
    draw_text_right(c, "BRUSH", 170.0, 92.0, 1.0, TEXT_DIM);
    let minus = brush_minus_rect();
    let plus = brush_plus_rect();
    for (r, hovered, is_plus) in [
        (minus, ui.brush_hover == 1, false),
        (plus, ui.brush_hover == 2, true),
    ] {
        draw_nav_button(c, r, if is_plus { "+" } else { "-" }, hovered);
    }
    draw_text_center(c, &ui.brush.to_string(), 210.0, 93.0, 1.0, CREAM);
}

fn category_color(cat: ToolCategory) -> u32 {
    match cat {
        ToolCategory::Terrain => GREEN,
        ToolCategory::Life => GOLD,
        ToolCategory::Nature => PURPLE,
        ToolCategory::Chaos => 0xFF7A6B,
        ToolCategory::Other => CYAN,
    }
}

/// Living kingdoms sorted by power: (kingdom id, population, city count).
pub fn kingdom_rows(g: &Game) -> Vec<(u16, u32, u32)> {
    let mut list: Vec<(u16, u32, u32)> = Vec::new();
    for k in g.kingdoms.iter().skip(1) {
        if !k.alive {
            continue;
        }
        let mut power = 0u32;
        let mut city_count = 0u32;
        for city in &g.cities {
            if city.alive && city.kingdom == k.id {
                power += city.pop;
                city_count += 1;
            }
        }
        list.push((k.id, power, city_count));
    }
    list.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    list
}

pub fn kingdom_row_rect(l: &Layout, row: usize) -> Rect {
    Rect::new(8.0, l.list_y + row as f32 * 32.0, 244.0, 32.0)
}

fn draw_sidebar(c: &mut Canvas, g: &Game, l: &Layout, ui: &FrameInput) {
    c.rect(0.0, TOP_H, SIDEBAR_W, l.sidebar.h, PANEL);
    c.rect(0.0, TOP_H, SIDEBAR_W, 2.0, 0x202C35);
    c.rect(SIDEBAR_W - 2.0, TOP_H, 2.0, l.sidebar.h, 0x0B1115);
    c.rect(SIDEBAR_W - 3.0, TOP_H, 1.0, l.sidebar.h, BORDER);

    // Tabs: powers, creatures, items, traits.
    let tabs = [
        (SidebarTab::Powers, "POWERS"),
        (SidebarTab::Creatures, "CREATURES"),
        (SidebarTab::Items, "ITEMS"),
        (SidebarTab::Traits, "TRAITS"),
    ];
    for (i, (tab, label)) in tabs.iter().enumerate() {
        let r = tab_rect(i);
        let active = ui.tab == *tab;
        let hovered = ui.mouse.map_or(false, |(mx, my)| r.contains(mx, my));
        let fill = if active {
            TILE_SEL
        } else if hovered {
            TILE_HOVER
        } else {
            TILE
        };
        let border = if active {
            ACCENT_BRIGHT
        } else if hovered {
            BORDER_LIGHT
        } else {
            BORDER
        };
        c.rect(r.x, r.y, r.w, r.h, fill);
        c.frame(r.x, r.y, r.w, r.h, border, if active { 2.0 } else { 1.0 });
        draw_text_center(
            c,
            label,
            r.x + r.w * 0.5,
            r.y + 7.0,
            1.0,
            if active { 0xFFF8EA } else { 0xD6E0E6 },
        );
    }
    let info = Rect::new(8.0, INFO_Y, 244.0, 58.0);
    match ui.tab {
        SidebarTab::Powers => {
            let pages = powers_page_count();
            let page = ui.powers_page.min(pages.saturating_sub(1));
            let label = format!("{}/{}", page + 1, pages);
            draw_text_center(c, &label, 74.0, 92.0, 1.0, TEXT_DIM);
            let prev = nav_prev_rect();
            let next = nav_next_rect(SidebarTab::Powers);
            draw_nav_button(c, prev, "PREV", ui.mouse.map_or(false, |(mx, my)| prev.contains(mx, my)));
            draw_nav_button(c, next, "NEXT", ui.mouse.map_or(false, |(mx, my)| next.contains(mx, my)));
            draw_brush_row(c, ui);
            let start = page * GRID_PER_PAGE;
            for slot in 0..GRID_PER_PAGE {
                let idx = start + slot;
                if idx >= TOOLS.len() {
                    break;
                }
                let tool = TOOLS[idx];
                let r = grid_cell_rect(slot);
                let selected = ui.selected == Some(tool);
                let hovered = ui.hover_tool == Some(tool);
                draw_grid_cell(c, r, selected, hovered);
                let (tx, tw) = if let Some(kind) = tool.spawn_kind() {
                    draw_species_icon(c, kind, r.x + 6.0, r.y + 9.0, 1.0);
                    (r.x + 25.0, r.w - 31.0)
                } else {
                    draw_icon(c, tool.icon(), r.x + 8.0, r.y + 7.0, 2.0);
                    (r.x + 40.0, r.w - 46.0)
                };
                let name = fit_text(tool.label(), 1.0, tw);
                draw_text(
                    c,
                    &name,
                    tx,
                    r.y + 12.0,
                    1.0,
                    if selected { 0xFFF8EA } else { 0xD6E0E6 },
                );
            }
            draw_info_panel(c, info);
            match ui.selected {
                Some(tool) => {
                    let col = category_color(tool.category());
                    c.rect(info.x + 1.0, info.y + 1.0, 3.0, info.h - 2.0, col);
                    let title = fit_text(tool.label(), 2.0, 226.0);
                    draw_text(c, &title, info.x + 11.0, info.y + 7.0, 2.0, CREAM);
                    let lines = wrap_text(tool.desc(), 36);
                    for (i, line) in lines.iter().take(2).enumerate() {
                        draw_text(c, line, info.x + 11.0, info.y + 27.0 + i as f32 * 10.0, 1.0, TEXT_DIM);
                    }
                }
                None => {
                    c.rect(info.x + 1.0, info.y + 1.0, 3.0, info.h - 2.0, 0x566A78);
                    draw_text(c, "NO POWER", info.x + 11.0, info.y + 7.0, 2.0, CREAM);
                    let lines = wrap_text("Pick a power above, then click or drag on the world.", 36);
                    for (i, line) in lines.iter().take(2).enumerate() {
                        draw_text(c, line, info.x + 11.0, info.y + 27.0 + i as f32 * 10.0, 1.0, TEXT_DIM);
                    }
                }
            }
        }
        SidebarTab::Creatures => {
            let pages = creatures_page_count();
            let page = ui.species_page.min(pages.saturating_sub(1));
            let label = format!("{}/{}", page + 1, pages);
            draw_text_center(c, &label, 74.0, 92.0, 1.0, TEXT_DIM);
            let prev = nav_prev_rect();
            let next = nav_next_rect(SidebarTab::Creatures);
            draw_nav_button(c, prev, "PREV", ui.mouse.map_or(false, |(mx, my)| prev.contains(mx, my)));
            draw_nav_button(c, next, "NEXT", ui.mouse.map_or(false, |(mx, my)| next.contains(mx, my)));
            draw_brush_row(c, ui);
            let start = page * GRID_PER_PAGE;
            for slot in 0..GRID_PER_PAGE {
                let idx = start + slot;
                if idx >= ALL_SPECIES.len() {
                    break;
                }
                let kind = ALL_SPECIES[idx];
                let r = grid_cell_rect(slot);
                let selected = ui.selected_species == Some(kind);
                let hovered = ui.mouse.map_or(false, |(mx, my)| r.contains(mx, my));
                draw_grid_cell(c, r, selected, hovered);
                draw_species_icon(c, kind, r.x + 6.0, r.y + 9.0, 1.0);
                let name = fit_text(kind.name(), 1.0, r.w - 30.0);
                draw_text(
                    c,
                    &name,
                    r.x + 25.0,
                    r.y + 12.0,
                    1.0,
                    if selected { 0xFFF8EA } else { 0xD6E0E6 },
                );
            }
            draw_info_panel(c, info);
            match ui.selected_species {
                Some(kind) => {
                    c.rect(info.x + 1.0, info.y + 1.0, 3.0, info.h - 2.0, GOLD);
                    let title = fit_text(kind.name(), 2.0, 150.0);
                    draw_text(c, &title, info.x + 11.0, info.y + 7.0, 2.0, CREAM);
                    draw_text_right(
                        c,
                        kind.info().group.label(),
                        info.x + info.w - 8.0,
                        info.y + 11.0,
                        1.0,
                        TEXT_DIM,
                    );
                    let lines = wrap_text(kind.info().desc, 36);
                    for (i, line) in lines.iter().take(2).enumerate() {
                        draw_text(c, line, info.x + 11.0, info.y + 27.0 + i as f32 * 10.0, 1.0, TEXT_DIM);
                    }
                }
                None => {
                    c.rect(info.x + 1.0, info.y + 1.0, 3.0, info.h - 2.0, GOLD);
                    draw_text(c, "CREATURES", info.x + 11.0, info.y + 7.0, 1.0, CREAM);
                    let lines = wrap_text("PICK A CREATURE, THEN CLICK THE MAP TO SPAWN IT.", 40);
                    for (i, line) in lines.iter().take(2).enumerate() {
                        draw_text(c, line, info.x + 11.0, info.y + 27.0 + i as f32 * 10.0, 1.0, TEXT_DIM);
                    }
                }
            }
        }
        SidebarTab::Items => {
            let cat = ui.item_cat.min(ALL_CATS.len() - 1);
            let pages = items_page_count(cat);
            let page = ui.item_page.min(pages.saturating_sub(1));
            let label = format!("{} {}/{}", ALL_CATS[cat].label(), page + 1, pages);
            let label = fit_text(&label, 1.0, 144.0);
            draw_text_center(c, &label, 122.0, 92.0, 1.0, TEXT_DIM);
            let prev = nav_prev_rect();
            let next = nav_next_rect(SidebarTab::Items);
            draw_nav_button(c, prev, "PREV", ui.mouse.map_or(false, |(mx, my)| prev.contains(mx, my)));
            draw_nav_button(c, next, "NEXT", ui.mouse.map_or(false, |(mx, my)| next.contains(mx, my)));
            let ids = items::items_in_cat(cat);
            let start = page * GRID_PER_PAGE;
            for slot in 0..GRID_PER_PAGE {
                let idx = start + slot;
                if idx >= ids.len() {
                    break;
                }
                let id = ids[idx];
                let item = &items::items()[id];
                let r = grid_cell_rect(slot);
                let selected = ui.selected_item == Some(id);
                let hovered = ui.mouse.map_or(false, |(mx, my)| r.contains(mx, my));
                draw_grid_cell(c, r, selected, hovered);
                if g.is_fav_item(id) {
                    c.frame(r.x, r.y, r.w, r.h, GOLD, 1.0);
                    c.rect(r.x + r.w - 9.0, r.y + 4.0, 5.0, 5.0, GOLD);
                }
                draw_item_icon(c, item, r.x + 6.0, r.y + 9.0, 1.0);
                let name = fit_text(&item.name, 1.0, r.w - 38.0);
                draw_text(
                    c,
                    &name,
                    r.x + 25.0,
                    r.y + 12.0,
                    1.0,
                    if selected { 0xFFF8EA } else { 0xD6E0E6 },
                );
            }
            draw_info_panel(c, info);
            match ui.selected_item {
                Some(id) => {
                    let item = &items::items()[id];
                    c.rect(info.x + 1.0, info.y + 1.0, 3.0, info.h - 2.0, GOLD);
                    let title = fit_text(&item.name, 2.0, 226.0);
                    draw_text(c, &title, info.x + 11.0, info.y + 7.0, 2.0, CREAM);
                    let lines = wrap_text(&item.desc(), 36);
                    for (i, line) in lines.iter().take(2).enumerate() {
                        draw_text(c, line, info.x + 11.0, info.y + 27.0 + i as f32 * 10.0, 1.0, TEXT_DIM);
                    }
                }
                None => {
                    c.rect(info.x + 1.0, info.y + 1.0, 3.0, info.h - 2.0, GOLD);
                    draw_text(c, "ITEMS", info.x + 11.0, info.y + 7.0, 2.0, CREAM);
                    let lines = wrap_text("PICK AN ITEM ABOVE. GEAR ARMS CREATURES. FOOD HEALS THEM.", 40);
                    for (i, line) in lines.iter().take(2).enumerate() {
                        draw_text(c, line, info.x + 11.0, info.y + 27.0 + i as f32 * 10.0, 1.0, TEXT_DIM);
                    }
                }
            }
        }
        SidebarTab::Traits => {
            let pages = traits_page_count();
            let page = ui.trait_page.min(pages.saturating_sub(1));
            let label = format!("{}/{}", page + 1, pages);
            draw_text_center(c, &label, 74.0, 92.0, 1.0, TEXT_DIM);
            let prev = nav_prev_rect();
            let next = nav_next_rect(SidebarTab::Traits);
            draw_nav_button(c, prev, "PREV", ui.mouse.map_or(false, |(mx, my)| prev.contains(mx, my)));
            draw_nav_button(c, next, "NEXT", ui.mouse.map_or(false, |(mx, my)| next.contains(mx, my)));
            draw_brush_row(c, ui);
            let start = page * GRID_PER_PAGE;
            for slot in 0..GRID_PER_PAGE {
                let idx = start + slot;
                if idx >= traits::ALL_TRAITS.len() {
                    break;
                }
                let kind = traits::ALL_TRAITS[idx];
                let info_t = kind.info();
                let r = grid_cell_rect(slot);
                let selected = ui.selected_trait == Some(kind);
                let hovered = ui.mouse.map_or(false, |(mx, my)| r.contains(mx, my));
                draw_grid_cell(c, r, selected, hovered);
                draw_trait_icon(c, kind, r.x + 6.0, r.y + 9.0, 1.0);
                let name = fit_text(info_t.name, 1.0, r.w - 30.0);
                let text_col = if selected {
                    0xFFF8EA
                } else if info_t.sign > 0 {
                    0xC4E8C8
                } else if info_t.sign < 0 {
                    0xF0B8A8
                } else {
                    0xD6E0E6
                };
                draw_text(c, &name, r.x + 25.0, r.y + 12.0, 1.0, text_col);
            }
            draw_info_panel(c, info);
            match ui.selected_trait {
                Some(kind) => {
                    let info_t = kind.info();
                    c.rect(info.x + 1.0, info.y + 1.0, 3.0, info.h - 2.0, info_t.cat.color());
                    let title = fit_text(info_t.name, 2.0, 150.0);
                    draw_text(c, &title, info.x + 11.0, info.y + 7.0, 2.0, CREAM);
                    let side = format!(
                        "{} - {}",
                        info_t.cat.label(),
                        if info_t.sign > 0 {
                            "GOOD"
                        } else if info_t.sign < 0 {
                            "BAD"
                        } else {
                            "NEUTRAL"
                        }
                    );
                    let side = fit_text(&side, 1.0, 92.0);
                    draw_text_right(
                        c,
                        &side,
                        info.x + info.w - 8.0,
                        info.y + 11.0,
                        1.0,
                        info_t.cat.color(),
                    );
                    let lines = wrap_text(info_t.desc, 36);
                    for (i, line) in lines.iter().take(2).enumerate() {
                        draw_text(c, line, info.x + 11.0, info.y + 27.0 + i as f32 * 10.0, 1.0, TEXT_DIM);
                    }
                }
                None => {
                    c.rect(info.x + 1.0, info.y + 1.0, 3.0, info.h - 2.0, 0x566A78);
                    draw_text(c, "TRAITS", info.x + 11.0, info.y + 7.0, 2.0, CREAM);
                    let lines = wrap_text("PICK A TRAIT, THEN USE THE BRUSH ON THE MAP TO ADD OR REMOVE IT.", 40);
                    for (i, line) in lines.iter().take(2).enumerate() {
                        draw_text(c, line, info.x + 11.0, info.y + 27.0 + i as f32 * 10.0, 1.0, TEXT_DIM);
                    }
                }
            }
        }
    }

    // Kingdom panel
    let kb = l.kingdoms_box;
    c.rect(kb.x, kb.y, kb.w, kb.h, KINGDOM_BOX);
    c.frame(kb.x, kb.y, kb.w, kb.h, 0x2A3A45, 1.0);
    c.rect(kb.x + 1.0, kb.y + 1.0, kb.w - 2.0, 1.0, 0x1D2A33);
    draw_text(c, "KINGDOMS", kb.x + 8.0, kb.y + 8.0, 2.0, CREAM);

    // Build sorted list of living kingdoms by power.
    let list = kingdom_rows(g);
    let count_label = format!("{} REALMS", list.len());
    draw_text_right(c, &count_label, kb.x + kb.w - 8.0, kb.y + 12.0, 1.0, TEXT_DIM);

    let max_rows = l.max_kingdom_rows;
    let show_more = list.len() > max_rows;
    let shown = if show_more { max_rows.saturating_sub(1) } else { list.len().min(max_rows) };
    for (row, &(kid, power, city_count)) in list.iter().take(shown).enumerate() {
        let k = &g.kingdoms[kid as usize];
        let ry = l.list_y + row as f32 * 32.0;
        if ui.selected_kingdom == Some(k.id) {
            c.frame(10.0, ry + 1.0, 240.0, 30.0, 0xF2C14E, 1.0);
        }
        // swatch
        c.rect(15.0, ry + 6.0, 18.0, 18.0, 0x0B1116);
        c.rect(16.0, ry + 7.0, 16.0, 16.0, k.color);
        c.rect(16.0, ry + 7.0, 16.0, 2.0, mix(k.color, 0xFFFFFF, 0.32));
        c.rect(16.0, ry + 14.0, 16.0, 2.0, shade(k.color, 0.78));
        // name
        let at_war = g.kingdom_at_war(k.id);
        let name_max = if at_war { 140.0 } else { 188.0 };
        let name = fit_text(&k.name, 2.0, name_max);
        draw_text(c, &name, 38.0, ry + 1.0, 2.0, CREAM);
        // details
        let sub = format!(
            "{} - POP {} - {} {}",
            k.race.plural(),
            power,
            city_count,
            if city_count == 1 { "CITY" } else { "CITIES" }
        );
        let sub = fit_text(&sub, 1.0, if at_war { 168.0 } else { 194.0 });
        draw_text(c, &sub, 38.0, ry + 18.0, 1.0, TEXT_DIM);
        if at_war {
            let br = Rect::new(210.0, ry + 6.0, 34.0, 12.0);
            c.rect(br.x, br.y, br.w, br.h, 0x4B221F);
            c.frame(br.x, br.y, br.w, br.h, 0xC45A4F, 1.0);
            draw_text_center(c, "WAR", br.x + br.w * 0.5, br.y + 3.0, 1.0, 0xFFA093);
        }
        if row + 1 < shown || show_more {
            c.rect(kb.x + 8.0, ry + 31.0, kb.w - 16.0, 1.0, 0x1F2D37);
        }
    }
    if show_more {
        let more = list.len() - shown;
        let ry = l.list_y + shown as f32 * 32.0;
        draw_text_center(
            c,
            &format!("+{} MORE KINGDOMS", more),
            kb.x + kb.w * 0.5,
            ry + 10.0,
            1.0,
            TEXT_DIM,
        );
    }
    if list.is_empty() {
        draw_text_center(
            c,
            "NO KINGDOMS YET",
            kb.x + kb.w * 0.5,
            l.list_y + 20.0,
            1.0,
            TEXT_FAINT,
        );
        draw_text_center(
            c,
            "PLANT A VILLAGE WITH THE LIFE POWERS",
            kb.x + kb.w * 0.5,
            l.list_y + 34.0,
            1.0,
            TEXT_FAINT,
        );
    }

    if l.show_footer {
        let st = g.stats();
        let fy = kb.y + kb.h - 31.0;
        c.rect(kb.x + 8.0, fy, kb.w - 16.0, 1.0, 0x273742);
        let war_count = g.wars.len();
        let other_wild = st.wild.saturating_sub(st.sheep + st.wolves);
        let line1 = format!(
            "{} CITIES - {} SHEEP - {} WOLVES - {} MORE",
            st.cities, st.sheep, st.wolves, other_wild
        );
        draw_text(c, &fit_text(&line1, 1.0, kb.w - 20.0), kb.x + 10.0, fy + 6.0, 1.0, TEXT_FAINT);
        let line2 = format!(
            "SEED {} - {} {}",
            g.seed,
            war_count,
            if war_count == 1 { "WAR" } else { "WARS" }
        );
        draw_text(
            c,
            &fit_text(&line2, 1.0, kb.w - 20.0),
            kb.x + 10.0,
            fy + 17.0,
            1.0,
            TEXT_FAINT,
        );
    }
}

fn draw_bottom_bar(c: &mut Canvas, g: &Game, l: &Layout, ui: &FrameInput) {
    let y = l.h - BOTTOM_H;
    c.rect(0.0, y, l.w, BOTTOM_H, BOTTOM_BG);
    c.rect(0.0, y, l.w, 1.0, 0x2A3A45);
    let ty = y + 10.0;
    let hint = "LMB USE  -  RMB CLEAR  -  WHEEL ZOOM  -  MMB/WASD PAN  -  F FIT  -  F5/F9 SAVE/LOAD  -  F6/F7 SLOT  -  SPACE PAUSE  -  H HIDE UI  -  F1 HELP";
    draw_text(c, hint, 12.0, ty, 1.0, 0x7F919C);
    if ui.mouse_in_map {
        if let Some((x, y)) = ui.hover_world {
            if x >= 0 && y >= 0 && (x as usize) < world_w() && (y as usize) < world_h() {
                let info = g.tile_info(x as usize, y as usize);
                let room = l.w - 36.0 - text_width(hint, 1.0) - 16.0;
                let info = fit_text(&info, 1.0, room.max(140.0));
                draw_text_right(c, &info, l.w - 12.0, ty, 1.0, CREAM);
                return;
            }
        }
    }
    let seed = format!("SEED {}", g.seed);
    draw_text_right(c, &seed, l.w - 12.0, ty, 1.0, 0x586A76);
}

fn draw_toast(c: &mut Canvas, g: &Game, l: &Layout, t: &Toast) {
    if t.time <= 0.0 || t.text.is_empty() {
        return;
    }
    let size = 2.0;
    let tw = text_width(&t.text, size);
    let pw = tw + 38.0;
    let ph = 30.0;
    if pw > l.map_view.w - 20.0 {
        return;
    }
    let px = l.map_view.x + ((l.map_view.w - pw) * 0.5).round();
    let py = TOP_H + 16.0 + ((g.shake * 6.0) as f32).round();
    let fade_secs = (t.duration * 0.14).clamp(0.25, 0.55);
    let fade = (t.time / fade_secs).clamp(0.0, 1.0);
    let alpha = (fade * 255.0) as u8;
    c.rect_alpha(px + 2.0, py + 3.0, pw, ph, 0x030608, (alpha as u32 * 140 / 255) as u8);
    c.rect_alpha(px, py, pw, ph, 0x0D151A, (alpha as u32 * 240 / 255) as u8);
    c.frame(px, py, pw, ph, mix(0x0D151A, t.color, fade), 1.0);
    c.rect(px, py, 4.0, ph, t.color);
    draw_text(c, &t.text, px + 20.0, py + 8.0, size, CREAM);
}

fn status_color(name: &str) -> u32 {
    match name {
        "BURNING" => 0xFF9A4E,
        "BLEEDING" => 0xF06A5A,
        "POISONED" => 0x8FE08F,
        "STUNNED" => 0xFFE27A,
        "BLESSED" => 0xF2C14E,
        _ => 0xB687F5,
    }
}

fn draw_creature_tooltip(c: &mut Canvas, g: &Game, l: &Layout, cr: &Creature, mx: f32, my: f32) {
    let (lines, accent) = creature_info_lines(g, cr);
    let (bw, bh) = info_box_size(l, &lines, !cr.traits.is_empty());
    let mut bx = mx + 14.0;
    let mut by = my + 14.0;
    if bx + bw > l.map_view.x + l.map_view.w - 6.0 {
        bx = mx - 14.0 - bw;
    }
    if by + bh > l.map_view.y + l.map_view.h - 6.0 {
        by = my - 14.0 - bh;
    }
    bx = bx.max(l.map_view.x + 6.0);
    by = by.max(l.map_view.y + 6.0);
    draw_info_box(c, l, &lines, accent, bx, by, cr.traits);
}

fn pinned_lines(g: &Game, id: u64) -> (Vec<(String, u32)>, u32, TraitMask) {
    let mut lines: Vec<(String, u32)> = vec![(String::from("PINNED CREATURE"), GOLD)];
    let accent;
    let mut icon_mask = TraitMask::EMPTY;
    match g.creature_by_id(id) {
        Some(cr) => {
            icon_mask = cr.traits;
            let (mut info, acc) = creature_info_lines(g, cr);
            accent = acc;
            lines.append(&mut info);
        }
        None => {
            lines.push((String::from("THIS CREATURE DIED"), 0xF06A5A));
            accent = 0xF06A5A;
        }
    }
    lines.push((String::from("CLICK AGAIN TO UNPIN"), TEXT_FAINT));
    (lines, accent, icon_mask)
}

fn draw_pinned_panel(c: &mut Canvas, g: &Game, l: &Layout, id: u64, ui: &FrameInput) {
    let (lines, accent, icon_mask) = pinned_lines(g, id);
    let bx = l.map_view.x + 10.0;
    let by = l.map_view.y + 10.0;
    draw_info_box(c, l, &lines, accent, bx, by, icon_mask);
    let fav = g.creature_by_id(id).map_or(false, |cr| cr.favorite);
    let rows: [(Option<Rect>, &str, bool); 4] = [
        (
            pinned_fav_rect(l, g, id),
            if fav { "FAVORITE: ON" } else { "FAVORITE: OFF" },
            fav,
        ),
        (pinned_rename_rect(l, g, id), "RENAME", false),
        (
            pinned_follow_rect(l, g, id),
            if ui.follow { "FOLLOW: ON" } else { "FOLLOW: OFF" },
            ui.follow,
        ),
        (
            pinned_tree_rect(l, g, id),
            if ui.tree_open { "TREE: ON" } else { "TREE: OFF" },
            ui.tree_open,
        ),
    ];
    for (rect, lbl, on) in rows {
        let Some(r) = rect else {
            continue;
        };
        let hov = ui.mouse.map_or(false, |(mx, my)| r.contains(mx, my));
        c.set_clip(l.map_view.x, l.map_view.y, l.map_view.w, l.map_view.h);
        c.rect(r.x + 2.0, r.y + 2.0, r.w, r.h, 0x030608);
        c.rect(
            r.x,
            r.y,
            r.w,
            r.h,
            if on {
                0x4A3A16
            } else if hov {
                TILE_HOVER
            } else {
                TILE
            },
        );
        c.frame(
            r.x,
            r.y,
            r.w,
            r.h,
            if on { GOLD } else { BORDER_LIGHT },
            1.0,
        );
        draw_text_center(
            c,
            lbl,
            r.x + r.w * 0.5,
            r.y + 6.5,
            1.0,
            if on { GOLD } else { CREAM },
        );
        c.reset_clip();
    }
}

fn draw_family_tree_panel(c: &mut Canvas, g: &Game, l: &Layout, id: u64, ui: &FrameInput) {
    let Some(tl) = family_tree_layout(l, g, id) else {
        return;
    };
    let p = tl.panel;
    c.set_clip(l.map_view.x, l.map_view.y, l.map_view.w, l.map_view.h);
    c.rect_alpha(p.x + 3.0, p.y + 3.0, p.w, p.h, 0x030608, 170);
    c.rect_alpha(p.x, p.y, p.w, p.h, 0x0E181E, 246);
    c.frame(p.x, p.y, p.w, p.h, 0x4A6474, 1.0);
    c.rect(p.x, p.y, p.w, 3.0, 0xD8B8D8);
    let name = g
        .creature_by_id(id)
        .map(|cr| cr.name.clone())
        .or_else(|| {
            g.fallen
                .iter()
                .find(|f| f.id == id)
                .map(|f| f.name.clone())
        })
        .unwrap_or_default();
    let title = if name.is_empty() {
        String::from("FAMILY TREE")
    } else {
        format!("FAMILY TREE - {}", name)
    };
    draw_text(
        c,
        &fit_text(&title, 2.0, p.w - 100.0),
        p.x + 14.0,
        p.y + 12.0,
        2.0,
        CREAM,
    );
    let hovc = ui.mouse.map_or(false, |(mx, my)| tl.close.contains(mx, my));
    c.rect(
        tl.close.x,
        tl.close.y,
        tl.close.w,
        tl.close.h,
        if hovc { TILE_HOVER } else { TILE },
    );
    c.frame(
        tl.close.x,
        tl.close.y,
        tl.close.w,
        tl.close.h,
        BORDER_LIGHT,
        1.0,
    );
    draw_text_center(
        c,
        "CLOSE",
        tl.close.x + tl.close.w * 0.5,
        tl.close.y + 6.5,
        1.0,
        CREAM,
    );
    // Parent to child links.
    for &(pi, ci) in &tl.links {
        let a = &tl.nodes[pi];
        let b = &tl.nodes[ci];
        let x0 = a.rect.x + a.rect.w * 0.5;
        let y0 = a.rect.y + a.rect.h;
        let x1 = b.rect.x + b.rect.w * 0.5;
        let y1 = b.rect.y;
        let mid = (y0 + y1) * 0.5;
        c.line_alpha(x0, y0, x0, mid, 0x6A8496, 1.5, 180);
        c.line_alpha(x0, mid, x1, mid, 0x6A8496, 1.5, 180);
        c.line_alpha(x1, mid, x1, y1, 0x6A8496, 1.5, 180);
    }
    // Creature boxes.
    for n in &tl.nodes {
        let hov = ui.mouse.map_or(false, |(mx, my)| n.rect.contains(mx, my));
        let bg = if !n.alive {
            0x181418
        } else if n.focus {
            0x2A2A1C
        } else if hov {
            TILE_HOVER
        } else {
            0x16232B
        };
        c.rect(n.rect.x + 1.5, n.rect.y + 1.5, n.rect.w, n.rect.h, 0x030608);
        c.rect(n.rect.x, n.rect.y, n.rect.w, n.rect.h, bg);
        c.frame(
            n.rect.x,
            n.rect.y,
            n.rect.w,
            n.rect.h,
            if n.focus {
                GOLD
            } else if hov {
                BORDER_LIGHT
            } else {
                BORDER
            },
            if n.focus { 2.0 } else { 1.0 },
        );
        c.rect(
            n.rect.x + 2.0,
            n.rect.y + 2.0,
            3.0,
            n.rect.h - 4.0,
            if n.alive {
                n.color
            } else {
                shade(n.color, 0.55)
            },
        );
        let label = fit_text(&n.name, 1.0, n.rect.w - 10.0);
        draw_text(
            c,
            &label,
            n.rect.x + 8.0,
            n.rect.y + 4.0,
            1.0,
            if n.alive { CREAM } else { TEXT_FAINT },
        );
        draw_text(
            c,
            &format!("GEN {}", n.generation),
            n.rect.x + 8.0,
            n.rect.y + 14.0,
            1.0,
            if n.alive { TEXT_DIM } else { TEXT_FAINT },
        );
    }
    draw_text_center(
        c,
        "CLICK A LIVING RELATIVE TO OPEN ITS PAGE",
        p.x + p.w * 0.5,
        p.y + p.h - 18.0,
        1.0,
        TEXT_FAINT,
    );
    c.reset_clip();
}

fn info_box_size(l: &Layout, lines: &[(String, u32)], has_icons: bool) -> (f32, f32) {
    let pad = 8.0;
    let line_h = 11.0;
    let tw = lines
        .iter()
        .map(|(s, _)| text_width(s, 1.0))
        .fold(0.0f32, f32::max);
    let bw = (tw + pad * 2.0 + 6.0).min(l.map_view.w - 12.0);
    let mut bh = lines.len() as f32 * line_h + pad * 2.0 - 2.0;
    if has_icons {
        bh += 12.0;
    }
    (bw, bh)
}

fn draw_info_box(
    c: &mut Canvas,
    l: &Layout,
    lines: &[(String, u32)],
    accent: u32,
    bx: f32,
    by: f32,
    icon_mask: TraitMask,
) {
    let pad = 8.0;
    let line_h = 11.0;
    let has_icons = !icon_mask.is_empty();
    let (bw, bh) = info_box_size(l, lines, has_icons);
    c.set_clip(l.map_view.x, l.map_view.y, l.map_view.w, l.map_view.h);
    c.rect_alpha(bx + 2.0, by + 2.0, bw, bh, 0x030608, 150);
    c.rect_alpha(bx, by, bw, bh, 0x101A20, 242);
    c.frame(bx, by, bw, bh, 0x4A6474, 1.0);
    c.rect(bx, by, 3.0, bh, accent);
    let mut ty = by + pad - 1.0;
    for (i, (text, col)) in lines.iter().enumerate() {
        let text = fit_text(text, 1.0, bw - pad * 2.0 - 2.0);
        draw_text(c, &text, bx + pad + 2.0, ty, 1.0, *col);
        ty += line_h;
        if i == 0 && has_icons {
            let mut ix = bx + pad + 2.0;
            for (n, k) in icon_mask.iter().enumerate() {
                if n >= 12 {
                    let more = icon_mask.len() as usize - 12;
                    draw_text(c, &format!("+{}", more), ix, ty + 2.0, 1.0, TEXT_DIM);
                    break;
                }
                draw_trait_icon(c, k, ix, ty + 1.0, 1.0);
                ix += 12.0;
            }
            ty += 12.0;
        }
    }
}

fn trait_lines(cr: &Creature) -> Vec<String> {
    let names: Vec<&'static str> = cr.traits.iter().map(|k| k.name()).collect();
    if names.is_empty() {
        return Vec::new();
    }
    let total = names.len();
    let mut out: Vec<String> = Vec::new();
    let mut cur = String::from("TRAITS: ");
    let mut used = 0usize;
    while used < total {
        if out.len() == 3 {
            cur.push_str(&format!("+{} MORE", total - used));
            break;
        }
        let name = names[used];
        let empty = cur.ends_with(": ") || cur.trim().is_empty();
        let sep = if empty { "" } else { ", " };
        if !empty && cur.len() + sep.len() + name.len() > 46 {
            out.push(std::mem::take(&mut cur));
            cur = String::from("  ");
            continue;
        }
        cur.push_str(sep);
        cur.push_str(name);
        used += 1;
    }
    if !cur.trim().is_empty() {
        out.push(cur);
    }
    out
}

fn draw_world_panel(c: &mut Canvas, g: &Game, l: &Layout, ui: &FrameInput) {
    let p = world_panel_rect(l);
    c.set_clip(l.map_view.x, l.map_view.y, l.map_view.w, l.map_view.h);
    c.rect_alpha(l.map_view.x, l.map_view.y, l.map_view.w, l.map_view.h, 0x04080B, 140);
    c.reset_clip();
    c.rect_alpha(p.x + 3.0, p.y + 4.0, p.w, p.h, 0x020406, 180);
    c.rect(p.x, p.y, p.w, p.h, 0x111B22);
    c.frame(p.x, p.y, p.w, p.h, 0x4A6474, 1.0);
    c.rect(p.x + 1.0, p.y + 1.0, p.w - 2.0, 1.0, 0x2A3D49);
    draw_text(c, "WORLD", p.x + 16.0, p.y + 14.0, 2.0, CREAM);
    let age_lbl = g.age.label();
    let age_w = text_width(age_lbl, 1.0);
    draw_text_right(c, age_lbl, p.x + p.w - 54.0, p.y + 18.0, 1.0, g.age.color());
    let _ = age_w;
    let cr = world_close_rect(l);
    let close_h = ui.mouse.map_or(false, |(mx, my)| cr.contains(mx, my));
    c.rect(cr.x, cr.y, cr.w, cr.h, if close_h { 0x4A2A22 } else { 0x243541 });
    c.frame(cr.x, cr.y, cr.w, cr.h, if close_h { ACCENT_BRIGHT } else { 0x3E5566 }, 1.0);
    draw_text_center(c, "X", cr.x + cr.w * 0.5, cr.y + 7.0, 1.0, CREAM);
    for (i, tab) in WORLD_TABS.iter().enumerate() {
        let r = world_tab_rect(l, i);
        let active = ui.world_tab == *tab;
        let hov = ui.mouse.map_or(false, |(mx, my)| r.contains(mx, my));
        let fill = if active {
            TILE_SEL
        } else if hov {
            TILE_HOVER
        } else {
            TILE
        };
        let border = if active {
            ACCENT_BRIGHT
        } else if hov {
            BORDER_LIGHT
        } else {
            BORDER
        };
        c.rect(r.x, r.y, r.w, r.h, fill);
        c.frame(r.x, r.y, r.w, r.h, border, if active { 2.0 } else { 1.0 });
        draw_text_center(
            c,
            tab.label(),
            r.x + r.w * 0.5,
            r.y + 8.0,
            1.0,
            if active { 0xFFF8EA } else { 0xD6E0E6 },
        );
    }
    c.set_clip(p.x + 1.0, p.y + 70.0, p.w - 2.0, p.h - 72.0);
    match ui.world_tab {
        WorldTab::Laws => draw_laws_tab(c, g, l, p, ui),
        WorldTab::Ages => draw_ages_tab(c, g, l, p, ui),
        WorldTab::Realms => draw_realms_tab(c, g, l, p, ui),
        WorldTab::Layers => draw_layers_tab(c, g, l, p, ui),
        WorldTab::Plots => draw_plots_tab(c, g, l, p),
        WorldTab::Favs => draw_favs_tab(c, g, p),
        WorldTab::Stats => draw_stats_tab(c, g, p),
        WorldTab::Log => draw_log_tab(c, g, p),
        WorldTab::Options => draw_options_tab(c, l, p, ui),
    }
    c.reset_clip();
}

fn draw_laws_tab(c: &mut Canvas, g: &Game, l: &Layout, p: Rect, ui: &FrameInput) {
    let mut on_count = 0;
    for law in ALL_LAWS.iter() {
        if g.laws.get(*law) {
            on_count += 1;
        }
    }
    let pages = laws_page_count();
    let page = ui.laws_page.min(pages.saturating_sub(1));
    let start = page * LAWS_PER_PAGE;
    for slot in 0..LAWS_PER_PAGE {
        let i = start + slot;
        if i >= ALL_LAWS.len() {
            break;
        }
        let law = &ALL_LAWS[i];
        let r = world_law_rect(l, slot);
        let on = g.laws.get(*law);
        let hov = ui.mouse.map_or(false, |(mx, my)| r.contains(mx, my));
        c.rect(
            r.x,
            r.y,
            r.w,
            r.h,
            if hov {
                TILE_HOVER
            } else if on {
                0x1E3030
            } else {
                TILE
            },
        );
        c.frame(
            r.x,
            r.y,
            r.w,
            r.h,
            if on {
                0x4F7F62
            } else if hov {
                BORDER_LIGHT
            } else {
                BORDER
            },
            1.0,
        );
        let pill = Rect::new(r.x + r.w - 46.0, r.y + 10.0, 36.0, 16.0);
        c.rect(
            pill.x,
            pill.y,
            pill.w,
            pill.h,
            if on { 0x3E8A5A } else { 0x2A343C },
        );
        c.frame(
            pill.x,
            pill.y,
            pill.w,
            pill.h,
            if on { GREEN } else { 0x4A5A66 },
            1.0,
        );
        draw_text_center(
            c,
            if on { "ON" } else { "OFF" },
            pill.x + pill.w * 0.5,
            pill.y + 5.0,
            1.0,
            if on { 0xEAFBEF } else { 0x9AA8B2 },
        );
        draw_text(
            c,
            &fit_text(law.label(), 1.0, r.w - 62.0),
            r.x + 8.0,
            r.y + 6.0,
            1.0,
            if on { CREAM } else { 0xC7D3DA },
        );
        draw_text(
            c,
            &fit_text(law.desc(), 1.0, r.w - 16.0),
            r.x + 8.0,
            r.y + 20.0,
            1.0,
            TEXT_DIM,
        );
    }
    let fy = p.y + p.h - 26.0;
    for dir in 0..2 {
        let r = world_law_page_rect(l, dir);
        let hov = ui.mouse.map_or(false, |(mx, my)| r.contains(mx, my));
        let label = if dir == 0 { "PREV" } else { "NEXT" };
        draw_nav_button(c, r, label, hov);
    }
    draw_text_center(
        c,
        &format!("PAGE {}/{}", page + 1, pages),
        p.x + 186.0,
        p.y + p.h - 26.0,
        1.0,
        TEXT_DIM,
    );
    draw_text(c, "CLICK A LAW TO TURN IT ON OR OFF.", p.x + 260.0, fy, 1.0, TEXT_FAINT);
    draw_text_right(
        c,
        &format!("{} LAWS ON", on_count),
        p.x + p.w - 16.0,
        fy,
        1.0,
        TEXT_DIM,
    );
}

fn draw_ages_tab(c: &mut Canvas, g: &Game, l: &Layout, p: Rect, ui: &FrameInput) {
    for (i, age) in ALL_AGES.iter().enumerate() {
        let r = world_age_rect(l, i);
        let cur = g.age == *age;
        let hov = ui.mouse.map_or(false, |(mx, my)| r.contains(mx, my));
        c.rect(
            r.x,
            r.y,
            r.w,
            r.h,
            if cur {
                0x22333D
            } else if hov {
                TILE_HOVER
            } else {
                TILE
            },
        );
        c.frame(
            r.x,
            r.y,
            r.w,
            r.h,
            if cur {
                age.color()
            } else if hov {
                BORDER_LIGHT
            } else {
                BORDER
            },
            if cur { 2.0 } else { 1.0 },
        );
        c.rect(r.x + 8.0, r.y + 8.0, 8.0, 8.0, age.color());
        draw_text(
            c,
            age.label(),
            r.x + 22.0,
            r.y + 8.0,
            2.0,
            if cur { 0xFFF8EA } else { CREAM },
        );
        if cur {
            draw_text_right(c, "NOW", r.x + r.w - 8.0, r.y + 8.0, 1.0, GOLD);
        }
        let lines = wrap_text(age.desc(), 58);
        for (j, line) in lines.iter().take(2).enumerate() {
            draw_text(
                c,
                line,
                r.x + 10.0,
                r.y + 30.0 + j as f32 * 12.0,
                1.0,
                TEXT_DIM,
            );
        }
        if cur {
            let bar_w = r.w - 20.0;
            let prog = g.age_progress();
            c.rect(r.x + 10.0, r.y + r.h - 12.0, bar_w, 4.0, 0x0E161B);
            c.rect(
                r.x + 10.0,
                r.y + r.h - 12.0,
                (bar_w * prog).max(1.0),
                4.0,
                age.color(),
            );
        }
    }
    let ar = world_age_auto_rect(l);
    let hov = ui.mouse.map_or(false, |(mx, my)| ar.contains(mx, my));
    c.rect(
        ar.x,
        ar.y,
        ar.w,
        ar.h,
        if g.age_auto {
            0x1E3030
        } else if hov {
            TILE_HOVER
        } else {
            TILE
        },
    );
    c.frame(
        ar.x,
        ar.y,
        ar.w,
        ar.h,
        if g.age_auto {
            0x4F7F62
        } else if hov {
            BORDER_LIGHT
        } else {
            BORDER
        },
        1.0,
    );
    draw_text_center(
        c,
        if g.age_auto {
            "AUTO AGES: ON"
        } else {
            "AUTO AGES: OFF"
        },
        ar.x + ar.w * 0.5,
        ar.y + 9.0,
        1.0,
        if g.age_auto { GREEN } else { TEXT_DIM },
    );
    draw_text_right(
        c,
        "CLICK AN AGE TO START IT. TURNS OFF AUTO AGES.",
        p.x + p.w - 16.0,
        p.y + p.h - 26.0,
        1.0,
        TEXT_FAINT,
    );
}

fn draw_realms_tab(c: &mut Canvas, g: &Game, l: &Layout, p: Rect, ui: &FrameInput) {
    let list = kingdom_rows(g);
    let left_x = p.x + 14.0;
    draw_text(c, "REALMS", left_x, p.y + 76.0, 1.0, TEXT_DIM);
    if list.is_empty() {
        draw_text(c, "NO KINGDOMS YET", left_x, p.y + 102.0, 1.0, TEXT_FAINT);
    }
    let mut chosen: Option<u16> = ui
        .selected_kingdom
        .filter(|k| g.kingdoms.get(*k as usize).map_or(false, |kd| kd.alive));
    if chosen.is_none() {
        chosen = list.first().map(|(k, _, _)| *k);
    }
    for (i, &(kid, power, cities)) in list.iter().take(12).enumerate() {
        let r = world_realm_row_rect(l, i);
        let k = &g.kingdoms[kid as usize];
        let sel = chosen == Some(kid);
        let hov = ui.mouse.map_or(false, |(mx, my)| r.contains(mx, my));
        c.rect(
            r.x,
            r.y,
            r.w,
            r.h,
            if sel {
                TILE_SEL
            } else if hov {
                TILE_HOVER
            } else {
                0x1A262E
            },
        );
        c.frame(
            r.x,
            r.y,
            r.w,
            r.h,
            if sel { GOLD } else { BORDER },
            if sel { 2.0 } else { 1.0 },
        );
        c.rect(r.x + 8.0, r.y + 6.0, 14.0, 14.0, k.color);
        draw_text(
            c,
            &fit_text(&k.name, 1.0, r.w - 100.0),
            r.x + 30.0,
            r.y + 5.0,
            1.0,
            CREAM,
        );
        draw_text(
            c,
            &format!("{} - {} - {} CITIES", k.race.plural(), power, cities),
            r.x + 30.0,
            r.y + 16.0,
            1.0,
            TEXT_DIM,
        );
    }
    // Details of the chosen realm on the right.
    let rx = p.x + 280.0;
    let rw = p.w - 296.0;
    c.rect(rx, p.y + 76.0, 1.0, p.h - 156.0, 0x263742);
    let Some(kid) = chosen else {
        draw_toggles(c, g, l, ui);
        return;
    };
    let k = &g.kingdoms[kid as usize];
    let mut y = p.y + 78.0;
    draw_text(c, &fit_text(&k.name, 2.0, rw), rx + 12.0, y, 2.0, k.color);
    y += 24.0;
    let (pop, cities): (u32, u32) = list
        .iter()
        .find(|(id, _, _)| *id == kid)
        .map(|(_, p, c)| (*p, *c))
        .unwrap_or((0, 0));
    draw_text(
        c,
        &format!("{} - POP {} - {} CITIES", k.race.plural(), pop, cities),
        rx + 12.0,
        y,
        1.0,
        CREAM,
    );
    y += 14.0;
    let king_name = if k.king != 0 {
        g.creature_by_id(k.king)
            .map(|c| c.name.clone())
            .unwrap_or_else(|| String::from("NO KING"))
    } else {
        String::from("NO KING")
    };
    let king_ref = if k.king != 0 {
        g.creature_by_id(k.king)
    } else {
        None
    };
    match king_ref {
        Some(kr) => {
            let txt = format!(
                "KING: {} - DIP {} WAR {} STW {} INT {}",
                kr.name, kr.diplo, kr.warfare, kr.steward, kr.intel
            );
            draw_text(c, &fit_text(&txt, 1.0, rw), rx + 12.0, y, 1.0, GOLD);
        }
        None => {
            draw_text(c, &format!("KING: {}", king_name), rx + 12.0, y, 1.0, GOLD);
        }
    }
    y += 13.0;
    let kc_gold: f32 = g
        .cities
        .iter()
        .filter(|ct| ct.alive && ct.kingdom == kid)
        .map(|ct| ct.gold)
        .sum();
    let leader_name = g
        .cities
        .iter()
        .filter(|ct| ct.alive && ct.kingdom == kid)
        .find_map(|ct| g.creature_by_id(ct.leader).map(|cr| cr.name.clone()))
        .unwrap_or_else(|| String::from("NONE"));
    let gold_txt = format!(
        "GOLD {:.0} - TREASURY {:.0} - LEADER {}",
        kc_gold, k.treasury, leader_name
    );
    draw_text(c, &fit_text(&gold_txt, 1.0, rw), rx + 12.0, y, 1.0, 0xF2C14E);
    y += 13.0;
    if let Some(cl) = g.clans.get(k.clan as usize) {
        draw_text(
            c,
            &fit_text(
                &format!("CLAN {} - LV {} - PRESTIGE {:.0}", cl.name, cl.level, cl.prestige),
                1.0,
                rw,
            ),
            rx + 12.0,
            y,
            1.0,
            0xA9C7D8,
        );
        y += 13.0;
    }
    if let Some(cul) = g.cultures.get(k.culture as usize) {
        let tr = trait_labels(cul.traits, &CULTURE_TRAITS);
        let txt = if tr.is_empty() {
            format!("CULTURE: {} LV {} - {:.0}%", cul.name, cul.level, cul.knowledge)
        } else {
            format!(
                "CULTURE: {} LV {} - {:.0}% ({})",
                cul.name,
                cul.level,
                cul.knowledge,
                tr.join(", ")
            )
        };
        draw_text(c, &fit_text(&txt, 1.0, rw), rx + 12.0, y, 1.0, PURPLE);
        y += 13.0;
    }
    if let Some(rel) = g.religions.get(k.religion as usize) {
        let tr = trait_labels(rel.traits, &RELIGION_TRAITS);
        let txt = if tr.is_empty() {
            format!("RELIGION: {} LV {} - {:.0}%", rel.name, rel.level, rel.knowledge)
        } else {
            format!(
                "RELIGION: {} LV {} - {:.0}% ({})",
                rel.name,
                rel.level,
                rel.knowledge,
                tr.join(", ")
            )
        };
        draw_text(c, &fit_text(&txt, 1.0, rw), rx + 12.0, y, 1.0, CYAN);
        y += 13.0;
    }
    if let Some(lang) = g.languages.get(k.language as usize) {
        let tr = trait_labels(lang.traits, &LANGUAGE_TRAITS);
        let txt = if tr.is_empty() {
            format!("TONGUE: {} LV {}", lang.name, lang.level)
        } else {
            format!("TONGUE: {} LV {} ({})", lang.name, lang.level, tr.join(", "))
        };
        draw_text(c, &fit_text(&txt, 1.0, rw), rx + 12.0, y, 1.0, 0x8FD88A);
        y += 13.0;
    }
    // Alliances
    let mut allies: Vec<String> = Vec::new();
    for al in g.alliances.iter().filter(|a| a.alive) {
        if al.members.contains(&kid) {
            for &m in &al.members {
                if m != kid {
                    if let Some(o) = g.kingdoms.get(m as usize) {
                        allies.push(o.name.clone());
                    }
                }
            }
        }
    }
    let ally_txt = if allies.is_empty() {
        String::from("ALLIES: NONE")
    } else {
        format!("ALLIES: {}", allies.join(", "))
    };
    draw_text(c, &fit_text(&ally_txt, 1.0, rw), rx + 12.0, y, 1.0, GREEN);
    y += 13.0;
    let mut foes: Vec<String> = Vec::new();
    for w in &g.wars {
        let other = if w.a == kid {
            Some(w.b)
        } else if w.b == kid {
            Some(w.a)
        } else {
            None
        };
        if let Some(o) = other.and_then(|o| g.kingdoms.get(o as usize)) {
            foes.push(o.name.clone());
        }
    }
    let war_txt = if foes.is_empty() {
        String::from("AT WAR WITH: NONE")
    } else {
        format!("AT WAR WITH: {}", foes.join(", "))
    };
    draw_text(c, &fit_text(&war_txt, 1.0, rw), rx + 12.0, y, 1.0, 0xFF9A8A);
    y += 13.0;
    // Active armies of this realm with their captains.
    let realm_armies: Vec<&Army> = g.armies.iter().filter(|a| a.kingdom == kid).collect();
    if !realm_armies.is_empty() && y < p.y + p.h - 250.0 {
        for a in realm_armies.iter().take(3) {
            let cap = if a.captain != 0 {
                g.creature_by_id(a.captain)
                    .map(|c| c.name.clone())
                    .unwrap_or_else(|| String::from("FALLEN"))
            } else {
                String::from("NONE")
            };
            let phase = match a.phase {
                0 => "GATHER",
                1 => "MARCH",
                2 => "SIEGE",
                _ => "RETURN",
            };
            let line = format!(
                "ARMY {} - {} MEN - CAPTAIN {} - {}",
                a.name, a.soldiers, cap, phase
            );
            draw_text(c, &fit_text(&line, 1.0, rw), rx + 12.0, y, 1.0, 0xFFD49A);
            y += 13.0;
            if y > p.y + p.h - 240.0 {
                break;
            }
        }
        let _ = y;
    }
    // Families and subspecies tied to this realm race.
    if y < p.y + p.h - 232.0 {
        let fam_n = g
            .families
            .iter()
            .filter(|f| f.alive && f.kind.race() == Some(k.race))
            .count();
        let sub_n = g
            .subspecies
            .iter()
            .filter(|s| s.alive && s.kind.race() == Some(k.race))
            .count();
        draw_text(
            c,
            &format!("FAMILIES {} - SUBSPECIES {}", fam_n, sub_n),
            rx + 12.0,
            y,
            1.0,
            0xD8B8D8,
        );
        y += 13.0;
        let _ = y;
    }
    // Rename button and clickable city list, anchored at the bottom left.
    let rr = world_rename_realm_rect(l);
    let rhov = ui.mouse.map_or(false, |(mx, my)| rr.contains(mx, my));
    c.rect(rr.x, rr.y, rr.w, rr.h, if rhov { TILE_HOVER } else { TILE });
    c.frame(rr.x, rr.y, rr.w, rr.h, if rhov { BORDER_LIGHT } else { BORDER }, 1.0);
    draw_text_center(c, "RENAME REALM", rr.x + rr.w * 0.5, rr.y + 8.0, 1.0, CREAM);
    draw_text(
        c,
        "CITIES (CLICK TO RENAME)",
        rx + 12.0,
        p.y + p.h - 220.0,
        1.0,
        TEXT_DIM,
    );
    let mut shown = 0;
    for cty in g.cities.iter().filter(|ct| ct.alive && ct.kingdom == kid) {
        if shown >= 7 {
            break;
        }
        let row = world_realm_city_rect(l, shown);
        let chov = ui.mouse.map_or(false, |(mx, my)| row.contains(mx, my));
        if chov {
            c.rect(row.x - 4.0, row.y - 1.0, row.w, row.h + 1.0, TILE_HOVER);
        }
        let line = format!(
            "{} - POP {} - LOY {:.0}% - WOOD {:.0}",
            cty.name, cty.pop, cty.loyalty, cty.wood
        );
        draw_text(
            c,
            &fit_text(&line, 1.0, row.w - 8.0),
            row.x,
            row.y,
            1.0,
            if chov { 0xFFF8EC } else { CREAM },
        );
        shown += 1;
    }
    draw_toggles(c, g, l, ui);
}

fn draw_toggles(c: &mut Canvas, g: &Game, l: &Layout, ui: &FrameInput) {
    let items = [
        ("CITY NAMES", g.show_names),
        ("TERRITORY COLORS", g.show_tint),
        ("NIGHT SHADE", g.show_night),
    ];
    for (i, &(label, on)) in items.iter().enumerate() {
        let r = world_toggle_rect(l, i);
        let hov = ui.mouse.map_or(false, |(mx, my)| r.contains(mx, my));
        c.rect(
            r.x,
            r.y,
            r.w,
            r.h,
            if on {
                0x1E3030
            } else if hov {
                TILE_HOVER
            } else {
                TILE
            },
        );
        c.frame(
            r.x,
            r.y,
            r.w,
            r.h,
            if on {
                0x4F7F62
            } else if hov {
                BORDER_LIGHT
            } else {
                BORDER
            },
            1.0,
        );
        draw_text(c, label, r.x + 8.0, r.y + 10.0, 1.0, CREAM);
        draw_text_right(
            c,
            if on { "ON" } else { "OFF" },
            r.x + r.w - 8.0,
            r.y + 10.0,
            1.0,
            if on { GREEN } else { TEXT_DIM },
        );
    }
}

fn draw_option_button(
    c: &mut Canvas,
    r: Rect,
    label: &str,
    selected: bool,
    hov: bool,
    color: u32,
) {
    c.rect(
        r.x,
        r.y,
        r.w,
        r.h,
        if selected {
            0x22333D
        } else if hov {
            TILE_HOVER
        } else {
            TILE
        },
    );
    c.frame(
        r.x,
        r.y,
        r.w,
        r.h,
        if selected { color } else if hov { BORDER_LIGHT } else { BORDER },
        if selected { 2.0 } else { 1.0 },
    );
    draw_text_center(
        c,
        &fit_text(label, 1.0, r.w - 8.0),
        r.x + r.w * 0.5,
        r.y + r.h * 0.5 - 3.0,
        1.0,
        if selected { 0xFFF8EA } else { CREAM },
    );
}

fn draw_layers_tab(c: &mut Canvas, g: &Game, l: &Layout, p: Rect, ui: &FrameInput) {
    draw_text(c, "MAP LAYER", p.x + 24.0, p.y + 78.0, 1.0, TEXT_DIM);
    for (i, layer) in ALL_LAYERS.iter().enumerate() {
        let r = world_layer_rect(l, i);
        let sel = g.layer == *layer;
        let hov = ui.mouse.map_or(false, |(mx, my)| r.contains(mx, my));
        let col = match layer {
            Layer::None => TEXT_DIM,
            Layer::Kingdom => GOLD,
            Layer::Culture => PURPLE,
            Layer::Religion => CYAN,
            Layer::Language => 0x8FD88A,
            Layer::Clan => 0xE67EB5,
            Layer::Relations => 0xFF9A8A,
            Layer::Army => 0xE05D5D,
            Layer::Alliance => 0x8FE08F,
            Layer::Village => 0xF2C14E,
            Layer::Family => 0xE67EB5,
            Layer::Subspecies => 0x9CCB4A,
        };
        draw_option_button(c, r, layer.label(), sel, hov, col);
    }
    let hx = p.x + 430.0;
    c.rect(hx, p.y + 78.0, 1.0, p.h - 120.0, 0x263742);
    draw_text(c, "COLOR THE LAND BY LAYER", hx + 14.0, p.y + 80.0, 1.0, CREAM);
    let info: Vec<&str> = match g.layer {
        Layer::None => vec![
            "NO LAYER IS SHOWN.",
            "",
            "PICK A LAYER TO SEE WHO",
            "BELONGS TO WHAT.",
        ],
        Layer::Kingdom => vec![
            "LAND IS COLORED BY ITS",
            "KINGDOM.",
            "",
            "USE TERRITORY COLORS IN",
            "REALMS TO TURN IT OFF.",
        ],
        Layer::Culture => vec![
            "LAND SHOWS THE CULTURE",
            "OF ITS CITY.",
            "OPEN REALMS TO READ THE",
            "TRAITS OF A CULTURE.",
        ],
        Layer::Religion => vec![
            "LAND SHOWS THE FAITH",
            "OF ITS CITY.",
            "TEMPLES AND PRIESTS",
            "GROW IT OVER TIME.",
        ],
        Layer::Language => vec![
            "LAND SHOWS THE TONGUE",
            "OF ITS CITY.",
            "EACH TONGUE HAS ITS OWN",
            "TRAITS AND LEVEL.",
        ],
        Layer::Clan => vec![
            "LAND SHOWS THE ROYAL",
            "CLAN OF ITS KINGDOM.",
            "CLAN PRESTIGE GROWS",
            "WITH ITS PEOPLE.",
        ],
        Layer::Relations => vec![
            "GREEN: ALLY",
            "RED: AT WAR",
            "GREY: NEUTRAL",
            "",
            "SHOWN TOWARD THE CHOSEN",
            "REALM IN THE REALMS TAB.",
        ],
        Layer::Army => vec![
            "RED: REALM HAS AN ARMY",
            "IN THE FIELD.",
            "",
            "GREY: NO ARMY RAISED.",
        ],
        Layer::Alliance => vec![
            "COLOR SHOWS THE ALLIANCE",
            "THAT EACH REALM BELONGS TO.",
            "",
            "GREY: NO ALLIANCE.",
        ],
        Layer::Village => vec![
            "LAND IS COLORED BY ITS",
            "VILLAGE AND REALM.",
            "",
            "EACH VILLAGE GETS A SHADE.",
        ],
        Layer::Family => vec![
            "LAND SHOWS THE ROYAL",
            "FAMILY OF ITS REALM.",
            "",
            "OLD FAMILIES KEEP POWER.",
        ],
        Layer::Subspecies => vec![
            "LAND SHOWS THE PEOPLE",
            "WHO LIVE THERE.",
            "",
            "EACH SPECIES GETS A COLOR.",
        ],
    };
    for (i, line) in info.iter().enumerate() {
        draw_text(c, line, hx + 14.0, p.y + 104.0 + i as f32 * 14.0, 1.0, if i == 0 && g.layer != Layer::None { CREAM } else { TEXT_DIM });
    }
}

fn draw_plots_tab(c: &mut Canvas, g: &Game, l: &Layout, p: Rect) {
    draw_text(c, "ACTIVE PLOTS", p.x + 18.0, p.y + 76.0, 1.0, TEXT_DIM);
    if g.plots.is_empty() {
        draw_text(
            c,
            "NO PLOTS YET. KINGS PLAN WHEN THEY HAVE POWER",
            p.x + 18.0,
            p.y + 98.0,
            1.0,
            TEXT_FAINT,
        );
        draw_text(
            c,
            "AND THEIR STATS ARE HIGH ENOUGH.",
            p.x + 18.0,
            p.y + 114.0,
            1.0,
            TEXT_FAINT,
        );
        return;
    }
    for (i, plot) in g.plots.iter().take(14).enumerate() {
        let y = world_list_row_rect(l, i).y;
        let kind_col = match plot.kind {
            PlotKind::NewWar
            | PlotKind::Rebellion
            | PlotKind::RiteWrath
            | PlotKind::RiteSummon
            | PlotKind::RiteQuake
            | PlotKind::RiteStars
            | PlotKind::RiteStorm
            | PlotKind::RiteDemons
            | PlotKind::RitePlants
            | PlotKind::RiteSkeletons
            | PlotKind::RiteLies
            | PlotKind::RiteTempest
            | PlotKind::RiteInfernalWrath
            | PlotKind::RiteInfiniteEdges
            | PlotKind::RiteAbyss
            | PlotKind::RiteUndead => 0xFF9A8A,
            PlotKind::Peace
            | PlotKind::NewAlliance
            | PlotKind::RiteMercy
            | PlotKind::RiteShield
            | PlotKind::RiteAscend
            | PlotKind::RiteEntangle
            | PlotKind::RiteFracturedMinds
            | PlotKind::RiteHarvest
            | PlotKind::RiteEternalBrew => GREEN,
            _ => CYAN,
        };
        c.rect(p.x + 18.0, y, p.w - 36.0, 25.0, 0x1A262E);
        c.frame(p.x + 18.0, y, p.w - 36.0, 25.0, BORDER, 1.0);
        draw_text(c, &fit_text(&plot.text, 1.0, p.w - 160.0), p.x + 26.0, y + 8.0, 1.0, kind_col);
        draw_text_right(c, plot.kind.label(), p.x + p.w - 92.0, y + 8.0, 1.0, TEXT_DIM);
        let frac = (plot.progress / plot.need.max(0.1)).clamp(0.0, 1.0);
        c.rect(p.x + p.w - 86.0, y + 10.0, 56.0, 5.0, 0x0E161B);
        c.rect(p.x + p.w - 86.0, y + 10.0, (56.0 * frac).max(1.0), 5.0, kind_col);
    }
    draw_text(
        c,
        "PLOTS FINISH ON THEIR OWN. KILL THE PLOTTER TO STOP ONE.",
        p.x + 18.0,
        p.y + p.h - 26.0,
        1.0,
        TEXT_FAINT,
    );
}

fn draw_favs_tab(c: &mut Canvas, g: &Game, p: Rect) {
    draw_text(c, "FAVORITE CREATURES", p.x + 18.0, p.y + 76.0, 1.0, GOLD);
    let favs: Vec<&Creature> = g.creatures.iter().filter(|cr| cr.favorite && cr.hp > 0.0).collect();
    if favs.is_empty() {
        draw_text(
            c,
            "NONE YET. PIN A CREATURE, THEN CLICK FAVORITE.",
            p.x + 18.0,
            p.y + 96.0,
            1.0,
            TEXT_FAINT,
        );
    }
    for (i, cr) in favs.iter().take(8).enumerate() {
        let y = p.y + 96.0 + i as f32 * 22.0;
        let kname = g
            .kingdoms
            .get(cr.kingdom as usize)
            .map(|k| k.name.clone())
            .unwrap_or_else(|| String::from("WILD"));
        let line = format!(
            "{} - {} - LV {} - {}",
            cr.name,
            cr.kind.name(),
            cr.level,
            kname
        );
        c.rect(p.x + 18.0, y + 2.0, 5.0, 5.0, GOLD);
        draw_text(c, &fit_text(&line, 1.0, p.w - 70.0), p.x + 30.0, y, 1.0, CREAM);
    }
    let iy = p.y + 300.0;
    draw_text(c, "FAVORITE ITEMS", p.x + 18.0, iy, 1.0, GOLD);
    if g.fav_items.is_empty() {
        draw_text(
            c,
            "RIGHT CLICK AN ITEM IN THE ITEMS TAB TO MARK IT.",
            p.x + 18.0,
            iy + 20.0,
            1.0,
            TEXT_FAINT,
        );
    }
    let list = items::items();
    for (i, &it) in g.fav_items.iter().take(8).enumerate() {
        let y = iy + 20.0 + i as f32 * 22.0;
        let name = list
            .get(it as usize)
            .map(|x| x.name.to_string())
            .unwrap_or_else(|| String::from("?"));
        c.rect(p.x + 18.0, y + 2.0, 5.0, 5.0, GOLD);
        draw_text(c, &fit_text(&name, 1.0, p.w - 70.0), p.x + 30.0, y, 1.0, CREAM);
    }
    draw_text(
        c,
        "FAVORITES GET MORE HEALTH AND LIFE. THE INFINITY COIN SPARES THEM.",
        p.x + 18.0,
        p.y + p.h - 26.0,
        1.0,
        TEXT_FAINT,
    );
}

fn draw_options_tab(c: &mut Canvas, l: &Layout, p: Rect, ui: &FrameInput) {
    draw_text(c, "NEXT NEW WORLD", p.x + 24.0, p.y + 72.0, 1.0, TEXT_DIM);
    draw_text(c, "SIZE", p.x + 24.0, p.y + 90.0, 1.0, TEXT_FAINT);
    for (i, s) in WorldSize::ALL.iter().enumerate() {
        let r = world_opt_size_rect(l, i);
        let hov = ui.mouse.map_or(false, |(mx, my)| r.contains(mx, my));
        draw_option_button(c, r, s.label(), ui.new_opts.size == *s, hov, GOLD);
    }
    draw_text(c, "TEMPLATE", p.x + 24.0, p.y + 156.0, 1.0, TEXT_FAINT);
    let tp = world_opt_template_prev_rect(l);
    let tph = ui.mouse.map_or(false, |(mx, my)| tp.contains(mx, my));
    draw_option_button(c, tp, "<", false, tph, CYAN);
    let tn = world_opt_template_next_rect(l);
    let tnh = ui.mouse.map_or(false, |(mx, my)| tn.contains(mx, my));
    draw_option_button(c, tn, ">", false, tnh, CYAN);
    let tr = Rect::new(p.x + 54.0, p.y + 170.0, 328.0, 24.0);
    c.rect(tr.x, tr.y, tr.w, tr.h, TILE);
    c.frame(tr.x, tr.y, tr.w, tr.h, BORDER, 1.0);
    draw_text_center(c, ui.new_opts.template.label(), tr.x + tr.w * 0.5, tr.y + 8.0, 1.0, CREAM);
    draw_text(c, "LAND", p.x + 24.0, p.y + 200.0, 1.0, TEXT_FAINT);
    for (i, ld) in LandLevel::ALL.iter().enumerate() {
        let r = world_opt_land_rect(l, i);
        let hov = ui.mouse.map_or(false, |(mx, my)| r.contains(mx, my));
        draw_option_button(c, r, ld.label(), ui.new_opts.land == *ld, hov, GREEN);
    }
    draw_text(c, "SHAPE", p.x + 24.0, p.y + 242.0, 1.0, TEXT_FAINT);
    for (i, sh) in WorldShape::ALL.iter().enumerate() {
        let r = world_opt_shape_rect(l, i);
        let hov = ui.mouse.map_or(false, |(mx, my)| r.contains(mx, my));
        draw_option_button(c, r, sh.label(), ui.new_opts.shape == *sh, hov, CYAN);
    }
    draw_text(c, "SLIDERS (CLICK - OR +)", p.x + 24.0, p.y + 278.0, 1.0, TEXT_FAINT);
    for i in 0..SLIDER_COUNT {
        let r = world_opt_slider_row(l, i);
        let mr = world_opt_slider_minus_rect(l, i);
        let pr = world_opt_slider_plus_rect(l, i);
        let mh = ui.mouse.map_or(false, |(mx, my)| mr.contains(mx, my));
        let ph = ui.mouse.map_or(false, |(mx, my)| pr.contains(mx, my));
        c.rect(mr.x, mr.y, mr.w, mr.h, if mh { TILE_HOVER } else { TILE });
        c.rect(pr.x, pr.y, pr.w, pr.h, if ph { TILE_HOVER } else { TILE });
        draw_text_center(c, "-", mr.x + mr.w * 0.5, mr.y + 3.0, 1.0, CREAM);
        draw_text_center(c, "+", pr.x + pr.w * 0.5, pr.y + 3.0, 1.0, CREAM);
        draw_text(c, SLIDER_NAMES[i], r.x + 19.0, r.y + 3.0, 1.0, TEXT_DIM);
        let v = ui.new_opts.sliders.get(i);
        let bx = r.x + 108.0;
        c.rect(bx, r.y + 4.0, 42.0, 6.0, 0x0E161B);
        c.rect(bx, r.y + 4.0, 42.0 * v as f32 / 100.0, 6.0, CYAN);
        draw_text(c, &format!("{}", v), bx + 46.0, r.y + 3.0, 1.0, TEXT_FAINT);
    }
    draw_text(
        c,
        &format!("CURRENT WORLD: {} - {} X {}", ui.new_opts.size.label(), world_w(), world_h()),
        p.x + 24.0,
        p.y + 438.0,
        1.0,
        TEXT_FAINT,
    );
    draw_text(c, "SEED", p.x + 24.0, p.y + 460.0, 1.0, TEXT_FAINT);
    let sr = world_seed_rect(l);
    let shov = ui.mouse.map_or(false, |(mx, my)| sr.contains(mx, my));
    c.rect(
        sr.x,
        sr.y,
        sr.w,
        sr.h,
        if ui.seed_editing { 0x22333D } else if shov { TILE_HOVER } else { TILE },
    );
    c.frame(
        sr.x,
        sr.y,
        sr.w,
        sr.h,
        if ui.seed_editing { ACCENT_BRIGHT } else { BORDER },
        if ui.seed_editing { 2.0 } else { 1.0 },
    );
    let seed_txt = if ui.seed_editing {
        format!("{}_", ui.seed_input)
    } else if ui.seed_input.is_empty() {
        String::from("RANDOM")
    } else {
        ui.seed_input.to_string()
    };
    draw_text(c, &seed_txt, sr.x + 10.0, sr.y + 8.0, 1.0, CREAM);
    let mr = world_make_world_rect(l);
    let mhov = ui.mouse.map_or(false, |(mx, my)| mr.contains(mx, my));
    c.rect(mr.x, mr.y, mr.w, mr.h, if mhov { 0x4A3226 } else { 0x2E2119 });
    c.frame(mr.x, mr.y, mr.w, mr.h, if mhov { ACCENT_BRIGHT } else { ACCENT }, 1.0);
    draw_text_center(c, "NEW WORLD WITH THESE OPTIONS", mr.x + mr.w * 0.5, mr.y + 9.0, 1.0, CREAM);
    // Right column: saves and comfort.
    let rx = p.x + 448.0;
    c.rect(rx - 16.0, p.y + 78.0, 1.0, p.h - 120.0, 0x263742);
    draw_text(c, "SAVE SLOT (STAR = FILE EXISTS)", rx, p.y + 92.0, 1.0, TEXT_DIM);
    for s in 0..6 {
        let r = world_slot_rect(l, s);
        let hov = ui.mouse.map_or(false, |(mx, my)| r.contains(mx, my));
        let lbl = if ui.slot_saved[s] {
            format!("SLOT {} *", s + 1)
        } else {
            format!("SLOT {}", s + 1)
        };
        draw_option_button(c, r, &lbl, ui.slot == s, hov, GOLD);
    }
    draw_text(c, "SAVE AND LOAD USE THE CHOSEN SLOT. F6/F7 CHANGE SLOT.", rx, p.y + 162.0, 1.0, TEXT_FAINT);
    let ar = world_autosave_rect(l);
    let aov = ui.mouse.map_or(false, |(mx, my)| ar.contains(mx, my));
    draw_toggle_row(c, ar, "AUTOSAVE EVERY 45 SEC", ui.autosave_on, aov);
    let hr = world_hideui_rect(l);
    let hov = ui.mouse.map_or(false, |(mx, my)| hr.contains(mx, my));
    draw_toggle_row(c, hr, "HIDE UI (F10)", ui.hide_ui, hov);
    let orr = world_sound_rect(l);
    let oov = ui.mouse.map_or(false, |(mx, my)| orr.contains(mx, my));
    draw_toggle_row(c, orr, "SOUND AND MUSIC (M)", ui.sound_on, oov);
    let vr = world_volume_rect(l);
    let vhov = ui.mouse.map_or(false, |(mx, my)| vr.contains(mx, my));
    let vname = ["LOW", "MED", "HIGH", "MAX"][ui.volume.min(3) as usize];
    draw_choice_row(c, vr, "VOLUME", vname, vhov, CYAN);
    let br = world_help_btn_rect(l);
    let bov = ui.mouse.map_or(false, |(mx, my)| br.contains(mx, my));
    c.rect(br.x, br.y, br.w, br.h, if bov { TILE_HOVER } else { TILE });
    c.frame(br.x, br.y, br.w, br.h, if bov { BORDER_LIGHT } else { BORDER }, 1.0);
    draw_text(c, "HELP AND CONTROLS (F1)", br.x + 10.0, br.y + 10.0, 1.0, CREAM);
    let dr = world_del_slot_rect(l);
    let dhov = ui.mouse.map_or(false, |(mx, my)| dr.contains(mx, my));
    c.rect(
        dr.x,
        dr.y,
        dr.w,
        dr.h,
        if ui.del_armed {
            0x4A2020
        } else if dhov {
            0x33262A
        } else {
            TILE
        },
    );
    c.frame(
        dr.x,
        dr.y,
        dr.w,
        dr.h,
        if ui.del_armed { 0xFF7A6B } else { BORDER },
        1.0,
    );
    draw_text(
        c,
        if ui.del_armed {
            "DELETE SLOT - CLICK AGAIN"
        } else {
            "DELETE CHOSEN SLOT"
        },
        dr.x + 10.0,
        dr.y + 10.0,
        1.0,
        if ui.del_armed { 0xFFD0C8 } else { 0xF0B8A8 },
    );
    for (r, label) in [
        (world_export_rect(l), "EXPORT SAVE"),
        (world_import_rect(l), "IMPORT SAVE"),
    ] {
        let eh = ui.mouse.map_or(false, |(mx, my)| r.contains(mx, my));
        c.rect(r.x, r.y, r.w, r.h, if eh { TILE_HOVER } else { TILE });
        c.frame(r.x, r.y, r.w, r.h, if eh { BORDER_LIGHT } else { BORDER }, 1.0);
        draw_text_center(c, label, r.x + r.w * 0.5, r.y + 10.0, 1.0, CREAM);
    }
    draw_text(c, "WORLD PREVIEW (SEED + OPTIONS)", rx, p.y + 420.0, 1.0, TEXT_DIM);
    let pr = world_preview_rect(l);
    c.rect(pr.x, pr.y, pr.w, pr.h, 0x0B141A);
    c.frame(pr.x, pr.y, pr.w, pr.h, BORDER, 1.0);
    if let Some(pix) = ui.preview {
        if pix.len() >= PREVIEW_W * PREVIEW_H {
            let px0 = pr.x + (pr.w - PREVIEW_W as f32) * 0.5;
            let py0 = pr.y + (pr.h - PREVIEW_H as f32) * 0.5;
            c.set_clip(pr.x + 1.0, pr.y + 1.0, pr.w - 2.0, pr.h - 2.0);
            for y in 0..PREVIEW_H {
                for x in 0..PREVIEW_W {
                    let col = pix[y * PREVIEW_W + x];
                    c.rect(px0 + x as f32, py0 + y as f32, 1.0, 1.0, col);
                }
            }
            c.reset_clip();
        }
    } else {
        draw_text_center(c, "NO PREVIEW YET", pr.x + pr.w * 0.5, pr.y + 56.0, 1.0, TEXT_FAINT);
    }
}

fn draw_choice_row(c: &mut Canvas, r: Rect, label: &str, value: &str, hov: bool, accent: u32) {
    c.rect(r.x, r.y, r.w, r.h, if hov { TILE_HOVER } else { TILE });
    c.frame(r.x, r.y, r.w, r.h, if hov { BORDER_LIGHT } else { BORDER }, 1.0);
    draw_text(c, label, r.x + 8.0, r.y + 10.0, 1.0, CREAM);
    draw_text_right(c, value, r.x + r.w - 8.0, r.y + 10.0, 1.0, accent);
}

fn draw_rename_overlay(c: &mut Canvas, l: &Layout, title: &str, input: &str) {
    c.rect_alpha(l.map_view.x, l.map_view.y, l.map_view.w, l.map_view.h, 0x04080B, 170);
    let bxw = 520.0f32;
    let bxh = 156.0f32;
    let bx = (l.map_view.x + (l.map_view.w - bxw) * 0.5).round();
    let by = (l.map_view.y + (l.map_view.h - bxh) * 0.5).round();
    c.rect(bx + 3.0, by + 4.0, bxw, bxh, 0x020406);
    c.rect(bx, by, bxw, bxh, 0x111B22);
    c.frame(bx, by, bxw, bxh, 0x4A6474, 1.0);
    c.rect(bx, by, bxw, 26.0, 0x18262F);
    draw_text(c, title, bx + 18.0, by + 14.0, 2.0 * 0.75, GOLD);
    let fr = Rect::new(bx + 20.0, by + 44.0, bxw - 40.0, 36.0);
    c.rect(fr.x, fr.y, fr.w, fr.h, 0x22333D);
    c.frame(fr.x, fr.y, fr.w, fr.h, ACCENT_BRIGHT, 2.0);
    let txt = format!("{}_", input);
    draw_text(c, &txt, fr.x + 10.0, fr.y + 11.0, 1.5, CREAM);
    draw_text(c, "TYPE A NAME. MAX 24 LETTERS.", bx + 20.0, by + 94.0, 1.0, TEXT_FAINT);
    draw_text(c, "ENTER = SAVE NAME", bx + 20.0, by + 114.0, 1.0, GREEN);
    draw_text(c, "ESC = CANCEL", bx + 230.0, by + 114.0, 1.0, 0xFF9A8A);
    draw_text(c, "THE NAME MAY NOT BE EMPTY.", bx + 20.0, by + 132.0, 1.0, TEXT_FAINT);
}

fn draw_toggle_row(c: &mut Canvas, r: Rect, label: &str, on: bool, hov: bool) {
    c.rect(
        r.x,
        r.y,
        r.w,
        r.h,
        if on {
            0x1E3030
        } else if hov {
            TILE_HOVER
        } else {
            TILE
        },
    );
    c.frame(
        r.x,
        r.y,
        r.w,
        r.h,
        if on {
            0x4F7F62
        } else if hov {
            BORDER_LIGHT
        } else {
            BORDER
        },
        1.0,
    );
    draw_text(c, label, r.x + 8.0, r.y + 10.0, 1.0, CREAM);
    draw_text_right(
        c,
        if on { "ON" } else { "OFF" },
        r.x + r.w - 8.0,
        r.y + 10.0,
        1.0,
        if on { GREEN } else { TEXT_DIM },
    );
}

fn draw_help_panel(c: &mut Canvas, l: &Layout) {
    let p = world_panel_rect(l);
    c.rect_alpha(p.x + 3.0, p.y + 4.0, p.w, p.h, 0x020406, 180);
    c.rect(p.x, p.y, p.w, p.h, 0x111B22);
    c.frame(p.x, p.y, p.w, p.h, 0x4A6474, 1.0);
    draw_text(c, "HELP AND CONTROLS", p.x + 18.0, p.y + 16.0, 2.0, CREAM);
    let keys: [(&str, &str); 20] = [
        ("LMB", "USE POWER OR PICK"),
        ("RMB", "CLEAR OR CLOSE"),
        ("WHEEL", "ZOOM"),
        ("MMB / DRAG", "PAN MAP"),
        ("+ / -", "ZOOM IN / OUT"),
        ("F", "FIT WORLD OR FOLLOW"),
        ("F5 / F9", "SAVE / LOAD SLOT"),
        ("F6 / F7", "PREV / NEXT SAVE SLOT"),
        ("SPACE", "PAUSE"),
        ("1 / 2 / 3", "SPEED - 1 AGAIN = HALF"),
        ("R", "NEW WORLD"),
        ("F1", "THIS HELP"),
        ("H / F10", "HIDE OR SHOW UI"),
        ("F11", "FULLSCREEN"),
        ("M", "SOUND ON / OFF"),
        ("DEL / BKSP", "CLEAR SELECTION"),
        ("ESC", "CLOSE PANEL"),
        ("W", "OPEN WORLD PANEL"),
        ("[ / ]", "BRUSH SIZE"),
        ("4", "SLOW MOTION"),
    ];
    for (i, (k, v)) in keys.iter().enumerate() {
        let col = i / 10;
        let row = i % 10;
        let x = p.x + 24.0 + col as f32 * 412.0;
        let y = p.y + 58.0 + row as f32 * 23.0;
        c.rect(x, y, 96.0, 18.0, TILE);
        c.frame(x, y, 96.0, 18.0, BORDER, 1.0);
        draw_text_center(c, k, x + 48.0, y + 5.0, 1.0, GOLD);
        draw_text(c, v, x + 106.0, y + 5.0, 1.0, TEXT_DIM);
    }
    let tips = [
        "POWERS: 7 PAGES. USE PREV AND NEXT IN THE SIDEBAR.",
        "PRINTERS STAMP THE LAST TERRAIN YOU PAINTED.",
        "DOCK + TRADING LAW: CITIES BUILD BOATS, TRADE AND SETTLE.",
        "PIN A CREATURE TO SEE FAMILY, CLAN, FAITH AND STATS.",
        "TRAITS: PICK ONE, SET THE BRUSH, THEN CLICK THE MAP.",
        "WORLD PANEL: LAWS, AGES, LAYERS, PLOTS, FAVORITES, OPTIONS.",
        "MINIMAP: CLICK IT TO MOVE THE CAMERA.",
        "OPTIONS: TYPE A SEED, PICK A SLOT, DELETE A SLOT.",
        "WARS RAISE ARMIES. STORMS AND SNOW CHANGE THE LAND.",
    ];
    for (i, line) in tips.iter().enumerate() {
        draw_text(
            c,
            line,
            p.x + 24.0,
            p.y + 260.0 + i as f32 * 17.0,
            1.0,
            if i == 0 { CREAM } else { TEXT_DIM },
        );
    }
    draw_text(
        c,
        "CLICK ANYWHERE OR PRESS F1 TO CLOSE.",
        p.x + 24.0,
        p.y + p.h - 28.0,
        1.0,
        TEXT_FAINT,
    );
}

fn mini_color(t: Terrain) -> u32 {
    match t {
        Terrain::DeepWater => 0x143C5C,
        Terrain::Water => 0x1D587C,
        Terrain::Shallow => 0x3A98B4,
        Terrain::Sand => 0xE3CD8D,
        Terrain::Grass => 0x6DA851,
        Terrain::Forest => 0x3F8049,
        Terrain::Hills => 0x8B9056,
        Terrain::Mountain => 0x8A929C,
        Terrain::Snow => 0xE8EEF0,
        Terrain::Lava => 0xE0642C,
        Terrain::Ash => 0x5A5350,
        Terrain::Savanna => 0xC2A650,
        Terrain::Jungle => 0x2F7A43,
        Terrain::Swamp => 0x4E6B4A,
        Terrain::Corrupted => 0x6B4A82,
        Terrain::Enchanted => 0x5DA6A2,
        Terrain::Infernal => 0x8A3A2C,
        Terrain::Crystal => 0x8FD8E8,
        Terrain::Flower => 0xE89AB8,
        Terrain::Candy => 0xE890B8,
        Terrain::Clover => 0x5AAE5C,
        Terrain::Mushroom => 0x9A78B8,
        Terrain::Permafrost => 0xB8D0D8,
        Terrain::Rocklands => 0x9A9286,
        Terrain::Maple => 0xC05A3E,
        Terrain::Birch => 0xD8E0B8,
        Terrain::Lemon => 0xE0E05A,
        Terrain::Celestial => 0xE8E0F0,
        Terrain::ArcaneDesert => 0xD0A8D0,
        Terrain::Garlic => 0xC8D4B0,
        Terrain::Paradox => 0x8A5AAA,
        Terrain::SingularitySwamp => 0x3A3A6A,
        Terrain::Wasteland => 0x9A8A74,
    }
}

fn draw_minimap(c: &mut Canvas, g: &Game, l: &Layout, ui: &FrameInput) {
    let r = minimap_rect(l);
    c.set_clip(l.map_view.x, l.map_view.y, l.map_view.w, l.map_view.h);
    c.rect(r.x + 2.0, r.y + 2.0, r.w, r.h, 0x030608);
    c.rect(r.x, r.y, r.w, r.h, 0x10344E);
    let mw = r.w as usize;
    let mh = r.h as usize;
    let ww = world_w();
    let wh = world_h();
    for my in 0..mh {
        let wy = (my * wh / mh).min(wh - 1);
        for mx in 0..mw {
            let wx = (mx * ww / mw).min(ww - 1);
            let i = wy * ww + wx;
            let col = mini_color(g.terrain[i]);
            c.rect(r.x + mx as f32, r.y + my as f32, 1.0, 1.0, col);
        }
    }
    // View frame.
    let vx0 = ((l.map_view.x - l.map_x) / l.cell / ww as f32).clamp(0.0, 1.0);
    let vy0 = ((l.map_view.y - l.map_y) / l.cell / wh as f32).clamp(0.0, 1.0);
    let vx1 = ((l.map_view.x + l.map_view.w - l.map_x) / l.cell / ww as f32).clamp(0.0, 1.0);
    let vy1 = ((l.map_view.y + l.map_view.h - l.map_y) / l.cell / wh as f32).clamp(0.0, 1.0);
    c.frame(
        r.x + vx0 * r.w,
        r.y + vy0 * r.h,
        ((vx1 - vx0) * r.w).max(4.0),
        ((vy1 - vy0) * r.h).max(4.0),
        0xFFF8EA,
        1.0,
    );
    c.frame(r.x - 1.0, r.y - 1.0, r.w + 2.0, r.h + 2.0, 0x0A141B, 2.0);
    c.frame(r.x - 2.0, r.y - 2.0, r.w + 4.0, r.h + 4.0, 0x4A6474, 1.0);
    let hov = ui.mouse.map_or(false, |(mx, my)| r.contains(mx, my));
    if hov {
        draw_text(c, "MINIMAP - CLICK TO MOVE", r.x, r.y - 14.0, 1.0, CREAM);
    }
    c.reset_clip();
}

fn draw_stats_tab(c: &mut Canvas, g: &Game, p: Rect) {
    let st = g.stats();
    let alive_cultures = g.cultures.iter().filter(|m| m.alive).count();
    let alive_religions = g.religions.iter().filter(|m| m.alive).count();
    let alive_langs = g.languages.iter().filter(|m| m.alive).count();
    let alive_clans = g.clans.iter().filter(|m| m.alive).count();
    let alive_families = g.families.iter().filter(|f| f.alive).count();
    let alive_alliances = g.alliances.iter().filter(|a| a.alive).count();
    let total_gold: f32 = g.cities.iter().filter(|c| c.alive).map(|c| c.gold).sum();
    let total_treasury: f32 = g.kingdoms.iter().filter(|k| k.alive).map(|k| k.treasury).sum();
    let favs = g.creatures.iter().filter(|c| c.favorite).count() + g.fav_items.len();
    let rows: [(&str, String, u32); 26] = [
        ("ERA", g.age.label().to_string(), g.age.color()),
        (
            "TIME",
            format!("{} - DAY {}", g.season_name(), g.season_day()),
            CREAM,
        ),
        ("POPULATION", st.pop.to_string(), GOLD),
        ("KINGDOMS", st.kingdoms.to_string(), CREAM),
        ("CITIES", st.cities.to_string(), CYAN),
        ("CREATURES", st.creatures.to_string(), CREAM),
        ("WILDLIFE", st.wild.to_string(), GREEN),
        ("SHEEP", st.sheep.to_string(), CREAM),
        ("WOLVES", st.wolves.to_string(), CREAM),
        ("CULTURES", alive_cultures.to_string(), PURPLE),
        ("RELIGIONS", alive_religions.to_string(), CYAN),
        ("LANGUAGES", alive_langs.to_string(), CREAM),
        ("CLANS", alive_clans.to_string(), GOLD),
        ("WARS", g.wars.len().to_string(), 0xFF9A8A),
        ("ALLIANCES", alive_alliances.to_string(), GREEN),
        ("CITY GOLD", format!("{:.0}", total_gold), 0xF2C14E),
        ("TREASURY", format!("{:.0}", total_treasury), 0xF2C14E),
        ("BOATS", g.boats.len().to_string(), CYAN),
        ("PLOTS", g.plots.len().to_string(), 0xFF9A8A),
        ("FAVORITES", favs.to_string(), GOLD),
        ("SEED", g.seed.to_string(), TEXT_DIM),
        ("WORLD", format!("{} X {}", world_w(), world_h()), TEXT_DIM),
        ("WEATHER", g.weather.label().to_string(), CYAN),
        ("ARMIES", g.armies.len().to_string(), 0xFF9A8A),
        ("BANDIT CAMPS", g.bandits.len().to_string(), 0xE0A05A),
        ("FAMILIES", alive_families.to_string(), 0xD8B8D8),
    ];
    let colw = (p.w - 48.0) * 0.5;
    for (i, (cap, val, col)) in rows.iter().enumerate() {
        let col_i = i / 13;
        let row = i % 13;
        let x = p.x + 24.0 + col_i as f32 * colw;
        let y = p.y + 78.0 + row as f32 * 31.0;
        c.rect(x, y, colw - 16.0, 1.0, 0x263742);
        draw_text(c, cap, x, y + 4.0, 1.0, TEXT_DIM);
        draw_text(c, &fit_text(val, 1.5, colw - 18.0), x, y + 14.0, 1.5, *col);
    }
    // Small history graphs under the numbers.
    let series: [(&str, u32, Box<dyn Fn(&Sample) -> f32>); 3] = [
        ("POP", GOLD, Box::new(|s| s.pop as f32)),
        ("WARS", 0xFF9A8A, Box::new(|s| s.wars as f32)),
        ("GOLD", GREEN, Box::new(|s| s.gold as f32)),
    ];
    for (i, (cap, col, get)) in series.iter().enumerate() {
        let y = p.y + 486.0 + i as f32 * 22.0;
        let vals: Vec<f32> = g.samples.iter().map(|s| get(s)).collect();
        let cur = vals.last().copied().unwrap_or(0.0);
        draw_text(c, &format!("{} {:.0}", cap, cur), p.x + 24.0, y + 3.0, 1.0, *col);
        let r = Rect::new(p.x + 112.0, y, p.w - 136.0, 14.0);
        c.rect(r.x, r.y, r.w, r.h, 0x141F27);
        c.frame(r.x, r.y, r.w, r.h, 0x263742, 1.0);
        draw_sparkline(c, r, &vals, *col);
    }
}

/// Draw a tiny filled line graph inside `r`.
fn draw_sparkline(c: &mut Canvas, r: Rect, vals: &[f32], col: u32) {
    if vals.len() < 2 || r.w < 4.0 || r.h < 4.0 {
        return;
    }
    let max = vals.iter().cloned().fold(0.0f32, f32::max).max(1.0);
    let w = (r.w - 2.0).floor() as i32;
    let h = (r.h - 2.0).floor() as i32;
    let n = vals.len();
    let y_at = |v: f32| -> i32 { (r.y + 1.0 + (h as f32 - (v / max).clamp(0.0, 1.0) * h as f32)).round() as i32 };
    let mut prev = y_at(vals[0]);
    for x in 0..w {
        let f = x as f32 / (w - 1).max(1) as f32 * (n - 1) as f32;
        let i0 = f.floor() as usize;
        let i1 = (i0 + 1).min(n - 1);
        let t = f - i0 as f32;
        let v = vals[i0] + (vals[i1] - vals[i0]) * t;
        let y = y_at(v);
        let (top, bot) = if y < prev { (y, prev) } else { (prev, y) };
        c.rect(r.x + 1.0 + x as f32, top as f32, 1.0, (bot - top + 1) as f32, col);
        prev = y;
    }
}

fn draw_log_tab(c: &mut Canvas, g: &Game, p: Rect) {
    draw_text(c, "WORLD HISTORY", p.x + 18.0, p.y + 76.0, 1.0, TEXT_DIM);
    let mut y = p.y + 96.0;
    if g.history.is_empty() {
        draw_text(c, "NOTHING HAS HAPPENED YET.", p.x + 18.0, y, 1.0, TEXT_FAINT);
        return;
    }
    for entry in g.history.iter().rev() {
        if y > p.y + p.h - 30.0 {
            break;
        }
        c.rect(p.x + 18.0, y + 2.0, 4.0, 4.0, entry.color);
        let line = fit_text(&entry.text, 1.0, p.w - 60.0);
        draw_text(c, &line, p.x + 28.0, y, 1.0, entry.color);
        y += 23.0;
    }
}

fn creature_info_lines(g: &Game, cr: &Creature) -> (Vec<(String, u32)>, u32) {
    let mut lines: Vec<(String, u32)> = Vec::new();
    let mut accent = 0x9AA2AC;
    if cr.favorite {
        lines.push((String::from("FAVORITE"), GOLD));
    }
    if cr.kind.is_person() {
        if cr.name.is_empty() {
            lines.push((format!("{} {}", cr.kind.name(), cr.role.name()), CREAM));
        } else {
            lines.push((format!("{} - {} {}", cr.name, cr.kind.name(), cr.role.name()), CREAM));
        }
        lines.push((
            format!("{} - LV {} - AGE {:.0}", cr.gender.label(), cr.level, cr.age),
            TEXT_DIM,
        ));
        if cr.kingdom != 0 {
            if let Some(k) = g.kingdoms.get(cr.kingdom as usize) {
                if k.alive {
                    let is_king = k.king != 0 && k.king == cr.id;
                    let title = if is_king {
                        format!("{} - KING", k.name)
                    } else {
                        k.name.clone()
                    };
                    lines.push((title, k.color));
                    accent = k.color;
                }
            }
        }
        if let Some(city) = g.cities.iter().find(|ct| ct.alive && ct.leader == cr.id) {
            lines.push((format!("LEADER OF {}", city.name), CYAN));
        }
        if cr.family != 0 {
            if let Some(f) = g.family_by_id(cr.family) {
                lines.push((
                    format!("FAMILY {} - GEN {}", f.name, cr.generation.max(1)),
                    f.color,
                ));
            }
        }
        let mut fam: Vec<String> = Vec::new();
        if cr.partner != 0 {
            if let Some(pt) = g.creature_by_id(cr.partner) {
                fam.push(format!("PARTNER {}", pt.name));
            }
        }
        if cr.parent_a != 0 || cr.parent_b != 0 {
            let pa = g.creature_by_id(cr.parent_a).map(|x| x.name.clone());
            let pb = g.creature_by_id(cr.parent_b).map(|x| x.name.clone());
            match (pa, pb) {
                (Some(a), Some(b)) => fam.push(format!("PARENTS {}, {}", a, b)),
                (Some(a), None) | (None, Some(a)) => fam.push(format!("PARENT {}", a)),
                _ => {}
            }
        }
        let kids = g
            .creatures
            .iter()
            .filter(|x| x.parent_a == cr.id || x.parent_b == cr.id)
            .count();
        if kids > 0 {
            fam.push(format!("CHILDREN {}", kids));
        }
        if !fam.is_empty() {
            lines.push((
                fit_text(&format!("FAMILY: {}", fam.join(" - ")), 1.0, 232.0),
                0xD8B8D8,
            ));
        }
        let blood = g.bloodline(cr);
        if blood.len() > 1 {
            lines.push((
                fit_text(&format!("BLOODLINE: {}", blood.join(" > ")), 1.0, 232.0),
                0xD8B8D8,
            ));
        }
        let desc = g.descendant_count(cr.id);
        if desc > kids {
            lines.push((format!("DESCENDANTS {}", desc), 0xD8B8D8));
        }
        lines.push((
            format!(
                "DIP {} WAR {} STW {} INT {}",
                cr.diplo, cr.warfare, cr.steward, cr.intel
            ),
            0xA9C7D8,
        ));
        if g.laws.get(Law::Hunger) {
            lines.push((format!("FOOD {:.0}%", cr.hunger), if cr.hunger > 25.0 { 0xA9C7D8 } else { 0xF08A6A }));
        }
        if let Some(cl) = g.clans.get(cr.clan as usize) {
            if cr.clan != 0 || !g.clans.is_empty() {
                lines.push((format!("CLAN {} - LV {}", cl.name, cl.level), GOLD));
            }
        }
        if let (Some(cul), Some(rel), Some(lang)) = (
            g.cultures.get(cr.culture as usize),
            g.religions.get(cr.religion as usize),
            g.languages.get(cr.language as usize),
        ) {
            lines.push((format!("{} - {}", cul.name, rel.name), 0xA9C7D8));
            lines.push((format!("TONGUE: {}", lang.name), TEXT_DIM));
        }
    } else {
        lines.push((String::from(cr.kind.name()), CREAM));
        lines.push((format!("{} - LV {}", cr.gender.label(), cr.level), TEXT_DIM));
    }
    if let Some(sub) = g.subspecies_by_id(cr.subspecies) {
        let ph = phenotype_name(cr.phenotype);
        let part = if cr.kind.is_person() { "SKIN" } else { "COAT" };
        lines.push((format!("{} - {} {}", sub.name, ph, part), sub.color));
    }
    let hp_col = if cr.hp / cr.max_hp.max(0.001) > 0.5 {
        GREEN
    } else {
        0xF08A6A
    };
    lines.push((format!("HP {:.0} / {:.0}", cr.hp.ceil(), cr.max_hp), hp_col));
    if let Some(it) = cr.equipped_item() {
        lines.push((format!("ITEM: {}", it.name), 0xF2C14E));
    } else if cr.kind.is_person() {
        lines.push((format!("WEAPON: {}", cr.weapon.name()), CREAM));
    }
    for tl in trait_lines(cr) {
        lines.push((tl, 0xA9C7D8));
    }
    let statuses = cr.active_statuses();
    if statuses.is_empty() {
        lines.push((String::from("NO EFFECTS"), TEXT_FAINT));
    } else {
        for (name, secs) in statuses {
            let text = if secs > 0.0 {
                format!("{} {:.1}S", name, secs)
            } else {
                String::from(name)
            };
            lines.push((text, status_color(name)));
        }
    }
    (lines, accent)
}

#[cfg(test)]
mod camera_tests {
    use super::*;

    #[test]
    fn family_tree_panel_lays_out_nodes() {
        let _guard = crate::world::lock_test_world();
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
            if let Some(k) = g.creatures.iter().find(|c| c.family != 0 && c.parent_a != 0) {
                kid_id = k.id;
                break;
            }
        }
        assert!(kid_id != 0, "a child is needed");
        let base = layout(1560.0, 910.0, Camera::default());
        let tl = family_tree_layout(&base, &g, kid_id).expect("tree layout");
        assert!(tl.nodes.iter().any(|n| n.id == kid_id && n.focus));
        assert!(tl.nodes.len() >= 2);
        assert!(!tl.links.is_empty());
        for n in &tl.nodes {
            assert!(
                n.rect.x >= tl.panel.x && n.rect.x + n.rect.w <= tl.panel.x + tl.panel.w + 0.5,
                "node outside the tree panel"
            );
            assert!(n.rect.y >= tl.panel.y && n.rect.y + n.rect.h <= tl.panel.y + tl.panel.h);
        }
    }

    #[test]
    fn zoom_keeps_anchor_point() {
        let _guard = crate::world::lock_test_world();
        let base = layout(1560.0, 910.0, Camera::default());
        let ax = base.map_x + 70.5 * base.cell;
        let ay = base.map_y + 90.5 * base.cell;
        let mut cam = Camera::default();
        cam.zoom_by(3.0, Some((ax, ay)), base.map_view, base.base_cell);
        let l = layout(1560.0, 910.0, cam);
        let wx = (ax - l.map_x) / l.cell;
        let wy = (ay - l.map_y) / l.cell;
        assert!((l.zoom - 3.0).abs() < 1e-4, "zoom {}", l.zoom);
        assert!((wx - 70.5).abs() < 0.1, "anchor x moved to {wx}");
        assert!((wy - 90.5).abs() < 0.1, "anchor y moved to {wy}");
    }

    #[test]
    fn zoom_and_pan_are_clamped() {
        let _guard = crate::world::lock_test_world();
        let base = layout(1560.0, 910.0, Camera::default());
        let view = base.map_view;
        let base_cell = base.base_cell;
        let mut cam = Camera::default();
        cam.zoom_by(100.0, None, view, base_cell);
        assert!((cam.zoom - MAX_ZOOM).abs() < 1e-4, "max zoom {}", cam.zoom);
        cam.pan_pixels(100000.0, 100000.0, view, base_cell);
        let l = layout(1560.0, 910.0, cam);
        assert!(l.map_x <= l.map_view.x + 0.5, "left gap {}", l.map_x - l.map_view.x);
        assert!(l.map_y <= l.map_view.y + 0.5, "top gap {}", l.map_y - l.map_view.y);
        cam.pan_pixels(-200000.0, -200000.0, view, base_cell);
        let l = layout(1560.0, 910.0, cam);
        let right = l.map_x + world_w() as f32 * l.cell;
        let bottom = l.map_y + world_h() as f32 * l.cell;
        assert!(right >= l.map_view.x + l.map_view.w - 0.5, "right gap {}", right);
        assert!(bottom >= l.map_view.y + l.map_view.h - 0.5, "bottom gap {}", bottom);
        cam.zoom_by(0.00001, None, view, base_cell);
        assert!((cam.zoom - MIN_ZOOM).abs() < 1e-4, "min zoom {}", cam.zoom);
    }

    #[test]
    fn pick_radius_uses_sprite_scale() {
        assert!((creature_pick_radius(5.0) - 1.2).abs() < 1e-4);
        assert!((creature_pick_radius(20.0) - 0.6).abs() < 1e-4);
        assert!(creature_pick_radius(100.0) > 0.0);
    }

    #[test]
    fn drag_moves_map_with_pointer() {
        let _guard = crate::world::lock_test_world();
        let base = layout(1560.0, 910.0, Camera::default());
        let view = base.map_view;
        let base_cell = base.base_cell;
        let mut cam = Camera::default();
        cam.zoom_by(2.0, None, view, base_cell);
        let before = layout(1560.0, 910.0, cam);
        let px = before.map_x + 50.0 * before.cell;
        let py = before.map_y + 50.0 * before.cell;
        cam.drag_pixels(40.0, -25.0, view, base_cell);
        let after = layout(1560.0, 910.0, cam);
        let moved_x = (after.map_x + 50.0 * after.cell) - px;
        let moved_y = (after.map_y + 50.0 * after.cell) - py;
        assert!((moved_x - 40.0).abs() <= 1.0, "moved x {moved_x}");
        assert!((moved_y + 25.0).abs() <= 1.0, "moved y {moved_y}");
    }
}
