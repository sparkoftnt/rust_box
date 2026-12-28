use crate::canvas::{hash01, mix, shade, Canvas, Rect};
use crate::font::{draw_text, draw_text_center_shadow, text_width};
use crate::render::Layout;
use crate::world::*;

#[inline]
fn sub_rect(
    c: &mut Canvas,
    ox: f32,
    oy: f32,
    cs: f32,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    color: u32,
) {
    let sx = ox + (x0 * cs).round();
    let sy = oy + (y0 * cs).round();
    let ex = ox + (x1 * cs).round();
    let ey = oy + (y1 * cs).round();
    c.rect(sx, sy, (ex - sx).max(1.0), (ey - sy).max(1.0), color);
}

fn tile_base(t: Terrain, h1: f32, anim: f32, x: u32, y: u32, season: usize) -> u32 {
    match t {
        Terrain::DeepWater => {
            let mut col = shade(0x12344F, 0.90 + h1 * 0.20);
            if (x + y * 2 + (anim * 0.7) as u32) % 17 == 0 {
                col = mix(col, 0x2F6B8E, 0.35);
            }
            col
        }
        Terrain::Water => {
            let mut col = shade(0x1A4F70, 0.90 + h1 * 0.20);
            if (x * 3 + y + (anim * 0.8) as u32) % 19 == 0 {
                col = mix(col, 0x3A84A6, 0.32);
            }
            col
        }
        Terrain::Shallow => {
            let mut col = shade(0x2E89A3, 0.90 + h1 * 0.20);
            if (x * 2 + y * 3 + (anim * 0.9) as u32) % 13 == 0 {
                col = mix(col, 0x7FD2DF, 0.35);
            }
            col
        }
        Terrain::Sand => shade(0xE3CD8D, 0.93 + h1 * 0.14),
        Terrain::Grass => {
            let base = match season {
                0 => 0x6DA851,
                1 => 0x70A64D,
                2 => 0x8FA64C,
                _ => 0x7C9E63,
            };
            let mut col = shade(base, 0.90 + h1 * 0.20);
            if h1 > 0.86 {
                col = mix(col, 0x9CCB63, 0.40);
            }
            col
        }
        Terrain::Forest => {
            let base = match season {
                0 => 0x3A6B40,
                1 => 0x3C7042,
                2 => 0x6B6938,
                _ => 0x41604F,
            };
            shade(base, 0.86 + h1 * 0.22)
        }
        Terrain::Hills => {
            let base = match season {
                2 => 0x8E8853,
                3 => 0x85886C,
                _ => 0x8B9056,
            };
            shade(base, 0.90 + h1 * 0.18)
        }
        Terrain::Mountain => shade(0x7C838D, 0.86 + h1 * 0.24),
        Terrain::Snow => shade(0xE8EEF0, 0.94 + h1 * 0.08),
        Terrain::Lava => {
            let flick = ((anim * 6.0 + x as f32 * 0.7 + y as f32 * 1.3).sin() * 0.5 + 0.5) as f32;
            mix(0xD8471C, 0xFFB23E, flick * 0.55)
        }
        Terrain::Ash => {
            let mut col = shade(0x494341, 0.86 + h1 * 0.24);
            if h1 > 0.90 {
                col = mix(col, 0x8C3B26, 0.50);
            }
            col
        }
        Terrain::Savanna => {
            let base = match season {
                3 => 0xA8995A,
                _ => 0xC2A650,
            };
            let mut col = shade(base, 0.90 + h1 * 0.18);
            if h1 > 0.86 {
                col = mix(col, 0xDCC66E, 0.40);
            }
            col
        }
        Terrain::Jungle => {
            let mut col = shade(0x2F7A43, 0.86 + h1 * 0.22);
            if h1 > 0.84 {
                col = mix(col, 0x5FAE54, 0.42);
            }
            col
        }
        Terrain::Swamp => {
            let mut col = shade(0x4E6B4A, 0.88 + h1 * 0.20);
            if h1 > 0.74 {
                col = mix(col, 0x35544C, 0.50);
            }
            col
        }
        Terrain::Corrupted => {
            let mut col = shade(0x5B3F6E, 0.86 + h1 * 0.22);
            if h1 > 0.80 {
                col = mix(col, 0xB687F5, 0.35);
            }
            col
        }
        Terrain::Enchanted => {
            let mut col = shade(0x5DA6A2, 0.88 + h1 * 0.20);
            if h1 > 0.84 {
                col = mix(col, 0xE08AF0, 0.35);
            }
            col
        }
        Terrain::Infernal => {
            let mut col = shade(0x7A2E24, 0.86 + h1 * 0.22);
            if h1 > 0.80 {
                col = mix(col, 0xFF6A3A, 0.40);
            }
            col
        }
        Terrain::Crystal => {
            let mut col = shade(0x7FC8D8, 0.90 + h1 * 0.18);
            if h1 > 0.78 {
                col = mix(col, 0xE8FBFF, 0.50);
            }
            col
        }
        Terrain::Flower => {
            let mut col = shade(0x6FAE58, 0.90 + h1 * 0.18);
            if h1 > 0.78 {
                col = mix(col, 0xF2A6C8, 0.55);
            }
            col
        }
        Terrain::Candy => {
            let mut col = shade(0xE890B8, 0.90 + h1 * 0.16);
            if h1 > 0.80 {
                col = mix(col, 0xFFF0F6, 0.55);
            }
            col
        }
        Terrain::Clover => {
            let mut col = shade(0x4E9A54, 0.88 + h1 * 0.20);
            if h1 > 0.82 {
                col = mix(col, 0x9CE08A, 0.45);
            }
            col
        }
        Terrain::Mushroom => {
            let mut col = shade(0x7A5C9A, 0.86 + h1 * 0.22);
            if h1 > 0.80 {
                col = mix(col, 0xE0B8F5, 0.45);
            }
            col
        }
        Terrain::Permafrost => {
            let mut col = shade(0xA8C4CC, 0.88 + h1 * 0.18);
            if h1 > 0.82 {
                col = mix(col, 0xE8F4F8, 0.50);
            }
            col
        }
        Terrain::Rocklands => shade(0x8C8478, 0.84 + h1 * 0.26),
        Terrain::Maple => {
            let mut col = shade(0xA84E36, 0.88 + h1 * 0.20);
            if h1 > 0.82 {
                col = mix(col, 0xE8844A, 0.45);
            }
            col
        }
        Terrain::Birch => {
            let mut col = shade(0xC0CC9A, 0.88 + h1 * 0.20);
            if h1 > 0.84 {
                col = mix(col, 0xEEF2DC, 0.50);
            }
            col
        }
        Terrain::Lemon => {
            let mut col = shade(0xC8C84E, 0.88 + h1 * 0.20);
            if h1 > 0.80 {
                col = mix(col, 0xFFF47A, 0.50);
            }
            col
        }
        Terrain::Celestial => {
            let mut col = shade(0xC8C0DA, 0.90 + h1 * 0.16);
            if h1 > 0.78 {
                col = mix(col, 0xFFF2B0, 0.55);
            }
            col
        }
        Terrain::ArcaneDesert => {
            let mut col = shade(0xC09AC0, 0.88 + h1 * 0.20);
            if h1 > 0.80 {
                col = mix(col, 0xE8C8F0, 0.45);
            }
            col
        }
        Terrain::Garlic => {
            let mut col = shade(0xB0C098, 0.88 + h1 * 0.20);
            if h1 > 0.82 {
                col = mix(col, 0xF0F0E0, 0.45);
            }
            col
        }
        Terrain::Paradox => {
            let flick = ((anim * 3.0 + x as f32 + y as f32).sin() * 0.5 + 0.5) as f32;
            mix(0x4E3A6E, 0xE85AFA, 0.25 + flick * 0.35)
        }
        Terrain::SingularitySwamp => {
            let flick = ((anim * 2.0 + x as f32 * 0.5 - y as f32 * 0.7).sin() * 0.5 + 0.5) as f32;
            mix(0x22223E, 0x8A5AFA, 0.15 + flick * 0.35)
        }
        Terrain::Wasteland => shade(0x8A7A66, 0.86 + h1 * 0.22),
    }
}

fn draw_structure(
    c: &mut Canvas,
    s: Structure,
    px: f32,
    py: f32,
    cs: f32,
    roof: u32,
    season: usize,
    tier: u8,
) {
    match s {
        Structure::Road => {
            let col = 0xC9B081;
            sub_rect(c, px, py, cs, 0.0, 0.30, 1.0, 0.70, shade(col, 0.82));
            sub_rect(c, px, py, cs, 0.30, 0.0, 0.70, 1.0, shade(col, 0.82));
            sub_rect(c, px, py, cs, 0.0, 0.38, 1.0, 0.62, col);
            sub_rect(c, px, py, cs, 0.38, 0.0, 0.62, 1.0, col);
        }
        Structure::Farm => {
            let soil = 0x7B5B39;
            let soil_dark = 0x5F452B;
            let crop = [0x93C653u32, 0xB6C94F, 0xE2B84A, 0xCFC8B6][season.min(3)];
            sub_rect(c, px, py, cs, 0.0, 0.0, 1.0, 1.0, soil_dark);
            sub_rect(c, px, py, cs, 0.08, 0.10, 0.92, 0.90, soil);
            sub_rect(c, px, py, cs, 0.14, 0.20, 0.86, 0.40, crop);
            sub_rect(c, px, py, cs, 0.14, 0.60, 0.86, 0.80, crop);
            sub_rect(c, px, py, cs, 0.14, 0.24, 0.40, 0.34, mix(crop, 0xFFFFFF, 0.25));
        }
        Structure::House => {
            let wall = 0xEAD9B5;
            let wall_dark = 0xCBB58B;
            let ridge = mix(roof, 0xFFFFFF, 0.26);
            let door = 0x5B3A25;
            // walls
            sub_rect(c, px, py, cs, 0.15, 0.40, 0.85, 0.96, wall_dark);
            sub_rect(c, px, py, cs, 0.18, 0.42, 0.82, 0.90, wall);
            // roof
            sub_rect(c, px, py, cs, 0.0, 0.20, 1.0, 0.42, shade(roof, 0.82));
            sub_rect(c, px, py, cs, 0.20, 0.0, 0.80, 0.22, ridge);
            // door
            sub_rect(c, px, py, cs, 0.40, 0.62, 0.60, 0.96, door);
            if tier >= 1 {
                // Upgraded house: upper window and wider roof trim.
                sub_rect(c, px, py, cs, 0.0, 0.36, 1.0, 0.42, mix(roof, 0xFFFFFF, 0.40));
                sub_rect(c, px, py, cs, 0.62, 0.50, 0.76, 0.62, 0xFFDC86);
            }
            if tier >= 2 {
                // Grand house: stone base and gold eave.
                sub_rect(c, px, py, cs, 0.15, 0.86, 0.85, 0.96, 0x9AA2AC);
                sub_rect(c, px, py, cs, 0.28, 0.66, 0.40, 0.80, 0xFFE27A);
            }
        }
        Structure::TownHall => {
            let wall = 0xEFE0BE;
            let wall_dark = 0xCFB98E;
            let ridge = mix(roof, 0xFFFFFF, 0.28);
            let door = 0x55361F;
            // walls
            sub_rect(c, px, py, cs, 0.04, 0.58, 0.96, 0.98, wall_dark);
            sub_rect(c, px, py, cs, 0.08, 0.60, 0.92, 0.94, wall);
            // roof
            sub_rect(c, px, py, cs, 0.0, 0.38, 1.0, 0.60, shade(roof, 0.80));
            sub_rect(c, px, py, cs, 0.20, 0.18, 0.80, 0.40, ridge);
            // tower cap and gold finial
            sub_rect(c, px, py, cs, 0.34, 0.0, 0.66, 0.20, 0xFFE27A);
            // door
            sub_rect(c, px, py, cs, 0.40, 0.66, 0.60, 0.98, door);
            if tier >= 1 {
                // Upgraded hall: side wings and gold trim.
                sub_rect(c, px, py, cs, 0.0, 0.72, 0.16, 0.96, wall_dark);
                sub_rect(c, px, py, cs, 0.84, 0.72, 1.0, 0.96, wall_dark);
                sub_rect(c, px, py, cs, 0.36, 0.16, 0.64, 0.20, 0xFFE27A);
            }
            if tier >= 2 {
                // Grand hall: taller gold crown and banners.
                sub_rect(c, px, py, cs, 0.44, 0.0, 0.56, 0.14, 0xFFE27A);
                sub_rect(c, px, py, cs, 0.18, 0.62, 0.26, 0.88, 0xD8473A);
                sub_rect(c, px, py, cs, 0.74, 0.62, 0.82, 0.88, 0xD8473A);
            }
        }
        Structure::Ruin => {
            sub_rect(c, px, py, cs, 0.10, 0.48, 0.90, 0.92, 0x2E2925);
            sub_rect(c, px, py, cs, 0.16, 0.30, 0.42, 0.72, 0x8C8780);
            sub_rect(c, px, py, cs, 0.22, 0.20, 0.38, 0.36, 0xA39E96);
            sub_rect(c, px, py, cs, 0.56, 0.50, 0.82, 0.80, 0x6E6963);
            sub_rect(c, px, py, cs, 0.46, 0.74, 0.68, 0.88, 0x57524E);
        }
        Structure::Bonfire => {
            sub_rect(c, px, py, cs, 0.20, 0.66, 0.80, 0.86, 0x6A4428);
            sub_rect(c, px, py, cs, 0.30, 0.50, 0.70, 0.68, 0x8A5A32);
            sub_rect(c, px, py, cs, 0.34, 0.40, 0.66, 0.66, 0xFF7A2E);
            sub_rect(c, px, py, cs, 0.42, 0.24, 0.58, 0.52, 0xFFE27A);
        }
        Structure::Well => {
            sub_rect(c, px, py, cs, 0.24, 0.50, 0.76, 0.86, 0x8C99A6);
            sub_rect(c, px, py, cs, 0.32, 0.56, 0.68, 0.80, 0x2F6B8E);
            sub_rect(c, px, py, cs, 0.18, 0.16, 0.82, 0.30, 0x8A5A32);
            sub_rect(c, px, py, cs, 0.24, 0.30, 0.34, 0.54, 0x6A4428);
            sub_rect(c, px, py, cs, 0.66, 0.30, 0.76, 0.54, 0x6A4428);
        }
        Structure::Temple => {
            sub_rect(c, px, py, cs, 0.10, 0.28, 0.90, 0.40, 0xFFE27A);
            sub_rect(c, px, py, cs, 0.14, 0.40, 0.86, 0.50, 0xEAD9B5);
            sub_rect(c, px, py, cs, 0.18, 0.50, 0.30, 0.84, 0xEAD9B5);
            sub_rect(c, px, py, cs, 0.70, 0.50, 0.82, 0.84, 0xEAD9B5);
            sub_rect(c, px, py, cs, 0.42, 0.58, 0.58, 0.84, 0xCBB58B);
            sub_rect(c, px, py, cs, 0.10, 0.84, 0.90, 0.94, 0xCBB58B);
        }
        Structure::Library => {
            sub_rect(c, px, py, cs, 0.12, 0.34, 0.88, 0.94, 0xA9744A);
            sub_rect(c, px, py, cs, 0.10, 0.18, 0.90, 0.36, 0x7A3B2E);
            sub_rect(c, px, py, cs, 0.22, 0.46, 0.78, 0.56, 0xF4E8D0);
            sub_rect(c, px, py, cs, 0.22, 0.66, 0.78, 0.76, 0xF4E8D0);
            sub_rect(c, px, py, cs, 0.42, 0.78, 0.58, 0.94, 0x4A2A20);
        }
        Structure::Barracks => {
            sub_rect(c, px, py, cs, 0.10, 0.32, 0.90, 0.94, 0x7C838D);
            sub_rect(c, px, py, cs, 0.10, 0.20, 0.90, 0.34, 0x5A616B);
            sub_rect(c, px, py, cs, 0.42, 0.42, 0.58, 0.74, 0xC0392B);
            sub_rect(c, px, py, cs, 0.44, 0.62, 0.56, 0.82, 0xEAD9B5);
        }
        Structure::Watchtower => {
            sub_rect(c, px, py, cs, 0.30, 0.22, 0.70, 0.94, 0x9AA2AC);
            sub_rect(c, px, py, cs, 0.22, 0.10, 0.78, 0.26, shade(roof, 0.82));
            sub_rect(c, px, py, cs, 0.42, 0.36, 0.58, 0.52, 0x2A3036);
            sub_rect(c, px, py, cs, 0.36, 0.80, 0.64, 0.94, 0x6B7480);
        }
        Structure::Market => {
            sub_rect(c, px, py, cs, 0.18, 0.28, 0.82, 0.46, 0xF4E8D0);
            sub_rect(c, px, py, cs, 0.10, 0.44, 0.90, 0.56, 0xD8473A);
            sub_rect(c, px, py, cs, 0.18, 0.56, 0.28, 0.88, 0x8A5A32);
            sub_rect(c, px, py, cs, 0.72, 0.56, 0.82, 0.88, 0x8A5A32);
            sub_rect(c, px, py, cs, 0.30, 0.66, 0.70, 0.86, 0xC9B081);
        }
        Structure::Mine => {
            sub_rect(c, px, py, cs, 0.12, 0.46, 0.88, 0.94, 0x6B6468);
            sub_rect(c, px, py, cs, 0.30, 0.56, 0.70, 0.94, 0x1E1B1A);
            sub_rect(c, px, py, cs, 0.22, 0.38, 0.34, 0.94, 0x8A5A32);
            sub_rect(c, px, py, cs, 0.66, 0.38, 0.78, 0.94, 0x8A5A32);
            sub_rect(c, px, py, cs, 0.20, 0.30, 0.80, 0.44, 0x8A5A32);
            sub_rect(c, px, py, cs, 0.60, 0.68, 0.72, 0.80, 0xF2C14E);
        }
        Structure::Dock => {
            sub_rect(c, px, py, cs, 0.08, 0.40, 0.92, 0.86, 0x8A5A32);
            sub_rect(c, px, py, cs, 0.14, 0.46, 0.86, 0.56, 0xB07A4A);
            sub_rect(c, px, py, cs, 0.14, 0.66, 0.86, 0.76, 0xB07A4A);
            sub_rect(c, px, py, cs, 0.18, 0.20, 0.30, 0.44, 0x6A4428);
            sub_rect(c, px, py, cs, 0.42, 0.24, 0.82, 0.36, 0xF4E8D0);
        }
        Structure::Windmill => {
            sub_rect(c, px, py, cs, 0.36, 0.48, 0.64, 0.94, 0xEAD9B5);
            sub_rect(c, px, py, cs, 0.32, 0.34, 0.68, 0.50, shade(roof, 0.8));
            sub_rect(c, px, py, cs, 0.10, 0.31, 0.90, 0.41, 0xF4E8D0);
            sub_rect(c, px, py, cs, 0.46, 0.06, 0.54, 0.42, 0xF4E8D0);
            sub_rect(c, px, py, cs, 0.44, 0.32, 0.56, 0.40, 0x8A5A32);
            sub_rect(c, px, py, cs, 0.42, 0.82, 0.58, 0.94, 0x5B3A25);
        }
        Structure::Statue => {
            sub_rect(c, px, py, cs, 0.26, 0.74, 0.74, 0.94, 0x8C8780);
            sub_rect(c, px, py, cs, 0.36, 0.34, 0.64, 0.76, 0xC7D0D8);
            sub_rect(c, px, py, cs, 0.40, 0.16, 0.60, 0.36, 0xDDE5EA);
            sub_rect(c, px, py, cs, 0.44, 0.20, 0.56, 0.28, 0xF2C14E);
        }
        Structure::School => {
            sub_rect(c, px, py, cs, 0.10, 0.42, 0.90, 0.94, 0xEAD9B5);
            sub_rect(c, px, py, cs, 0.06, 0.24, 0.94, 0.44, shade(roof, 0.85));
            sub_rect(c, px, py, cs, 0.42, 0.48, 0.58, 0.60, 0xF2C14E);
            sub_rect(c, px, py, cs, 0.18, 0.64, 0.34, 0.82, 0x86D7EE);
            sub_rect(c, px, py, cs, 0.68, 0.64, 0.82, 0.82, 0x86D7EE);
            sub_rect(c, px, py, cs, 0.42, 0.68, 0.58, 0.94, 0x5B3A25);
        }
        Structure::Wall => {
            sub_rect(c, px, py, cs, 0.06, 0.30, 0.94, 0.96, 0x8A8F96);
            sub_rect(c, px, py, cs, 0.10, 0.24, 0.46, 0.46, 0xA8AEB6);
            sub_rect(c, px, py, cs, 0.54, 0.24, 0.90, 0.46, 0xA8AEB6);
            sub_rect(c, px, py, cs, 0.10, 0.56, 0.46, 0.64, 0x6B7178);
            sub_rect(c, px, py, cs, 0.54, 0.56, 0.90, 0.64, 0x6B7178);
            sub_rect(c, px, py, cs, 0.44, 0.24, 0.56, 0.96, 0x5E646B);
        }
        Structure::EvilWall => {
            sub_rect(c, px, py, cs, 0.06, 0.26, 0.94, 0.96, 0x2A2030);
            sub_rect(c, px, py, cs, 0.12, 0.18, 0.34, 0.44, 0x4A3058);
            sub_rect(c, px, py, cs, 0.40, 0.34, 0.60, 0.44, 0xE05D5D);
            sub_rect(c, px, py, cs, 0.66, 0.18, 0.88, 0.44, 0x4A3058);
            sub_rect(c, px, py, cs, 0.14, 0.64, 0.40, 0.74, 0xE05D5D);
            sub_rect(c, px, py, cs, 0.60, 0.64, 0.86, 0.74, 0xE05D5D);
        }
        Structure::Bush => {
            sub_rect(c, px, py, cs, 0.22, 0.42, 0.78, 0.88, 0x2F6B3A);
            sub_rect(c, px, py, cs, 0.30, 0.30, 0.70, 0.52, 0x3F8A4A);
            sub_rect(c, px, py, cs, 0.34, 0.46, 0.44, 0.56, 0xE05D5D);
            sub_rect(c, px, py, cs, 0.58, 0.58, 0.68, 0.68, 0xE05D5D);
            sub_rect(c, px, py, cs, 0.42, 0.70, 0.52, 0.80, 0xF2C14E);
        }
        Structure::ConstructionSite => {
            // Scaffold and stacked planks.
            sub_rect(c, px, py, cs, 0.12, 0.72, 0.88, 0.92, 0x7B5B39);
            sub_rect(c, px, py, cs, 0.18, 0.24, 0.28, 0.88, 0x8A5A32);
            sub_rect(c, px, py, cs, 0.72, 0.24, 0.82, 0.88, 0x8A5A32);
            sub_rect(c, px, py, cs, 0.18, 0.34, 0.82, 0.44, 0xB07A4A);
            sub_rect(c, px, py, cs, 0.18, 0.58, 0.82, 0.66, 0xB07A4A);
            sub_rect(c, px, py, cs, 0.34, 0.52, 0.58, 0.56, 0xC9A05A);
        }
        Structure::Tent => {
            // Hide tent with a dark opening.
            sub_rect(c, px, py, cs, 0.14, 0.54, 0.86, 0.92, shade(roof, 0.72));
            sub_rect(c, px, py, cs, 0.28, 0.30, 0.72, 0.62, roof);
            sub_rect(c, px, py, cs, 0.42, 0.16, 0.58, 0.36, mix(roof, 0xFFFFFF, 0.30));
            sub_rect(c, px, py, cs, 0.44, 0.64, 0.56, 0.92, 0x2A1E18);
        }
        Structure::TrainingDummy => {
            // Wooden post with a crossbar and sack head.
            sub_rect(c, px, py, cs, 0.46, 0.30, 0.54, 0.94, 0x8A5A32);
            sub_rect(c, px, py, cs, 0.22, 0.42, 0.78, 0.50, 0x8A5A32);
            sub_rect(c, px, py, cs, 0.38, 0.14, 0.62, 0.34, 0xD9C28A);
            sub_rect(c, px, py, cs, 0.28, 0.70, 0.72, 0.78, 0xB07A4A);
            sub_rect(c, px, py, cs, 0.38, 0.86, 0.62, 0.96, 0x6A4428);
        }
        Structure::Stockpile => {
            // Stacked crates and sacks.
            sub_rect(c, px, py, cs, 0.12, 0.50, 0.52, 0.88, 0xA9744A);
            sub_rect(c, px, py, cs, 0.16, 0.54, 0.48, 0.60, 0xC9A05A);
            sub_rect(c, px, py, cs, 0.50, 0.42, 0.88, 0.88, 0x8A5A32);
            sub_rect(c, px, py, cs, 0.54, 0.46, 0.84, 0.52, 0xB07A4A);
            sub_rect(c, px, py, cs, 0.30, 0.24, 0.66, 0.46, 0xD9C28A);
            sub_rect(c, px, py, cs, 0.36, 0.30, 0.60, 0.34, 0xB09A62);
        }
        Structure::FireproofStockpile => {
            // Stone crate with a red-hot rim.
            sub_rect(c, px, py, cs, 0.12, 0.46, 0.88, 0.90, 0x6E6963);
            sub_rect(c, px, py, cs, 0.18, 0.52, 0.82, 0.62, 0x8C8780);
            sub_rect(c, px, py, cs, 0.12, 0.42, 0.88, 0.48, 0xE2702E);
            sub_rect(c, px, py, cs, 0.28, 0.26, 0.72, 0.44, 0xB0B0B0);
            sub_rect(c, px, py, cs, 0.36, 0.30, 0.64, 0.40, 0xF2C14E);
        }
        Structure::AcidproofStockpile => {
            // Sealed green vat with a metal band.
            sub_rect(c, px, py, cs, 0.14, 0.44, 0.86, 0.90, 0x4A5E4A);
            sub_rect(c, px, py, cs, 0.20, 0.50, 0.80, 0.82, 0x62805E);
            sub_rect(c, px, py, cs, 0.16, 0.62, 0.84, 0.68, 0x9AA2AC);
            sub_rect(c, px, py, cs, 0.30, 0.26, 0.70, 0.46, 0x9BE06A);
            sub_rect(c, px, py, cs, 0.38, 0.30, 0.62, 0.40, 0xD8F5A0);
        }
        Structure::Abandoned => {
            // Broken dark house with a fallen roof beam.
            sub_rect(c, px, py, cs, 0.16, 0.46, 0.84, 0.92, 0x5A4A3C);
            sub_rect(c, px, py, cs, 0.20, 0.50, 0.80, 0.86, 0x463A30);
            sub_rect(c, px, py, cs, 0.08, 0.30, 0.64, 0.44, 0x3A2E26);
            sub_rect(c, px, py, cs, 0.56, 0.24, 0.72, 0.40, 0x6E5E50);
            sub_rect(c, px, py, cs, 0.40, 0.62, 0.58, 0.92, 0x1E1814);
            sub_rect(c, px, py, cs, 0.26, 0.66, 0.34, 0.76, 0x2A2420);
        }
        Structure::None => {}
    }
}

fn draw_person(
    c: &mut Canvas,
    g: &Game,
    cr: &Creature,
    sx: f32,
    sy: f32,
    u: f32,
    _anim: f32,
    _idx: usize,
) {
    let race = match cr.kind.race() {
        Some(r) => r,
        None => return,
    };
    let x0 = sx - 2.0 * u;
    let y0 = sy - 2.0 * u;
    let kc = if cr.kingdom > 0 && (cr.kingdom as usize) < g.kingdoms.len() {
        g.kingdoms[cr.kingdom as usize].color
    } else {
        0x9AA2AC
    };
    let tunic = mix(kc, 0xFFFFFF, 0.04);
    let tunic_dark = shade(tunic, 0.80);
    let mut skin = match crate::world::phenotype_color(cr.phenotype) {
        Some(c) => c,
        None => match race {
            Race::Human => 0xF0C28A,
            Race::Elf => 0xF6DDB5,
            Race::Dwarf => 0xE6B47A,
            Race::Orc => 0x7FBF5F,
            Race::Evolved(k) => k.info().body,
        },
    };
    if cr.infected {
        skin = mix(skin, 0x86A85A, 0.55);
    }
    let hair = match race {
        Race::Human => 0x5E3B24,
        Race::Elf => 0xE6D36A,
        Race::Dwarf => 0xE4EAEF,
        Race::Orc => 0x2D4527,
        Race::Evolved(k) => shade(k.info().accent, 0.8),
    };
    let soldier = cr.role == Role::Soldier;

    // shadow
    c.rect_alpha(x0, y0 + 5.0 * u, 4.0 * u, (u * 0.6).max(1.0), 0x000000, 80);
    let y1 = y0 + u;
    let y2 = y0 + 2.0 * u;
    let y3 = y0 + 3.0 * u;
    let y4 = y0 + 4.0 * u;

    // row 0: hair or helmet
    if soldier {
        c.rect(x0, y0, 4.0 * u, u, 0xC7D0D8);
        c.rect(x0 + u, y0, 2.0 * u, u, 0xEEF3F7);
    } else {
        c.rect(x0, y0, 4.0 * u, u, hair);
        if race != Race::Dwarf {
            c.rect(x0 + u, y0, 2.0 * u, u, mix(hair, 0xFFFFFF, 0.22));
        }
    }
    // row 1: head
    if race == Race::Elf {
        c.rect(x0, y1, 4.0 * u, u, skin);
    } else {
        c.rect(x0 + u, y1, 2.0 * u, u, skin);
        if race != Race::Dwarf {
            c.rect(x0 + 2.0 * u, y1, u, u, 0x2A1C16);
        }
    }
    // row 2: arms and torso
    if race == Race::Dwarf {
        c.rect(x0, y2, 4.0 * u, u, tunic_dark);
        c.rect(x0 + u, y2, 2.0 * u, u, hair);
    } else {
        c.rect(x0, y2, 4.0 * u, u, tunic_dark);
        c.rect(x0 + u, y2, 2.0 * u, u, tunic);
        if race == Race::Orc {
            c.rect(x0 + u, y2, u, u, 0xF4F1E8);
            c.rect(x0 + 2.0 * u, y2, u, u, 0xF4F1E8);
        }
    }
    // row 3: lower torso
    c.rect(x0 + u, y3, 2.0 * u, u, tunic_dark);
    // row 4: legs
    c.rect(x0 + u, y4, u, u, 0x2B3036);
    c.rect(x0 + 2.0 * u, y4, u, u, 0x2B3036);

    // race weapon
    if soldier {
        match cr.weapon {
            Weapon::Bow => {
                c.rect(x0 + 4.0 * u, y1, u, 3.0 * u, 0x8A5A32);
                c.rect(x0 + 4.0 * u, y1, u, u, 0xE8E2D0);
                c.rect(x0 + 4.0 * u, y3, u, u, 0xE8E2D0);
            }
            Weapon::Warhammer => {
                c.rect(x0 + 4.0 * u, y3, u, 2.0 * u, 0x8A5A32);
                c.rect(x0 + 4.0 * u, y1, 2.0 * u, 2.0 * u, 0xC7D0D8);
                c.rect(x0 + 4.0 * u, y2, 2.0 * u, u, 0x8C99A6);
            }
            Weapon::Axe => {
                c.rect(x0 + 4.0 * u, y1, u, 3.0 * u, 0x8A5A32);
                c.rect(x0 + 5.0 * u, y2, u, u, 0xDDE5EA);
            }
            _ => {
                c.rect(x0 + 4.0 * u, y2, u, 2.0 * u, 0xDDE5EA);
                c.rect(x0 + 4.0 * u, y4, u, u, 0x8A5A32);
            }
        }
    }
    // king crown
    if cr.kingdom > 0 && (cr.kingdom as usize) < g.kingdoms.len() {
        let kd = &g.kingdoms[cr.kingdom as usize];
        if kd.king != 0 && kd.king == cr.id {
            let gold = 0xF2C14E;
            let band_h = (u * 0.45).max(1.0);
            c.rect(x0, y0 - u, 4.0 * u, band_h, gold);
            c.rect(x0, y0 - u - band_h, (u * 0.7).max(1.0), band_h, 0xFFE88A);
            c.rect(x0 + 1.65 * u, y0 - u - band_h * 1.35, (u * 0.7).max(1.0), band_h * 1.35, 0xFFE88A);
            c.rect(x0 + 3.3 * u, y0 - u - band_h, (u * 0.7).max(1.0), band_h, 0xFFE88A);
        }
    }
    // status marks
    draw_status_marks(c, cr, x0, y0 - u, u);
    // health bar when hurt
    if cr.hp < cr.max_hp - 0.35 {
        let ratio = (cr.hp / cr.max_hp).clamp(0.0, 1.0);
        let bw = 4.0 * u;
        let bh = (u * 0.6).max(1.0);
        let by = y0 - 2.0 * u;
        c.rect(x0, by, bw, bh, 0x14191D);
        c.rect(
            x0,
            by,
            (bw * ratio).max(1.0),
            bh,
            if ratio > 0.5 { 0x7BD36B } else { 0xE8694E },
        );
    }
}

fn draw_status_marks(c: &mut Canvas, cr: &Creature, x0: f32, y: f32, u: f32) {
    let ms = (u * 0.8).max(1.0);
    let mut slot = 0.0f32;
    let mut mark = |c: &mut Canvas, color: u32| {
        c.rect(x0 + slot * u, y, ms, ms, color);
        slot += 1.0;
    };
    if cr.burning > 0.0 {
        mark(c, 0xFF8A2E);
    }
    if cr.bleeding > 0.0 {
        mark(c, 0xD44B3E);
    }
    if cr.poisoned > 0.0 {
        mark(c, 0x7BD36B);
    }
    if cr.stunned > 0.0 {
        mark(c, 0xFFE27A);
    }
    if cr.blessed > 0.0 {
        mark(c, 0xFFF3C4);
    }
    if cr.infected {
        mark(c, 0xB687F5);
    }
}

fn draw_animal(c: &mut Canvas, cr: &Creature, sx: f32, sy: f32, u: f32) {
    let x0 = sx - 2.0 * u;
    let y0 = sy - 2.0 * u;
    c.rect_alpha(x0, y0 + 3.0 * u, 4.0 * u, (u * 0.6).max(1.0), 0x000000, 70);
    if cr.kind == CreatureKind::Sheep {
        let base = crate::world::phenotype_color(cr.phenotype).unwrap_or(0xF4F1E6);
        let wool = if cr.infected { 0xC9D3A8 } else { base };
        c.rect(x0 + u, y0, 2.0 * u, u, wool);
        c.rect(x0, y0 + u, 4.0 * u, u, wool);
        c.rect(x0, y0 + u, 4.0 * u, (u * 0.3).max(1.0), 0xFFFFFF);
        c.rect(x0 + u, y0 + 2.0 * u, 2.0 * u, u, 0x625C55);
        c.rect(x0 + 2.0 * u, y0 + 2.0 * u, u, u, 0x2A2622);
    } else {
        let base = crate::world::phenotype_color(cr.phenotype).unwrap_or(0x8C99A6);
        let fur = if cr.infected { 0x8C9E6C } else { base };
        let dark = shade(fur, 0.68);
        let light = 0xD8DEE3;
        c.rect(x0, y0, u, u, dark);
        c.rect(x0 + 3.0 * u, y0, u, u, dark);
        c.rect(x0, y0 + u, 4.0 * u, u, fur);
        c.rect(x0 + 2.0 * u, y0 + u, u, u, 0xF2C14E);
        c.rect(x0 + u, y0 + 2.0 * u, 2.0 * u, u, light);
        c.rect(x0 + u, y0 + 2.0 * u, u, u, 0x2A2622);
    }
    draw_status_marks(c, cr, x0, y0 - 1.7 * u, u);
    if cr.hp < cr.max_hp - 0.35 {
        let ratio = (cr.hp / cr.max_hp).clamp(0.0, 1.0);
        let bw = 4.0 * u;
        let bh = (u * 0.6).max(1.0);
        let by = y0 - u;
        c.rect(x0, by, bw, bh, 0x14191D);
        c.rect(
            x0,
            by,
            (bw * ratio).max(1.0),
            bh,
            if ratio > 0.5 { 0x7BD36B } else { 0xE8694E },
        );
    }
}

fn draw_species_creature(c: &mut Canvas, cr: &Creature, sx: f32, sy: f32, u0: f32) {
    let info = cr.kind.info();
    let u = u0 * info.size;
    let x0 = sx - 2.0 * u;
    let y0 = sy - 2.0 * u;
    let body = match crate::world::phenotype_color(cr.phenotype) {
        Some(pc) => mix(info.body, pc, 0.55),
        None => info.body,
    };
    let accent = info.accent;
    let dark = shade(body, 0.68);
    let light = mix(body, 0xFFFFFF, 0.25);
    c.rect_alpha(x0, y0 + 3.4 * u, 4.0 * u, (u * 0.6).max(1.0), 0x000000, 70);
    match info.shape {
        Shape::Humanoid => {
            let head = mix(body, 0xFFFFFF, 0.18);
            c.rect(x0 + u, y0, 2.0 * u, u, accent);
            c.rect(x0 + u, y0 + u, 2.0 * u, u, head);
            c.rect(x0 + 1.4 * u, y0 + 1.25 * u, 0.32 * u, 0.32 * u, 0x18181C);
            c.rect(x0 + 2.3 * u, y0 + 1.25 * u, 0.32 * u, 0.32 * u, 0x18181C);
            c.rect(x0, y0 + 2.0 * u, 4.0 * u, u, dark);
            c.rect(x0 + u, y0 + 2.0 * u, 2.0 * u, u, body);
            c.rect(x0 + u, y0 + 3.0 * u, 2.0 * u, u, dark);
            c.rect(x0 + u, y0 + 4.0 * u, u, u, 0x2B3036);
            c.rect(x0 + 2.0 * u, y0 + 4.0 * u, u, u, 0x2B3036);
        }
        Shape::Quadruped => {
            c.rect(x0 + 0.8 * u, y0 + 1.4 * u, 2.4 * u, 1.4 * u, body);
            c.rect(x0 + 2.6 * u, y0 + 0.8 * u, 1.4 * u, 1.4 * u, light);
            c.rect(x0 + 3.4 * u, y0 + 1.2 * u, 0.6 * u, 0.5 * u, accent);
            c.rect(x0 + 2.9 * u, y0 + 1.1 * u, 0.3 * u, 0.3 * u, 0x18181C);
            c.rect(x0 + 0.9 * u, y0 + 2.6 * u, 0.55 * u, u, dark);
            c.rect(x0 + 2.6 * u, y0 + 2.6 * u, 0.55 * u, u, dark);
            c.rect(x0 + 1.0 * u, y0 + 1.8 * u, 2.4 * u, 0.5 * u, mix(body, 0xFFFFFF, 0.14));
        }
        Shape::Bird => {
            c.rect(x0 + 1.2 * u, y0 + 1.4 * u, 2.0 * u, 2.0 * u, body);
            c.rect(x0 + 2.6 * u, y0 + 0.6 * u, 1.2 * u, 1.2 * u, light);
            c.rect(x0 + 3.6 * u, y0 + 1.0 * u, 0.6 * u, 0.4 * u, accent);
            c.rect(x0 + 2.9 * u, y0 + 0.8 * u, 0.3 * u, 0.3 * u, 0x18181C);
            c.rect(x0 + 0.8 * u, y0 + 1.8 * u, 0.7 * u, 1.3 * u, dark);
            c.rect(x0 + 1.7 * u, y0 + 3.4 * u, 0.4 * u, 0.9 * u, 0x8A5A32);
            c.rect(x0 + 2.6 * u, y0 + 3.4 * u, 0.4 * u, 0.9 * u, 0x8A5A32);
        }
        Shape::Fish => {
            c.rect(x0 + 0.8 * u, y0 + 1.8 * u, 2.4 * u, 1.4 * u, body);
            c.rect(x0 + 1.4 * u, y0 + 1.4 * u, 1.2 * u, 0.5 * u, light);
            c.rect(x0 + 3.2 * u, y0 + 1.5 * u, 0.8 * u, 2.0 * u, accent);
            c.rect(x0 + 1.2 * u, y0 + 2.2 * u, 0.35 * u, 0.35 * u, 0x18181C);
        }
        Shape::Insect => {
            c.rect(x0 + 1.4 * u, y0 + 1.4 * u, 1.2 * u, 2.2 * u, body);
            c.rect(x0 + 0.3 * u, y0 + 1.0 * u, 1.2 * u, 1.2 * u, mix(accent, 0xFFFFFF, 0.35));
            c.rect(x0 + 2.5 * u, y0 + 1.0 * u, 1.2 * u, 1.2 * u, mix(accent, 0xFFFFFF, 0.35));
            c.rect(x0 + 1.7 * u, y0 + 0.8 * u, 0.6 * u, 0.6 * u, accent);
            c.rect(x0 + 0.8 * u, y0 + 3.4 * u, 0.4 * u, 0.7 * u, dark);
            c.rect(x0 + 2.4 * u, y0 + 3.4 * u, 0.4 * u, 0.7 * u, dark);
        }
        Shape::Flyer => {
            c.rect(x0 + 0.1 * u, y0 + 1.2 * u, 1.4 * u, 1.0 * u, accent);
            c.rect(x0 + 2.5 * u, y0 + 1.2 * u, 1.4 * u, 1.0 * u, accent);
            c.rect(x0 + 1.4 * u, y0 + 1.0 * u, 1.2 * u, 2.2 * u, body);
            c.rect(x0 + 1.6 * u, y0 + 0.4 * u, 0.8 * u, 0.8 * u, body);
            c.rect(x0 + 1.75 * u, y0 + 0.6 * u, 0.5 * u, 0.3 * u, 0x18181C);
            c.rect(x0 + 1.4 * u, y0 + 2.4 * u, 1.2 * u, 0.6 * u, dark);
        }
        Shape::Blob => {
            c.rect(x0 + 0.8 * u, y0 + 1.0 * u, 2.4 * u, 2.8 * u, body);
            c.rect(x0 + 0.4 * u, y0 + 2.2 * u, 3.2 * u, 1.6 * u, body);
            c.rect(x0 + 1.3 * u, y0 + 1.4 * u, 0.4 * u, 0.4 * u, accent);
            c.rect(x0 + 2.3 * u, y0 + 1.4 * u, 0.4 * u, 0.4 * u, accent);
            c.rect(x0 + 1.1 * u, y0 + 1.2 * u, 1.8 * u, 0.4 * u, mix(body, 0xFFFFFF, 0.25));
        }
    }
    draw_status_marks(c, cr, sx - 2.0 * u0, sy - 2.0 * u - 1.05 * u0, u0);
    if cr.hp < cr.max_hp - 0.35 {
        let ratio = (cr.hp / cr.max_hp).clamp(0.0, 1.0);
        let bw = 4.0 * u0;
        let bh = (u0 * 0.6).max(1.0);
        let bx = sx - 2.0 * u0;
        let by = sy - 2.0 * u - 2.0 * u0;
        c.rect(bx, by, bw, bh, 0x14191D);
        c.rect(
            bx,
            by,
            (bw * ratio).max(1.0),
            bh,
            if ratio > 0.5 { 0x7BD36B } else { 0xE8694E },
        );
    }
}

pub fn render_map(
    c: &mut Canvas,
    g: &Game,
    l: &Layout,
    anim: f32,
    selected: Option<Tool>,
    brush: i32,
    mouse: Option<(f32, f32)>,
    mouse_in_map: bool,
    pinned: Option<u64>,
    selected_kingdom: Option<u16>,
    trait_brush: bool,
) {
    let cs = l.cell;
    let view = l.map_view;
    c.set_clip(view.x, view.y, view.w, view.h);

    // screen shake offset
    let mut ox = l.map_x;
    let mut oy = l.map_y;
    if g.shake > 0.01 {
        let s = (g.shake.min(1.0) * 4.0 * cs / 5.0).ceil().max(1.0);
        let ph = anim * 63.0;
        ox += ((ph * 1.7).sin() * s * 0.8).round();
        oy += ((ph * 2.3).cos() * s * 0.8).round();
    }
    let season = g.season_index();
    let night_alpha = ((1.0 - g.sunlight()) * 0.62 * 255.0).clamp(0.0, 255.0) as u8;
    let night = night_alpha > 12;

    // Only draw cells that intersect the viewport (important when zoomed in).
    let x0 = (((view.x - ox) / cs).floor() as i32 - 1).clamp(0, world_w() as i32) as usize;
    let x1 = (((view.x + view.w - ox) / cs).ceil() as i32 + 1).clamp(0, world_w() as i32) as usize;
    let y0 = (((view.y - oy) / cs).floor() as i32 - 1).clamp(0, world_h() as i32) as usize;
    let y1 = (((view.y + view.h - oy) / cs).ceil() as i32 + 1).clamp(0, world_h() as i32) as usize;

    // --- terrain and buildings ---
    for y in y0..y1 {
        let py = oy + y as f32 * cs;
        let y_u = y as u32;
        for x in x0..x1 {
            let i = y * world_w() + x;
            let px = ox + x as f32 * cs;
            let t = g.terrain[i];
            let x_u = x as u32;
            let h1 = hash01(x_u, y_u, g.seed ^ 0x51A7_77);
            let mut col = tile_base(t, h1, anim, x_u, y_u, season);
            let own = g.owner[i];
            let kcol = if own > 0 {
                g.kingdoms[own as usize].color
            } else {
                0
            };
            if own > 0 {
                col = mix(col, kcol, if g.show_tint { 0.13 } else { 0.03 });
            }
            if g.layer != Layer::None {
                if let Some(lc) = layer_overlay(g, own, selected_kingdom) {
                    col = mix(col, lc, if g.layer == Layer::Relations { 0.48 } else { 0.40 });
                }
            }
            c.rect(px, py, cs, cs, col);

            // terrain detail
            match t {
                Terrain::Forest => {
                    // forest floor: moss patches and small roots, trees are drawn above
                    if h1 > 0.52 {
                        sub_rect(c, px, py, cs, 0.16, 0.22, 0.52, 0.40, shade(col, 0.80));
                    }
                    if h1 < 0.34 {
                        sub_rect(c, px, py, cs, 0.58, 0.60, 0.84, 0.76, mix(col, 0x2C5A34, 0.55));
                    }
                    if h1 > 0.86 {
                        sub_rect(c, px, py, cs, 0.30, 0.72, 0.46, 0.80, 0x5A4028);
                    }
                }
                Terrain::Hills => {
                    if h1 > 0.35 {
                        sub_rect(c, px, py, cs, 0.18, 0.14, 0.82, 0.34, mix(col, 0xD9D68A, 0.32));
                        sub_rect(c, px, py, cs, 0.18, 0.68, 0.82, 0.86, shade(col, 0.72));
                    }
                }
                Terrain::Mountain => {
                    sub_rect(c, px, py, cs, 0.56, 0.46, 0.88, 0.88, shade(col, 0.66));
                    if h1 > 0.52 {
                        sub_rect(c, px, py, cs, 0.26, 0.04, 0.74, 0.30, 0xE3ECF0);
                        sub_rect(c, px, py, cs, 0.26, 0.30, 0.48, 0.46, 0xA9B8C4);
                    } else if h1 > 0.18 {
                        sub_rect(c, px, py, cs, 0.16, 0.16, 0.48, 0.36, mix(col, 0xD6DEE4, 0.45));
                    }
                }
                Terrain::Snow => {
                    sub_rect(c, px, py, cs, 0.52, 0.52, 0.88, 0.84, 0xC3D2DD);
                    if h1 > 0.55 {
                        sub_rect(c, px, py, cs, 0.16, 0.18, 0.52, 0.36, 0xFFFFFF);
                    }
                }
                Terrain::Sand => {
                    if h1 > 0.82 {
                        sub_rect(c, px, py, cs, 0.25, 0.55, 0.60, 0.72, 0xC7AF70);
                    }
                }
                Terrain::Lava => {
                    let pulse = ((anim * 4.0 + x as f32 * 0.5 + y as f32 * 0.9).sin() * 0.5 + 0.5) as f32;
                    sub_rect(
                        c,
                        px,
                        py,
                        cs,
                        0.20,
                        0.20,
                        0.70,
                        0.55,
                        mix(0xFF7A2E, 0xFFE27A, pulse),
                    );
                }
                Terrain::Ash => {
                    if h1 > 0.93 {
                        sub_rect(c, px, py, cs, 0.35, 0.35, 0.60, 0.60, 0xE2702E);
                    }
                }
                _ => {}
            }

            // structure
            let st = g.structure[i];
            if st != Structure::None {
                let roof = if own > 0 {
                    mix(kcol, 0x2B1D16, 0.16)
                } else {
                    0xB5583C
                };
                draw_structure(c, st, px, py, cs, roof, season, g.tier[i]);
            }

            // building damage cracks and scorch marks
            let dmg = g.damage[i];
            if dmg > 0
                && !matches!(
                    st,
                    Structure::None | Structure::Ruin | Structure::Bush | Structure::Farm
                )
            {
                sub_rect(c, px, py, cs, 0.10, 0.52, 0.62, 0.58, 0x1A1512);
                sub_rect(c, px, py, cs, 0.40, 0.18, 0.46, 0.62, 0x1A1512);
                if dmg >= 2 {
                    sub_rect(c, px, py, cs, 0.52, 0.46, 0.88, 0.54, 0x0E0B09);
                    sub_rect(c, px, py, cs, 0.20, 0.20, 0.28, 0.50, 0x0E0B09);
                    sub_rect(c, px, py, cs, 0.0, 0.0, 1.0, 0.14, 0x100C0A);
                }
                if dmg >= 3 {
                    c.rect_alpha(px, py, cs, cs, 0x1A1008, 60);
                    sub_rect(c, px, py, cs, 0.60, 0.58, 0.78, 0.78, 0xF08A4A);
                }
            }

            // ore veins and relics
            let ore = g.ore[i];
            if ore > 0 {
                let oc = match ore {
                    1 => 0xB0B0B0,
                    2 => 0xC0885A,
                    3 => 0xD8DCE0,
                    4 => 0x7FD8E8,
                    5 => 0xFFE08A,
                    6 => 0xFFD23E,
                    _ => 0xFFFFFF,
                };
                sub_rect(c, px, py, cs, 0.36, 0.36, 0.64, 0.64, 0x1A1A1A);
                sub_rect(c, px, py, cs, 0.40, 0.40, 0.60, 0.60, oc);
            }
            let relic = g.relic[i];
            if relic > 0 {
                let rc = match relic {
                    1 => 0xFFD23E,
                    2 => 0x8FD8E8,
                    3 => 0x7FC86A,
                    4 => 0xA0A0A8,
                    5 => 0xB07AE0,
                    6 => 0xFFE08A,
                    7 => 0xC07AE8,
                    8 => 0xA8E4FF,
                    9 => 0xFF7A3E,
                    10 => 0xFFF2B0,
                    11 => 0xFFD23E,
                    12 => 0xE67EB5,
                    13 => 0x7FFFD4,
                    14 => 0xFF9A3E,
                    _ => 0xFFFFFF,
                };
                sub_rect(c, px, py, cs, 0.26, 0.22, 0.74, 0.70, 0x0B141A);
                sub_rect(c, px, py, cs, 0.34, 0.30, 0.66, 0.62, rc);
                sub_rect(c, px, py, cs, 0.44, 0.40, 0.56, 0.52, 0xFFFFFF);
            }

            // territory border (drawn inside this tile)
            if own > 0 {
                let bt = (cs * 0.22).round().clamp(1.0, 3.0);
                if x == 0 || g.owner[i - 1] != own {
                    c.rect(px, py, bt, cs, kcol);
                }
                if x == world_w() - 1 || g.owner[i + 1] != own {
                    c.rect(px + cs - bt, py, bt, cs, kcol);
                }
                if y == 0 || g.owner[i - world_w()] != own {
                    c.rect(px, py, cs, bt, kcol);
                }
                if y == world_h() - 1 || g.owner[i + world_w()] != own {
                    c.rect(px, py + cs - bt, cs, bt, kcol);
                }
            }
        }
    }

    // --- trees: one object per tile with growth stages and species shapes ---
    draw_trees(c, g, ox, oy, cs, view, season, anim);

    // --- buildings with structures are drawn, now creatures ---
    let u = (cs / 5.0).round().clamp(1.0, 8.0);
    let creature_margin = 11.0 * u;
    for (idx, cr) in g.creatures.iter().enumerate() {
        if cr.hp <= 0.0 {
            continue;
        }
        let sx = (ox + cr.x * cs).round();
        let sy = (oy + cr.y * cs).round();
        if sx < view.x - creature_margin
            || sx > view.x + view.w + creature_margin
            || sy < view.y - creature_margin
            || sy > view.y + view.h + creature_margin
        {
            continue;
        }
        if cr.kind.is_person() {
            draw_person(c, g, cr, sx, sy, u, anim, idx);
        } else if matches!(cr.kind, CreatureKind::Sheep | CreatureKind::Wolf) {
            draw_animal(c, cr, sx, sy, u);
        } else {
            draw_species_creature(c, cr, sx, sy, u);
        }
    }

    // --- bandit camps and war bands ---
    draw_bandits(c, g, ox, oy, cs, view, anim);
    draw_armies(c, g, ox, oy, cs, view, anim);

    // --- boats: small sails colored by their kingdom ---
    for b in &g.boats {
        let bx = (ox + b.x * cs).round();
        let by = (oy + b.y * cs).round();
        let margin = cs * 2.5 + 8.0;
        if bx < view.x - margin
            || bx > view.x + view.w + margin
            || by < view.y - margin
            || by > view.y + view.h + margin
        {
            continue;
        }
        let s = (cs * 0.85).clamp(5.0, 14.0);
        let kcol = g
            .kingdoms
            .get(b.kingdom as usize)
            .map(|k| k.color)
            .unwrap_or(0xE8E0C8);
        c.rect(bx - s * 0.95, by - s * 0.05, s * 1.9, s * 0.55, 0x0B141A);
        c.rect(bx - s * 0.85, by, s * 1.7, s * 0.40, 0x6A4A2C);
        c.rect(bx - s * 0.55, by + s * 0.34, s * 1.1, s * 0.16, 0x3E2A18);
        c.rect(bx - s * 0.08, by - s * 1.05, s * 0.12, s * 1.05, 0x2A1D14);
        c.rect(bx + s * 0.04, by - s * 0.95, s * 0.72, s * 0.62, 0xF4E8D0);
        c.rect(bx - s * 0.62, by - s * 0.55, s * 0.58, s * 0.55, if b.kind == BoatKind::Trade { kcol } else { 0xE8DCC0 });
        c.rect(bx - s * 0.10, by - s * 1.45, s * 0.35, s * 0.26, kcol);
    }

    // --- pending bombs: blinking warning markers ---
    for b in &g.bombs {
        let bx = ox + b.x * cs;
        let by = oy + b.y * cs;
        if bx < view.x - 20.0
            || bx > view.x + view.w + 20.0
            || by < view.y - 20.0
            || by > view.y + view.h + 20.0
        {
            continue;
        }
        let blink = ((anim * 10.0).sin() * 0.5 + 0.5) as f32;
        let r = (0.35 + blink * 0.25) * cs;
        c.rect(bx - r, by - r, r * 2.0, r * 2.0, 0x2A0F0F);
        let r2 = r * 0.55;
        c.rect(bx - r2, by - r2, r2 * 2.0, r2 * 2.0, mix(0xFF5A3A, 0xFFE27A, blink));
    }

    // --- night shading over the whole map ---
    if night_alpha > 0 && g.show_night {
        c.rect_alpha(ox, oy, world_w() as f32 * cs, world_h() as f32 * cs, 0x0A1628, night_alpha);
    }

    // --- pinned creature highlight brackets ---
    if let Some(id) = pinned {
        if let Some(cr) = g.creature_by_id(id) {
            let sx = ox + cr.x * cs;
            let sy = oy + cr.y * cs;
            let half = 3.2 * u + 1.0;
            let pulse = ((anim * 4.0).sin() * 0.5 + 0.5) as f32;
            let col = mix(0xFFE08A, 0xFFFFFF, pulse * 0.5);
            let arm = (u * 1.3).max(3.0);
            let t = 2.0;
            let x0 = sx - half;
            let x1 = sx + half;
            let y0 = sy - half;
            let y1 = sy + half;
            let corners = [
                (x0, y0, 1.0, 1.0),
                (x1, y0, -1.0, 1.0),
                (x0, y1, 1.0, -1.0),
                (x1, y1, -1.0, -1.0),
            ];
            for (cx0, cy0, dx, dy) in corners {
                let hx = if dx > 0.0 { cx0 } else { cx0 - arm };
                let hy = if dy > 0.0 { cy0 } else { cy0 - t };
                c.rect(hx - 1.0, hy - 1.0, arm + 2.0, t + 2.0, 0x081014);
                c.rect(hx, hy, arm, t, col);
                let vx = if dx > 0.0 { cx0 } else { cx0 - t };
                let vy = if dy > 0.0 { cy0 } else { cy0 - arm };
                c.rect(vx - 1.0, vy - 1.0, t + 2.0, arm + 2.0, 0x081014);
                c.rect(vx, vy, t, arm, col);
            }
        }
    }

    // --- fires, lava glints and warm windows (emissive, drawn after dusk) ---
    for y in y0..y1 {
        let py = oy + y as f32 * cs;
        for x in x0..x1 {
            let i = y * world_w() + x;
            let px = ox + x as f32 * cs;
            let t = g.terrain[i];
            let st = g.structure[i];
            if g.fire[i] > 0 {
                let h1 = hash01(x as u32, y as u32, g.seed ^ 0xF13E);
                let flick = ((anim * 11.0 + h1 * 23.0) as i32).rem_euclid(3) as f32;
                sub_rect(c, px, py, cs, 0.20, 0.46, 0.80, 0.96, 0xD84A1A);
                sub_rect(c, px, py, cs, 0.30, 0.30 + flick * 0.04, 0.70, 0.84, 0xFF9A2E);
                sub_rect(c, px, py, cs, 0.42, 0.50 - flick * 0.03, 0.58, 0.82, 0xFFE77A);
                if flick < 2.0 {
                    sub_rect(c, px, py, cs, 0.52, 0.10 - flick * 0.03, 0.64, 0.36, 0xFFD45A);
                }
            }
            if t == Terrain::Lava {
                let pulse = ((anim * 5.0 + x as f32 * 0.6 + y as f32 * 1.1).sin() * 0.5 + 0.5) as f32;
                if pulse > 0.45 {
                    sub_rect(c, px, py, cs, 0.30, 0.30, 0.60, 0.60, 0xFFE27A);
                }
            }
            if night {
                if st == Structure::House {
                    c.rect_alpha(px, py, cs, cs, 0xFFB84A, 26);
                    let wx = px + (cs * 0.60).round();
                    let wy = py + (cs * 0.58).round();
                    c.rect(wx, wy, (cs * 0.20).max(1.0), (cs * 0.20).max(1.0), 0xFFDC86);
                } else if st == Structure::TownHall {
                    c.rect_alpha(px, py, cs, cs, 0xFFB84A, 34);
                    let wy = py + (cs * 0.58).round();
                    let ww = (cs * 0.20).max(1.0);
                    c.rect(px + (cs * 0.20).round(), wy, ww, ww, 0xFFDC86);
                    c.rect(px + (cs * 0.60).round(), wy, ww, ww, 0xFFDC86);
                } else if matches!(
                    st,
                    Structure::Bonfire
                        | Structure::Temple
                        | Structure::Market
                        | Structure::School
                        | Structure::Library
                        | Structure::Watchtower
                ) {
                    c.rect_alpha(px, py, cs, cs, 0xFFB84A, 24);
                }
            }
        }
    }

    // --- drifting map clouds ---
    draw_clouds(c, g, ox, oy, cs, view);

    // --- particles ---
    for p in &g.particles {
        let px = ox + p.x * cs;
        let py = oy + p.y * cs;
        if px < view.x - 8.0 || px > view.x + view.w + 8.0 || py < view.y - 8.0 || py > view.y + view.h + 8.0 {
            continue;
        }
        let w = (p.w * cs).max(1.0);
        let h = (p.h * cs).max(1.0);
        let a = ((p.life / p.max_life).clamp(0.0, 1.0) * 255.0) as u8;
        c.rect_alpha(px - w * 0.5, py - h * 0.5, w, h, p.color, a);
    }

    // --- lightning bolts ---
    for b in &g.bolts {
        let ratio = (b.life / b.max_life).clamp(0.0, 1.0);
        let glow_a = (150.0 * ratio) as u8;
        let thick_glow = (cs * 0.75).max(2.0);
        let thick_core = (cs * 0.34).max(1.2);
        for w in b.points.windows(2) {
            let x0 = ox + w[0].0 * cs;
            let y0 = oy + w[0].1 * cs;
            let x1 = ox + w[1].0 * cs;
            let y1 = oy + w[1].1 * cs;
            c.line_alpha(x0, y0, x1, y1, 0xFFD45A, thick_glow, glow_a);
        }
        for w in b.points.windows(2) {
            let x0 = ox + w[0].0 * cs;
            let y0 = oy + w[0].1 * cs;
            let x1 = ox + w[1].0 * cs;
            let y1 = oy + w[1].1 * cs;
            c.line_alpha(x0, y0, x1, y1, 0xFFFDF0, thick_core, 255);
        }
    }

    // --- weather overlay ---
    draw_weather(c, g, view, anim);

    // --- speech and thought bubbles above people ---
    draw_thoughts(c, g, ox, oy, cs, view, anim);

    // --- city name labels with simple collision avoidance ---
    draw_city_labels(c, g, ox, oy, cs, view);

    // --- floating event words ---
    let float_size = if cs >= 9.0 { 4.0 } else { 2.0 };
    for ft in &g.texts {
        let sx = ox + ft.x * cs;
        let sy = oy + ft.y * cs - cs * 1.4;
        if sy < view.y - cs || sy > view.y + view.h + cs * 2.0 {
            continue;
        }
        draw_text_center_shadow(c, &ft.text, sx, sy, float_size, ft.color, 0x0A1116);
    }

    // --- brush cursor ---
    if mouse_in_map {
        let ring_info = match selected {
            Some(tool) => Some((
                tool.effect_radius(brush) * cs,
                match tool.category() {
                    ToolCategory::Terrain => 0xFFF3DC,
                    ToolCategory::Life => 0xFFE08A,
                    ToolCategory::Nature => 0xFF9A6A,
                    ToolCategory::Chaos => 0xFF6A5A,
                    ToolCategory::Other => 0x8FD88A,
                },
            )),
            None if trait_brush => Some(((brush.clamp(1, 10) as f32 + 0.25) * cs, 0xF2C14E)),
            None => None,
        };
        if let (Some((rp, ring)), Some((mx, my))) = (ring_info, mouse) {
            let steps = (rp * 1.8).clamp(24.0, 220.0) as i32;
            for i in 0..steps {
                let a = i as f32 / steps as f32 * std::f32::consts::TAU;
                let x = mx + a.cos() * rp;
                let y = my + a.sin() * rp;
                c.rect(x - 2.0, y - 2.0, 4.0, 4.0, 0x081014);
            }
            for i in 0..steps {
                let a = i as f32 / steps as f32 * std::f32::consts::TAU;
                let x = mx + a.cos() * rp;
                let y = my + a.sin() * rp;
                c.rect(x - 1.0, y - 1.0, 2.0, 2.0, ring);
            }
            // center dot
            c.rect(mx - 2.5, my - 2.5, 5.0, 5.0, 0x081014);
            c.rect(mx - 1.5, my - 1.5, 3.0, 3.0, ring);
        }
    }

    // --- world edge frame ---
    c.frame(ox - 3.0, oy - 3.0, world_w() as f32 * cs + 6.0, world_h() as f32 * cs + 6.0, 0x0A141B, 3.0);
    c.frame(ox - 1.0, oy - 1.0, world_w() as f32 * cs + 2.0, world_h() as f32 * cs + 2.0, 0x354A5A, 1.0);

    c.reset_clip();
}

fn draw_trees(
    c: &mut Canvas,
    g: &Game,
    ox: f32,
    oy: f32,
    cs: f32,
    view: Rect,
    _season: usize,
    anim: f32,
) {
    let x0 = (((view.x - ox) / cs).floor() as i32 - 1).clamp(0, world_w() as i32) as usize;
    let x1 = (((view.x + view.w - ox) / cs).ceil() as i32 + 1).clamp(0, world_w() as i32) as usize;
    let y0 = (((view.y - oy) / cs).floor() as i32 - 1).clamp(0, world_h() as i32) as usize;
    let y1 = (((view.y + view.h - oy) / cs).ceil() as i32 + 1).clamp(0, world_h() as i32) as usize;
    for y in y0..y1 {
        let py = oy + y as f32 * cs;
        for x in x0..x1 {
            let i = y * world_w() + x;
            let code = g.trees[i];
            if code == 0 {
                continue;
            }
            let px = ox + x as f32 * cs;
            if px + cs < view.x || px > view.x + view.w || py + cs < view.y || py > view.y + view.h {
                continue;
            }
            let grow = g.tree_grow[i];
            draw_tree(c, g, x as u32, y as u32, px, py, cs, code, grow, anim);
        }
    }
}

fn draw_tree(
    c: &mut Canvas,
    g: &Game,
    xu: u32,
    yu: u32,
    px: f32,
    py: f32,
    cs: f32,
    code: u8,
    grow: u8,
    anim: f32,
) {
    let sp = code & 0x3F;
    let stage = code >> 6;
    let k = match stage {
        0 => 0.52,
        1 => 0.78,
        _ => 1.0,
    };
    let hv = hash01(xu, yu, g.seed ^ 0x7EE5);
    let shaking = stage == 2 && grow < 255;
    let sway = if shaking {
        // Fast side to side shake while a woodcutter chops this tree.
        ((anim * 28.0 + xu as f32 * 1.7 + yu as f32).sin() * cs * 0.13).round()
    } else if cs >= 7.0 {
        ((anim * 1.3 + hv * 6.28).sin() * cs * 0.03).round()
    } else {
        0.0
    };
    let tx0 = px + sway;
    let shade_v = 0.88 + hv * 0.18;
    let mut tp = |x0: f32, y0: f32, x1: f32, y1: f32, col: u32| {
        let cx0 = (0.5 + (x0 - 0.5) * k).clamp(0.02, 0.98);
        let cx1 = (0.5 + (x1 - 0.5) * k).clamp(0.02, 0.98);
        let ty0 = (1.0 - (1.0 - y0) * k).clamp(0.02, 0.98);
        let ty1 = (1.0 - (1.0 - y1) * k).clamp(0.02, 0.98);
        sub_rect(c, tx0, py, cs, cx0, ty0, cx1, ty1, col);
    };
    match sp {
        2 => {
            // pine
            tp(0.45, 0.72, 0.55, 0.96, 0x4A3020);
            tp(0.16, 0.58, 0.84, 0.80, shade(0x1E5A3C, shade_v));
            tp(0.26, 0.40, 0.74, 0.64, shade(0x246B47, shade_v));
            tp(0.36, 0.24, 0.64, 0.46, shade(0x2E7D52, shade_v));
            tp(0.44, 0.10, 0.56, 0.28, 0x3A9160);
            if hv > 0.58 {
                tp(0.44, 0.10, 0.56, 0.17, 0xE8F2F4);
            }
        }
        3 => {
            // jungle
            tp(0.45, 0.30, 0.55, 0.96, 0x4A3420);
            tp(0.10, 0.20, 0.90, 0.46, shade(0x1F6B3A, shade_v));
            tp(0.18, 0.10, 0.82, 0.34, shade(0x2B8445, shade_v));
            tp(0.30, 0.06, 0.70, 0.24, 0x45A355);
            tp(0.18, 0.44, 0.24, 0.74, 0x1B5A32);
            tp(0.74, 0.44, 0.80, 0.70, 0x1B5A32);
            if hv > 0.62 {
                tp(0.40, 0.27, 0.47, 0.34, 0xF2C14E);
            }
        }
        4 => {
            // swamp willow
            tp(0.45, 0.44, 0.55, 0.96, 0x3A3020);
            tp(0.20, 0.24, 0.80, 0.58, shade(0x475C36, shade_v));
            tp(0.28, 0.16, 0.72, 0.42, shade(0x5B7042, shade_v));
            tp(0.26, 0.56, 0.30, 0.86, 0x6B7A52);
            tp(0.52, 0.56, 0.56, 0.82, 0x5E6C4A);
            tp(0.72, 0.56, 0.76, 0.80, 0x6B7A52);
        }
        5 => {
            // maple
            tp(0.44, 0.46, 0.56, 0.96, 0x4A2E20);
            tp(0.18, 0.20, 0.82, 0.62, shade(0x9E3A22, shade_v));
            tp(0.24, 0.12, 0.72, 0.46, shade(0xC24A28, shade_v));
            tp(0.32, 0.18, 0.64, 0.40, 0xE87832);
            tp(0.12, 0.34, 0.32, 0.56, 0x8F301E);
            tp(0.68, 0.34, 0.88, 0.56, 0xA63E24);
        }
        6 => {
            // birch
            tp(0.44, 0.44, 0.56, 0.96, 0xE2E0D2);
            tp(0.44, 0.58, 0.50, 0.63, 0x3A3A36);
            tp(0.50, 0.74, 0.56, 0.79, 0x3A3A36);
            tp(0.20, 0.22, 0.80, 0.60, shade(0x86A84A, shade_v));
            tp(0.26, 0.14, 0.72, 0.44, shade(0xA8C45E, shade_v));
            tp(0.36, 0.20, 0.60, 0.34, 0xC8DC7A);
        }
        7 => {
            // lemon
            tp(0.44, 0.48, 0.56, 0.96, 0x5A4028);
            tp(0.18, 0.20, 0.82, 0.62, shade(0x3E8A3E, shade_v));
            tp(0.26, 0.12, 0.72, 0.44, shade(0x55A64A, shade_v));
            tp(0.36, 0.18, 0.60, 0.34, 0x7AC45E);
            tp(0.30, 0.36, 0.40, 0.46, 0xF2D84E);
            tp(0.60, 0.30, 0.70, 0.40, 0xF2D84E);
            tp(0.52, 0.50, 0.62, 0.60, 0xF2D84E);
        }
        8 => {
            // acacia
            tp(0.46, 0.52, 0.54, 0.96, 0x6A4A2A);
            tp(0.30, 0.48, 0.70, 0.54, 0x6A4A2A);
            tp(0.08, 0.32, 0.92, 0.52, shade(0x7A8A3A, shade_v));
            tp(0.16, 0.24, 0.84, 0.42, shade(0x97A64A, shade_v));
            tp(0.30, 0.20, 0.70, 0.34, 0xB8C25A);
        }
        9 => {
            // crystal
            tp(0.42, 0.62, 0.58, 0.96, 0x3E6B78);
            tp(0.34, 0.30, 0.66, 0.72, 0x5FC8D8);
            tp(0.40, 0.14, 0.60, 0.66, 0x7FE6F2);
            tp(0.44, 0.06, 0.56, 0.42, 0xD0FFFF);
            tp(0.22, 0.48, 0.36, 0.74, 0x4FB0C4);
            tp(0.64, 0.42, 0.78, 0.70, 0x4FB0C4);
        }
        10 => {
            // corrupted
            tp(0.45, 0.40, 0.55, 0.96, 0x3A2440);
            tp(0.18, 0.18, 0.82, 0.62, shade(0x5A2E6E, shade_v));
            tp(0.26, 0.12, 0.72, 0.44, shade(0x7A3E92, shade_v));
            tp(0.36, 0.22, 0.60, 0.36, 0xB06AE0);
            tp(0.28, 0.42, 0.36, 0.50, 0xE06AF2);
            tp(0.62, 0.34, 0.70, 0.42, 0xE06AF2);
        }
        11 => {
            // mushroom
            tp(0.42, 0.54, 0.58, 0.96, 0xD8CCB0);
            tp(0.16, 0.26, 0.84, 0.60, shade(0xC8402E, shade_v));
            tp(0.28, 0.16, 0.72, 0.34, 0xE05A42);
            tp(0.28, 0.34, 0.38, 0.44, 0xF4EBD8);
            tp(0.58, 0.30, 0.68, 0.40, 0xF4EBD8);
            tp(0.44, 0.44, 0.54, 0.54, 0xF4EBD8);
        }
        12 => {
            // candy
            tp(0.44, 0.48, 0.56, 0.96, 0xF0C0D0);
            tp(0.44, 0.64, 0.56, 0.70, 0xE87AB0);
            tp(0.18, 0.20, 0.82, 0.62, shade(0xE87AB0, shade_v));
            tp(0.26, 0.12, 0.72, 0.44, shade(0xF7A6C8, shade_v));
            tp(0.36, 0.18, 0.60, 0.34, 0xFFD0E0);
            tp(0.30, 0.36, 0.38, 0.44, 0x7AD8E0);
            tp(0.62, 0.32, 0.70, 0.40, 0x7AD8E0);
        }
        13 => {
            // celestial
            tp(0.44, 0.46, 0.56, 0.96, 0xD8C07A);
            tp(0.20, 0.18, 0.80, 0.60, shade(0xE8C25E, shade_v));
            tp(0.28, 0.10, 0.72, 0.44, shade(0xF2D87A, shade_v));
            tp(0.36, 0.18, 0.60, 0.34, 0xFFF2B0);
            tp(0.26, 0.40, 0.32, 0.46, 0xFFFFFF);
            tp(0.68, 0.30, 0.74, 0.36, 0xFFFFFF);
        }
        14 => {
            // palm
            tp(0.40, 0.42, 0.50, 0.96, 0x8A6A3A);
            tp(0.48, 0.42, 0.58, 0.96, 0x7A5A30);
            tp(0.08, 0.24, 0.94, 0.44, shade(0x2E8A4A, shade_v));
            tp(0.20, 0.34, 0.44, 0.56, 0x3FA05A);
            tp(0.56, 0.34, 0.80, 0.56, 0x3FA05A);
            tp(0.42, 0.14, 0.62, 0.36, 0x4CB86A);
        }
        15 => {
            // cactus
            tp(0.38, 0.24, 0.62, 0.96, shade(0x3E8A4E, shade_v));
            tp(0.14, 0.42, 0.38, 0.58, 0x4A9A58);
            tp(0.14, 0.42, 0.28, 0.78, 0x4A9A58);
            tp(0.62, 0.50, 0.86, 0.66, 0x4A9A58);
            tp(0.72, 0.50, 0.86, 0.82, 0x4A9A58);
            tp(0.46, 0.20, 0.54, 0.28, 0xF2D84E);
        }
        16 => {
            // baobab
            tp(0.36, 0.48, 0.64, 0.96, 0x7A5A3A);
            tp(0.16, 0.22, 0.84, 0.52, shade(0x5A8A3A, shade_v));
            tp(0.28, 0.12, 0.72, 0.36, shade(0x6FA046, shade_v));
        }
        17 => {
            // flower tree: yellow, orange, or magenta
            let variant = (hash01(xu, yu, g.seed ^ 0xF10E) * 3.0) as usize % 3;
            let (c1, c2, c3) = match variant {
                0 => (0xF2D24E, 0xFFE88A, 0xFFF4C2),
                1 => (0xF28A2E, 0xFFAE54, 0xFFD49A),
                _ => (0xE85A9A, 0xF27AB4, 0xFFD0E0),
            };
            tp(0.44, 0.56, 0.56, 0.96, 0x4A7A3A);
            tp(0.14, 0.22, 0.86, 0.58, shade(c1, shade_v));
            tp(0.24, 0.12, 0.76, 0.42, c2);
            tp(0.40, 0.22, 0.60, 0.40, c3);
            tp(0.20, 0.40, 0.34, 0.52, 0xF2C14E);
            tp(0.66, 0.36, 0.80, 0.48, 0xF2C14E);
        }
        18 => {
            // garlic tree
            tp(0.44, 0.54, 0.56, 0.96, 0x9A8A6A);
            tp(0.30, 0.26, 0.70, 0.66, shade(0xE4DCC4, shade_v));
            tp(0.36, 0.14, 0.64, 0.40, 0xF2EBD8);
            tp(0.44, 0.08, 0.56, 0.22, 0x9AA86A);
        }
        19 => {
            // rocklands moai tree
            tp(0.22, 0.16, 0.78, 0.86, shade(0x8A8478, shade_v));
            tp(0.30, 0.28, 0.42, 0.38, 0x2E2A28);
            tp(0.58, 0.28, 0.70, 0.38, 0x2E2A28);
            tp(0.44, 0.40, 0.56, 0.62, 0x6E685E);
            tp(0.34, 0.68, 0.66, 0.80, 0x6E685E);
        }
        20 => {
            // enchanted
            tp(0.44, 0.46, 0.56, 0.96, 0xA88AB8);
            tp(0.18, 0.20, 0.82, 0.60, shade(0xD88AC8, shade_v));
            tp(0.26, 0.12, 0.72, 0.44, shade(0xF0A6DC, shade_v));
            tp(0.36, 0.18, 0.60, 0.34, 0xFFD0F0);
            tp(0.28, 0.38, 0.36, 0.46, 0x9AF2D8);
            tp(0.64, 0.30, 0.72, 0.38, 0x9AF2D8);
        }
        21 => {
            // infernal
            tp(0.44, 0.40, 0.56, 0.96, 0x2A2224);
            tp(0.18, 0.18, 0.82, 0.60, shade(0x3A2E2E, shade_v));
            tp(0.28, 0.12, 0.72, 0.42, 0x4A3636);
            tp(0.44, 0.30, 0.50, 0.56, 0xFF7A2E);
            tp(0.58, 0.42, 0.66, 0.68, 0xF2C14E);
        }
        22 => {
            // dead tree
            tp(0.44, 0.34, 0.56, 0.96, 0x6E665E);
            tp(0.26, 0.44, 0.46, 0.52, 0x6E665E);
            tp(0.54, 0.38, 0.78, 0.46, 0x6E665E);
            tp(0.36, 0.22, 0.44, 0.48, 0x6E665E);
        }
        23 => {
            // clover tree
            tp(0.44, 0.46, 0.56, 0.96, 0x4A6A3A);
            tp(0.18, 0.22, 0.82, 0.62, shade(0x4A9A5A, shade_v));
            tp(0.26, 0.12, 0.72, 0.44, shade(0x62B872, shade_v));
            tp(0.38, 0.26, 0.48, 0.38, 0x8AE09A);
        }
        24 => {
            // paradox tree
            tp(0.42, 0.46, 0.58, 0.96, 0x5A4A6A);
            tp(0.14, 0.20, 0.86, 0.58, shade(0x7A5AA8, shade_v));
            tp(0.26, 0.12, 0.74, 0.38, shade(0xA67AD8, shade_v));
            tp(0.34, 0.26, 0.66, 0.32, 0xE0C8F2);
        }
        25 => {
            // singularity tree
            tp(0.42, 0.50, 0.58, 0.96, 0x3A3048);
            tp(0.20, 0.22, 0.80, 0.60, shade(0x4A3E6A, shade_v));
            tp(0.30, 0.14, 0.70, 0.42, shade(0x6A5A9A, shade_v));
            tp(0.42, 0.26, 0.58, 0.42, 0xC8A6FF);
        }
        26 => {
            // big celestial elder: taller and wider than the small one
            tp(0.40, 0.42, 0.60, 0.96, 0xD8C07A);
            tp(0.08, 0.36, 0.92, 0.56, shade(0xE8C25E, shade_v));
            tp(0.14, 0.22, 0.86, 0.44, shade(0xF2D87A, shade_v));
            tp(0.24, 0.10, 0.76, 0.32, 0xFFE89A);
            tp(0.38, 0.02, 0.62, 0.16, 0xFFF7C8);
            tp(0.12, 0.30, 0.20, 0.38, 0xFFFFFF);
            tp(0.80, 0.24, 0.88, 0.32, 0xFFFFFF);
            tp(0.22, 0.50, 0.30, 0.58, 0xFFFFFF);
            tp(0.70, 0.44, 0.78, 0.52, 0xFFFFFF);
        }
        _ => {
            // oak: 3 green variants on Grass
            let (c1, c2, c3, c4, c5) = if hv < 0.33 {
                (0x2F7A3A, 0x3F8F46, 0x6FBF5E, 0x2C6E38, 0x357F40)
            } else if hv < 0.66 {
                (0x3A7F42, 0x4C984E, 0x86C96E, 0x2F6B3C, 0x3B8A46)
            } else {
                (0x4A8A3A, 0x5EA64A, 0x9AD672, 0x3A7A30, 0x4A9440)
            };
            tp(0.44, 0.50, 0.56, 0.96, 0x5A3A20);
            tp(0.18, 0.22, 0.82, 0.62, shade(c1, shade_v));
            tp(0.24, 0.14, 0.72, 0.46, shade(c2, shade_v));
            tp(0.34, 0.20, 0.60, 0.36, c3);
            tp(0.12, 0.34, 0.32, 0.56, c4);
            tp(0.68, 0.32, 0.88, 0.56, c5);
        }
    }
}

fn draw_thoughts(c: &mut Canvas, g: &Game, ox: f32, oy: f32, cs: f32, view: Rect, anim: f32) {
    if cs < 5.0 || g.thoughts.is_empty() {
        return;
    }
    let mut taken: Vec<Rect> = Vec::new();
    for t in g.thoughts.iter() {
        if taken.len() >= 6 {
            break;
        }
        let Some(cr) = g.creature_by_id(t.id) else {
            continue;
        };
        if cr.hp <= 0.0 {
            continue;
        }
        let sx = (ox + cr.x * cs).round();
        let sy = (oy + cr.y * cs).round();
        let tw = text_width(t.text, 1.0);
        let bw = tw + 12.0;
        let bh = 15.0;
        let bx = (sx - bw * 0.5).round();
        let bob = ((t.ttl * 3.0 + anim * 2.0).sin() * 1.5).round();
        let by = (sy - cs * 1.9 - bh - 7.0).round() + bob;
        if bx < view.x + 2.0
            || bx + bw > view.x + view.w - 2.0
            || by < view.y + 2.0
            || by + bh > view.y + view.h - 2.0
        {
            continue;
        }
        let rect = Rect::new(bx, by, bw, bh + 5.0);
        if taken.iter().any(|r| {
            !(rect.x + rect.w <= r.x
                || rect.x >= r.x + r.w
                || rect.y + rect.h <= r.y
                || rect.y >= r.y + r.h)
        }) {
            continue;
        }
        taken.push(rect);
        // drop shadow, bubble, tail and text
        c.rect(bx + 2.0, by + 2.0, bw, bh, 0x0B141A);
        c.rect(bx, by, bw, bh, 0x2A333A);
        c.rect(bx + 1.0, by + 1.0, bw - 2.0, bh - 2.0, 0xF4EBD8);
        c.rect(sx - 3.0, by + bh - 1.0, 6.0, 2.0, 0xF4EBD8);
        c.rect(sx - 2.0, by + bh + 1.0, 4.0, 2.0, 0xF4EBD8);
        c.rect(sx - 1.0, by + bh + 3.0, 2.0, 2.0, 0xF4EBD8);
        draw_text(c, t.text, bx + 6.0, by + 4.0, 1.0, 0x1B2228);
    }
}

fn draw_clouds(c: &mut Canvas, g: &Game, ox: f32, oy: f32, cs: f32, view: Rect) {
    for cl in &g.clouds {
        let cx = ox + cl.x * cs;
        let cy = oy + (cl.y - cl.r * 0.3) * cs;
        let rpx = cl.r * cs;
        if cx + rpx * 1.6 < view.x
            || cx - rpx * 1.6 > view.x + view.w
            || cy + rpx * 0.8 < view.y
            || cy - rpx * 0.8 > view.y + view.h
        {
            continue;
        }
        let cols = crate::world::cloud_palette(cl.kind);
        let n = 11u32;
        for k in 0..n {
            let h1 = hash01(k, 17, cl.kind.tag() as u32);
            let h2 = hash01(k, 41, cl.kind.tag() as u32);
            let lx = cx + (h1 - 0.5) * rpx * 1.55;
            let ly = cy + (h2 - 0.5) * rpx * 0.30;
            let w = rpx * (0.45 + h1 * 0.32);
            let h = (rpx * (0.14 + h2 * 0.09)).max(cs * 0.8);
            let col = if k % 2 == 0 { cols[0] } else { cols[1] };
            c.rect_alpha(lx - w * 0.5, ly - h * 0.5, w, h, col, 205);
        }
        // A lighter top lobe makes the cloud look thicker.
        c.rect_alpha(cx - rpx * 0.42, cy - rpx * 0.22, rpx * 0.82, (rpx * 0.17).max(cs * 0.8), cols[0], 220);
    }
}

fn draw_weather(c: &mut Canvas, g: &Game, view: Rect, anim: f32) {
    match g.weather {
        Weather::Rain | Weather::Storm => {
            if g.weather == Weather::Storm {
                c.rect_alpha(view.x, view.y, view.w, view.h, 0x0A1628, 34);
            }
            let frame = (anim * 11.0) as u32;
            let n = if g.weather == Weather::Storm { 170 } else { 110 };
            for i in 0..n {
                let h1 = hash01(i as u32, frame, 0x7A11 ^ g.seed);
                let h2 = hash01(frame, i as u32, 0x55AA ^ g.seed);
                let sx = view.x + h1 * (view.w + 20.0) - 10.0;
                let sy = view.y + h2 * (view.h + 14.0) - 7.0;
                let len = if g.weather == Weather::Storm { 13.0 } else { 9.0 };
                c.line_alpha(sx, sy, sx - len * 0.32, sy + len, 0xA8D0F0, 1.2, 110);
            }
        }
        Weather::Snow => {
            let fr = anim * 1.6;
            for i in 0..150u32 {
                let h1 = hash01(i, 0x5A0E ^ g.seed, 31);
                let h2 = hash01(i, 0x5A0F ^ g.seed, 57);
                let sx = view.x + ((h1 * view.w + (anim * 8.0 + i as f32).sin() * 6.0) % view.w + view.w) % view.w;
                let sy = view.y + ((h2 * view.h + fr * (5.0 + (i % 5) as f32)) % view.h + view.h) % view.h;
                let sz = 1.6 + (i % 3) as f32 * 0.5;
                c.rect(sx, sy, sz, sz, 0xEFF6FA);
            }
        }
        Weather::Clear => {}
    }
}

fn draw_bandits(c: &mut Canvas, g: &Game, ox: f32, oy: f32, cs: f32, view: Rect, anim: f32) {
    for camp in &g.bandits {
        let sx = (ox + camp.x * cs).round();
        let sy = (oy + camp.y * cs).round();
        let margin = cs * 3.0 + 12.0;
        if sx < view.x - margin
            || sx > view.x + view.w + margin
            || sy < view.y - margin
            || sy > view.y + view.h + margin
        {
            continue;
        }
        let u = (cs * 0.42).clamp(1.5, 5.0);
        let tent = 0x9A5A38;
        let dark = 0x5A3520;
        // tent and campfire
        c.rect(sx - 3.6 * u, sy - 0.4 * u, 7.2 * u, 2.6 * u, 0x0B141A);
        c.rect(sx - 3.2 * u, sy - 0.2 * u, 6.4 * u, 2.2 * u, tent);
        c.rect(sx - 2.0 * u, sy - 1.8 * u, 4.0 * u, 1.6 * u, tent);
        c.rect(sx - 0.9 * u, sy - 3.0 * u, 1.8 * u, 1.2 * u, dark);
        c.rect(sx - 0.7 * u, sy + 0.6 * u, 1.4 * u, 1.4 * u, 0x1B1410);
        let flick = ((anim * 6.0 + camp.id as f32).sin() * 0.5 + 0.5) as f32;
        c.rect(sx + 3.8 * u, sy + 0.8 * u, 2.2 * u, 1.2 * u, 0x5A3A24);
        c.rect(sx + 4.1 * u, sy + (0.1 - flick * 0.6) * u, 1.6 * u, 1.6 * u, mix(0xFF7A2E, 0xFFE27A, flick));
        // bandit figures
        let shown = (camp.members / 3).clamp(1, 4);
        for j in 0..shown {
            let bx = sx - 6.0 * u + j as f32 * 1.9 * u;
            c.rect(bx - 0.2, sy - 2.6 * u, 1.6, 2.8 * u, 0x2A1E18);
            c.rect(bx, sy - 3.0 * u, 1.8, 1.4, 0xC85A3A);
        }
        let frac = (camp.hp / 26.0).clamp(0.05, 1.0);
        c.rect(sx - 2.6 * u, sy + 2.7 * u, 5.2 * u, 3.0, 0x0B141A);
        c.rect(sx - 2.6 * u + 1.0, sy + 2.7 * u + 1.0, (5.2 * u - 2.0) * frac, 1.6, 0xE05A4A);
    }
}

fn draw_armies(c: &mut Canvas, g: &Game, ox: f32, oy: f32, cs: f32, view: Rect, _anim: f32) {
    for a in &g.armies {
        let sx = (ox + a.x * cs).round();
        let sy = (oy + a.y * cs).round();
        let margin = cs * 4.0 + 18.0;
        if sx < view.x - margin
            || sx > view.x + view.w + margin
            || sy < view.y - margin
            || sy > view.y + view.h + margin
        {
            continue;
        }
        let kcol = g
            .kingdoms
            .get(a.kingdom as usize)
            .map(|k| k.color)
            .unwrap_or(0xFFE08A);
        let u = (cs * 0.42).clamp(1.6, 5.0);
        // banner
        c.rect(sx - 0.6, sy - 5.4 * u, 1.6, 5.2 * u, 0x0B141A);
        c.rect(sx - 0.2, sy - 5.2 * u, 1.0, 4.8 * u, 0x2A1D14);
        c.rect(sx + 0.8 * u, sy - 5.6 * u, 3.4 * u, 2.2 * u, mix(kcol, 0x000000, 0.45));
        c.rect(sx + 1.0 * u, sy - 5.4 * u, 3.0 * u, 1.8 * u, kcol);
        // Banner emblem marks each army.
        let ecol = mix(kcol, 0xFFFFFF, 0.72);
        let ex = sx + 1.9 * u;
        let ey = sy - 5.2 * u;
        match a.banner % 6 {
            0 => c.rect(ex, ey, 1.0 * u, 1.0 * u, ecol),
            1 => {
                c.rect(ex - 0.4 * u, ey + 0.3 * u, 1.6 * u, 0.4 * u, ecol);
                c.rect(ex + 0.2 * u, ey - 0.2 * u, 0.4 * u, 1.4 * u, ecol);
            }
            2 => {
                c.rect(ex - 0.3 * u, ey + 0.1 * u, 1.4 * u, 0.3 * u, ecol);
                c.rect(ex - 0.3 * u, ey + 0.8 * u, 1.4 * u, 0.3 * u, ecol);
            }
            3 => {
                c.rect(ex, ey + 0.2 * u, 0.9 * u, 0.9 * u, ecol);
                c.rect(ex + 0.25 * u, ey + 0.45 * u, 0.4 * u, 0.4 * u, kcol);
            }
            4 => {
                c.rect(ex - 0.2 * u, ey + 0.6 * u, 1.2 * u, 0.3 * u, ecol);
                c.rect(ex + 0.2 * u, ey, 0.4 * u, 1.6 * u, ecol);
            }
            _ => {
                c.rect(ex, ey, 0.5 * u, 0.5 * u, ecol);
                c.rect(ex + 0.8 * u, ey + 0.5 * u, 0.5 * u, 0.5 * u, ecol);
            }
        }
        // soldiers in small rows
        let shown = ((a.soldiers as usize + 3) / 4).clamp(3, 9);
        for j in 0..shown {
            let row = (j / 3) as f32;
            let col = (j % 3) as f32 - 1.0;
            let fx = sx + col * 2.0 * u + (row - 0.5) * u;
            let fy = sy + (row - 0.5) * 2.1 * u;
            c.rect(fx - 1.0, fy - 1.8 * u, 2.4, 3.0 * u, 0x0B141A);
            c.rect(fx, fy - 1.4 * u, 1.8, 2.2 * u, mix(kcol, 0x1A1A1A, 0.25));
            c.rect(fx, fy - 1.6 * u, 1.6, 1.2, 0xE8D0B0);
            c.rect(fx + 1.8, fy - 2.6 * u, 1.0, 2.6 * u, 0xD8D2C0);
        }
        let frac = (a.soldiers as f32 / 28.0).clamp(0.08, 1.0);
        let bw = 5.4 * u;
        c.rect(sx - bw * 0.5 - 1.0, sy + 3.2 * u, bw + 2.0, 3.4, 0x0B141A);
        c.rect(sx - bw * 0.5, sy + 3.2 * u + 1.0, bw * frac, 1.6, kcol);
    }
}

fn id_color(id: u16) -> u32 {
    const PAL: [u32; 12] = [
        0xE05A4A, 0x4BAE6A, 0x4A8FE0, 0xE0B03E, 0xA06AE0, 0x3EC8C0, 0xE07EB0, 0x8FC84A,
        0xE08A3E, 0x6A8AE8, 0xC85AE0, 0x4AC8A0,
    ];
    PAL[id as usize % PAL.len()]
}

fn layer_overlay(g: &Game, own: u16, selected_kingdom: Option<u16>) -> Option<u32> {
    match g.layer {
        Layer::None => None,
        Layer::Kingdom => {
            if own > 0 {
                Some(g.kingdoms.get(own as usize).map(|k| k.color)?)
            } else {
                None
            }
        }
        Layer::Culture => {
            if own > 0 {
                let k = g.kingdoms.get(own as usize)?;
                Some(id_color(k.culture))
            } else {
                None
            }
        }
        Layer::Religion => {
            if own > 0 {
                let k = g.kingdoms.get(own as usize)?;
                Some(id_color(k.religion))
            } else {
                None
            }
        }
        Layer::Language => {
            if own > 0 {
                let k = g.kingdoms.get(own as usize)?;
                Some(id_color(k.language))
            } else {
                None
            }
        }
        Layer::Clan => {
            if own > 0 {
                let k = g.kingdoms.get(own as usize)?;
                Some(id_color(k.clan))
            } else {
                None
            }
        }
        Layer::Relations => {
            let sk = selected_kingdom?;
            if own == 0 {
                return Some(0x6A7480);
            }
            if own == sk {
                return Some(g.kingdoms.get(own as usize).map(|k| k.color)?);
            }
            let war = g
                .wars
                .iter()
                .any(|w| (w.a == sk && w.b == own) || (w.b == sk && w.a == own));
            if war {
                return Some(0xE05A4A);
            }
            let ally = g
                .alliances
                .iter()
                .any(|a| a.alive && a.members.contains(&sk) && a.members.contains(&own));
            if ally {
                Some(0x4BAE6A)
            } else {
                Some(0x7C8894)
            }
        }
        Layer::Army => {
            if own > 0 && g.armies.iter().any(|a| a.kingdom == own) {
                Some(0xE05D5D)
            } else if own > 0 {
                Some(0x6A7480)
            } else {
                None
            }
        }
        Layer::Alliance => {
            if own == 0 {
                return None;
            }
            for (i, a) in g.alliances.iter().enumerate() {
                if a.alive && a.members.contains(&own) {
                    return Some(id_color(i as u16));
                }
            }
            Some(0x5A6470)
        }
        Layer::Village => {
            if own > 0 {
                Some(id_color(own))
            } else {
                None
            }
        }
        Layer::Family => {
            if own > 0 {
                let k = g.kingdoms.get(own as usize)?;
                Some(id_color(k.clan.wrapping_add(k.id)))
            } else {
                None
            }
        }
        Layer::Subspecies => {
            if own > 0 {
                let k = g.kingdoms.get(own as usize)?;
                Some(id_color(k.clan.wrapping_add(k.culture).wrapping_add(3)))
            } else {
                None
            }
        }
    }
}

fn draw_city_labels(c: &mut Canvas, g: &Game, ox: f32, oy: f32, cs: f32, view: Rect) {
    if !g.show_names {
        return;
    }
    // Capitals first, then larger cities. Skip a label if it collides with one already drawn.
    let ls = if cs >= 9.0 { 2.0 } else { 1.0 };
    let mut order: Vec<(usize, bool, u32)> = g
        .cities
        .iter()
        .enumerate()
        .filter(|(_, c)| c.alive)
        .map(|(i, c)| (i, c.capital, c.pop))
        .collect();
    order.sort_by(|a, b| b.1.cmp(&a.1).then(b.2.cmp(&a.2)));
    let mut taken: Vec<Rect> = Vec::new();
    for (i, _, _) in order {
        let city = &g.cities[i];
        let k = &g.kingdoms[city.kingdom as usize];
        let sx = (ox + (city.cx as f32 + 0.5) * cs).round();
        let sy = (oy + city.cy as f32 * cs).round() - (cs * 1.7).round() - 4.0 * ls;
        let tw = text_width(&city.name, ls);
        let stripe = (3.0 * ls).min(6.0);
        let pad_l = stripe + 4.0 * ls;
        let pad_r = 5.0 * ls;
        let bw = tw + pad_l + pad_r;
        let bh = 7.0 * ls + 4.0;
        let rect = Rect::new((sx - bw * 0.5).round(), sy.round(), bw, bh);
        if rect.x < view.x + 2.0
            || rect.x + rect.w > view.x + view.w - 2.0
            || rect.y < view.y + 2.0
            || rect.y + rect.h > view.y + view.h - 2.0
        {
            continue;
        }
        if taken.iter().any(|r| {
            !(rect.x + rect.w <= r.x || rect.x >= r.x + r.w || rect.y + rect.h <= r.y || rect.y >= r.y + r.h)
        }) {
            continue;
        }
        taken.push(rect);
        c.rect_alpha(rect.x, rect.y, rect.w, rect.h, 0x0B141A, 205);
        c.rect(rect.x, rect.y, stripe, rect.h, k.color);
        c.rect_alpha(rect.x, rect.y, rect.w, 1.0, k.color, 120);
        draw_text(
            c,
            &city.name,
            rect.x + pad_l,
            rect.y + 2.0 * ls,
            ls,
            if city.pop == 0 { 0xA8B3BA } else { 0xF4E8D0 },
        );
    }
}
