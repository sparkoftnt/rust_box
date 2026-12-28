use crate::canvas::{mix, shade, Canvas};

/// 16x16 pixel icon palettes and 12x12 sprites, drawn at 2x in the sidebar.
pub fn icon_color(ch: char) -> Option<u32> {
    Some(match ch {
        'k' => 0x182026,
        'w' => 0xF4F1E8,
        'g' => 0x8C99A6,
        'd' => 0x4A5763,
        'm' => 0xBBC5CE,
        'r' => 0xA8552B,
        'R' => 0xE8783A,
        'b' => 0x7C5233,
        'B' => 0x4B3020,
        'y' => 0xF2C14E,
        'Y' => 0xFFE88A,
        'o' => 0xE98932,
        'O' => 0xC85E22,
        'e' => 0x4D9B52,
        'E' => 0x7BC660,
        'G' => 0x2F6A40,
        'c' => 0x4FC3D9,
        'C' => 0x2C8FA8,
        'u' => 0x4A86D8,
        'U' => 0x86BDF5,
        'D' => 0x1E4E72,
        'f' => 0xF0C28A,
        'F' => 0xD99E66,
        'p' => 0x9C5BC9,
        'P' => 0x6D3A92,
        's' => 0xEAD595,
        'S' => 0xB9995B,
        't' => 0x3AAE9A,
        'h' => 0xD44B3E,
        'H' => 0x8F2E2A,
        _ => return None,
    })
}

pub const ICON_SIZE: usize = 12;

pub const ICONS: [[&str; ICON_SIZE]; 18] = [
    // 0 Raise land
    [
        ".....EE.....",
        "....EEEE....",
        "...EEEEEE...",
        "..EEEEEEEE..",
        ".EEEEEEEEEE.",
        "....EEEE....",
        "....EEEE....",
        "....EEEE....",
        ".bbbbbbbbbb.",
        ".bBBBBBBBBb.",
        "..bbbbbbbb..",
        "............",
    ],
    // 1 Lower land
    [
        "....RRRR....",
        "....RRRR....",
        "....RRRR....",
        "....RRRR....",
        ".RRRRRRRRRR.",
        "..RRRRRRRR..",
        "...RRRRRR...",
        "....RRRR....",
        ".cccccccccc.",
        ".cCCCCCCCCc.",
        "..cccccccc..",
        "............",
    ],
    // 2 Water
    [
        ".....cc.....",
        "....cccc....",
        "....cccc....",
        "...cCcccc...",
        "...cCcccc...",
        "..ccCccccc..",
        "..ccccccccc.",
        ".cccwwccCcc.",
        ".cccwwccCcc.",
        ".cccccccCcc.",
        "..ccccCCcc..",
        "...cccccc...",
    ],
    // 3 Sand
    [
        ".....yy.....",
        "....yyyy....",
        ".....yy.....",
        "............",
        ".........s..",
        "........sss.",
        "......ssssss",
        "...sssssssS.",
        ".sssssSSSSS.",
        ".ssSSSSSSSS.",
        "ssSSSSSSSSS.",
        "............",
    ],
    // 4 Forest
    [
        ".....EE.....",
        "...EEEEEE...",
        "..EEEEEEEE..",
        ".EEEEEEEEEE.",
        ".EEEEGGEEEE.",
        "EEEEGGGGEEEE",
        "EEEGGGGGGEEE",
        ".EEEEGGEEEE.",
        "..EEEEEEEE..",
        ".....bb.....",
        ".....bb.....",
        "....bbbb....",
    ],
    // 5 Mountain
    [
        ".....gg.....",
        "....gggg....",
        "...ggwwgg...",
        "..ggwwwwgg..",
        "..gggwwggg..",
        ".gggggggggg.",
        ".ggggggggdg.",
        "ggggggddgggg",
        "gggddddggddg",
        "gdddddggdddd",
        "dddddddddddd",
        "............",
    ],
    // 6 Human
    [
        "....ffff....",
        "...ffffff...",
        "...fkfkfk...",
        "...ffffff...",
        "....ffff....",
        "..uuuuuuuu..",
        ".uuuuuuuuuu.",
        ".uu.uuuu.uu.",
        "...uuuuuu...",
        "...uu..uu...",
        "...uu..uu...",
        "...kk..kk...",
    ],
    // 7 Elf
    [
        ".EE......EE.",
        ".EEEE..EEEE.",
        "..EEffffEE..",
        "..EffffffE..",
        "..EfkffkfE..",
        "..EffffffE..",
        "...EffffE...",
        "....EEEE....",
        "...EEEEEE...",
        "..EEEEEEEE..",
        "..EE.yy.EE..",
        "...EE..EE...",
    ],
    // 8 Dwarf
    [
        "...mmmmmm...",
        "..mmmmmmmm..",
        "..mmffffmm..",
        "..mffffffm..",
        "..mfkffkfm..",
        "..ffffffff..",
        ".wffffffffw.",
        ".wwffffffww.",
        "..wwffffww..",
        "..wwwwwwww..",
        "...wwwwww...",
        "....wwww....",
    ],
    // 9 Orc
    [
        "...GGGGGG...",
        "..GGGGGGGG..",
        "..GEEEEEEG..",
        "..GEkEEkEG..",
        "..GEEEEEEG..",
        "..GEwEEwEG..",
        "..GGEEEEGG..",
        "...GGGGGG...",
        "..hhhhhhhh..",
        ".hhhHhhHhhh.",
        ".hh.hhhh.hh.",
        "...HH..HH...",
    ],
    // 10 Sheep
    [
        "............",
        "...wwwwww...",
        "..wwwwwwww..",
        ".wwwwwwwwww.",
        ".wwggggggww.",
        ".wwgkggkgww.",
        ".wwggggggww.",
        ".wwwwwwwwww.",
        "..wwwwwwww..",
        "..ww....ww..",
        "...k....k...",
        "............",
    ],
    // 11 Wolf
    [
        "..g......g..",
        "..gg....gg..",
        "..gggggggg..",
        ".gggggggggg.",
        ".ggyyggyygg.",
        ".gggggggggg.",
        "..ggwwwwgg..",
        "..ggwkkwgg..",
        "...gwwwwg...",
        "...gggggg...",
        "....gggg....",
        "............",
    ],
    // 12 Lightning
    [
        "......YYY...",
        ".....YYY....",
        "....YYY.....",
        "...YYY......",
        "..YYYYYYY...",
        ".....YYY....",
        "....YYY.....",
        "...YYY......",
        "..YYYYYY....",
        "....YYY.....",
        "...YYY......",
        "..YYY.......",
    ],
    // 13 Rain
    [
        "....gggg....",
        "..ggwwwwgg..",
        ".gwwwwwwwwg.",
        "gwwwwwwwwwwg",
        "gwwwwwwwwwwg",
        ".gggggggggg.",
        "..c..c..c...",
        "..c..c..c...",
        "...c..c..c..",
        "...c..c..c..",
        "..c..c..c...",
        "............",
    ],
    // 14 Fire
    [
        ".....o......",
        "....oo......",
        "...ooyo.....",
        "...oyyo.....",
        "..ooyyoo....",
        "..oyywyo....",
        ".ooyywyyoo..",
        ".oyywyyyyyo.",
        ".oyyyyyyyyo.",
        "..oyyyyyyo..",
        "...oooooo...",
        "............",
    ],
    // 15 Meteor
    [
        ".oo.........",
        ".oyoo.......",
        "..oyoo......",
        "..ooyoo.....",
        "...ooyoo....",
        "....oogggg..",
        ".....ggGGgg.",
        "....ggGGGGgg",
        "....ggGGGGgg",
        "....gggGGgg.",
        ".....ggggg..",
        "......ggg...",
    ],
    // 16 Plague
    [
        ".p..pppp..p.",
        "..pppppppp..",
        ".pEEEEEEEEp.",
        ".pEkEEEEkEp.",
        ".pEkEEEEkEp.",
        ".pEEEEEEEEp.",
        "..pEEEEEEp..",
        "...E.EE.E...",
        "...E.EE.E...",
        "....E..E....",
        "............",
        "............",
    ],
    // 17 Bless
    [
        ".....yy.....",
        "....yYYy....",
        "..y.yYYy.y..",
        "..yyYYYYyy..",
        "...YYYYYY...",
        ".yYYwwwwYYy.",
        ".yYYwwwwYYy.",
        "...YYYYYY...",
        "..yyYYYYyy..",
        "..y.yYYy.y..",
        "....yYYy....",
        ".....yy.....",
    ],
];

/// Draw icon `id` with top-left at logical (x, y), each sprite pixel = `scale` px.
/// Consecutive pixels of the same colour are batched into one rectangle.
pub fn draw_icon(c: &mut Canvas, id: usize, x: f32, y: f32, scale: f32) {
    if id >= ICONS.len() {
        draw_power_icon(c, id, x, y, scale);
        return;
    }
    let sprite = &ICONS[id];
    for (row, line) in sprite.iter().enumerate() {
        let chars: Vec<char> = line.chars().collect();
        let mut col = 0usize;
        while col < ICON_SIZE {
            let ch = chars.get(col).copied().unwrap_or('.');
            if ch == '.' {
                col += 1;
                continue;
            }
            let start = col;
            while col < ICON_SIZE && chars.get(col).copied().unwrap_or('.') == ch {
                col += 1;
            }
            if let Some(color) = icon_color(ch) {
                c.rect(
                    x + start as f32 * scale,
                    y + row as f32 * scale,
                    (col - start) as f32 * scale,
                    scale,
                    color,
                );
            }
        }
    }
}

/// Procedural 12x12 icons for the powers added beyond the original sprites.
fn draw_power_icon(c: &mut Canvas, id: usize, x: f32, y: f32, s: f32) {
    let mut r = |dx: f32, dy: f32, w: f32, h: f32, color: u32| {
        c.rect(x + dx * s, y + dy * s, w * s, h * s, color);
    };
    match id {
        // --- terrain swatches ---
        18 => {
            r(0.0, 0.0, 12.0, 12.0, 0x12344F);
            r(1.0, 3.0, 4.0, 1.0, 0x2F6B8E);
            r(6.0, 6.0, 5.0, 1.0, 0x2F6B8E);
            r(2.0, 9.0, 4.0, 1.0, 0x1A4F70);
        }
        19 => {
            r(0.0, 0.0, 12.0, 12.0, 0x6DA851);
            r(1.0, 2.0, 2.0, 1.0, 0x9CCB63);
            r(6.0, 5.0, 2.0, 1.0, 0x4E8A3E);
            r(3.0, 8.0, 2.0, 1.0, 0x9CCB63);
            r(8.0, 9.0, 2.0, 1.0, 0x4E8A3E);
        }
        20 => {
            r(0.0, 0.0, 12.0, 12.0, 0xE8EEF0);
            r(1.0, 8.0, 10.0, 2.0, 0xC3D2DD);
            r(3.0, 3.0, 2.0, 1.0, 0xFFFFFF);
        }
        21 => {
            r(0.0, 0.0, 12.0, 12.0, 0xD8471C);
            r(2.0, 2.0, 3.0, 2.0, 0xFFB23E);
            r(7.0, 4.0, 3.0, 2.0, 0xFFE27A);
            r(3.0, 7.0, 4.0, 2.0, 0xFF9A2E);
        }
        22 => {
            r(0.0, 0.0, 12.0, 12.0, 0x6DA851);
            r(0.0, 4.5, 12.0, 3.0, 0xC9B081);
            r(4.5, 0.0, 3.0, 12.0, 0xC9B081);
            r(4.5, 4.5, 3.0, 3.0, 0xE0CB9C);
        }
        23 => {
            r(0.0, 0.0, 12.0, 12.0, 0x2F7A43);
            r(1.0, 1.0, 5.0, 4.0, 0x1F4F2E);
            r(6.0, 5.0, 5.0, 4.0, 0x1F4F2E);
            r(2.0, 2.0, 2.0, 1.0, 0x5FAE54);
            r(7.0, 6.0, 2.0, 1.0, 0x5FAE54);
        }
        24 => {
            r(0.0, 0.0, 12.0, 12.0, 0xC2A650);
            r(5.0, 6.0, 2.0, 5.0, 0x6B4A2A);
            r(2.0, 2.0, 8.0, 4.0, 0x6F8F3A);
            r(3.0, 1.0, 6.0, 1.0, 0x8FA64C);
        }
        25 => {
            r(0.0, 0.0, 12.0, 12.0, 0x4E6B4A);
            r(2.0, 5.0, 8.0, 5.0, 0x2E4B44);
            r(3.0, 6.0, 4.0, 1.0, 0x6FA08A);
            r(8.0, 2.0, 1.0, 4.0, 0x8FA64C);
        }
        26 => {
            r(0.0, 0.0, 12.0, 12.0, 0x5B3F6E);
            r(2.0, 2.0, 8.0, 8.0, 0x3A2350);
            r(5.0, 2.0, 2.0, 8.0, 0xB687F5);
            r(3.0, 5.0, 6.0, 2.0, 0xB687F5);
        }
        27 => {
            r(0.0, 0.0, 12.0, 12.0, 0x5DA6A2);
            r(5.0, 1.0, 2.0, 10.0, 0xFFE88A);
            r(1.0, 5.0, 10.0, 2.0, 0xFFE88A);
            r(4.0, 4.0, 4.0, 4.0, 0xE08AF0);
            r(5.0, 5.0, 2.0, 2.0, 0xFFFFFF);
        }
        28 => {
            r(0.0, 0.0, 12.0, 12.0, 0x7A2E24);
            r(1.0, 2.0, 4.0, 2.0, 0xFF6A3A);
            r(6.0, 5.0, 5.0, 2.0, 0xFFB23E);
            r(2.0, 8.0, 4.0, 2.0, 0xFF6A3A);
        }
        29 => {
            r(0.0, 0.0, 12.0, 12.0, 0x7FC8D8);
            r(4.0, 1.0, 4.0, 10.0, 0xE8FBFF);
            r(2.0, 4.0, 8.0, 4.0, 0xE8FBFF);
            r(5.0, 3.0, 2.0, 6.0, 0xFFFFFF);
        }
        // --- nature ---
        30 => {
            r(0.0, 0.0, 12.0, 12.0, 0x6B6468);
            r(2.0, 2.0, 2.0, 3.0, 0x1E1B1A);
            r(4.0, 5.0, 2.0, 2.0, 0x1E1B1A);
            r(6.0, 7.0, 2.0, 3.0, 0x1E1B1A);
            r(7.0, 2.0, 3.0, 2.0, 0x8C8780);
        }
        31 => {
            r(2.0, 1.0, 8.0, 2.0, 0xC7D0D8);
            r(3.0, 3.0, 6.0, 2.0, 0xA9B8C4);
            r(4.0, 5.0, 4.0, 2.0, 0xC7D0D8);
            r(5.0, 7.0, 2.0, 4.0, 0xA9B8C4);
        }
        32 => {
            r(1.0, 10.0, 10.0, 2.0, 0x3A2E2A);
            r(2.0, 5.0, 8.0, 5.0, 0x6B4A3A);
            r(4.0, 2.0, 4.0, 4.0, 0x8A5A32);
            r(4.0, 1.0, 4.0, 2.0, 0xFF7A2E);
            r(5.0, 0.0, 2.0, 2.0, 0xFFE27A);
        }
        33 => {
            r(2.0, 1.0, 8.0, 4.0, 0x6FB84A);
            r(3.0, 5.0, 1.0, 2.0, 0x9BE06A);
            r(5.0, 6.0, 1.0, 3.0, 0x6FB84A);
            r(7.0, 5.0, 1.0, 2.0, 0x9BE06A);
            r(8.0, 8.0, 1.0, 2.0, 0x6FB84A);
        }
        34 => {
            r(2.0, 1.0, 4.0, 4.0, 0xFFE27A);
            r(3.0, 0.0, 2.0, 1.0, 0xFFB23E);
            r(3.0, 5.0, 2.0, 1.0, 0xFF9A2E);
            r(5.0, 6.0, 2.0, 2.0, 0xFFB23E);
            r(7.0, 8.0, 2.0, 2.0, 0xFF7A2E);
            r(9.0, 10.0, 2.0, 2.0, 0xFFB23E);
        }
        35 => {
            r(2.0, 10.0, 8.0, 2.0, 0x4FC3D9);
            r(5.0, 6.0, 2.0, 4.0, 0x86D7EE);
            r(4.0, 3.0, 4.0, 3.0, 0x86D7EE);
            r(3.0, 1.0, 2.0, 2.0, 0xC7F0FF);
            r(7.0, 1.0, 2.0, 2.0, 0xC7F0FF);
        }
        36 => {
            r(2.0, 10.0, 8.0, 2.0, 0x8A2E1A);
            r(5.0, 6.0, 2.0, 4.0, 0xFF7A2E);
            r(4.0, 3.0, 4.0, 3.0, 0xFFB23E);
            r(3.0, 1.0, 2.0, 2.0, 0xFFE27A);
            r(7.0, 1.0, 2.0, 2.0, 0xFFE27A);
        }
        37 => {
            r(1.0, 2.0, 10.0, 3.0, 0x9AA2AC);
            r(3.0, 1.0, 6.0, 2.0, 0xC7D0D8);
            r(2.0, 6.0, 1.0, 2.0, 0x74D2E6);
            r(5.0, 7.0, 1.0, 2.0, 0x74D2E6);
            r(8.0, 6.0, 1.0, 2.0, 0x74D2E6);
        }
        38 => {
            r(1.0, 2.0, 10.0, 3.0, 0x4A5560);
            r(3.0, 1.0, 6.0, 2.0, 0x6B7480);
            r(6.0, 5.0, 2.0, 2.0, 0xFFE27A);
            r(5.0, 7.0, 2.0, 2.0, 0xFFE27A);
            r(7.0, 9.0, 2.0, 2.0, 0xFFE27A);
        }
        39 => {
            r(1.0, 2.0, 10.0, 3.0, 0xB0301E);
            r(3.0, 1.0, 6.0, 2.0, 0xFF6A3A);
            r(2.0, 6.0, 2.0, 2.0, 0xFF9A2E);
            r(5.0, 7.0, 2.0, 2.0, 0xFFE27A);
            r(8.0, 6.0, 2.0, 2.0, 0xFF9A2E);
        }
        40 => {
            r(1.0, 2.0, 10.0, 3.0, 0x3F7A3A);
            r(3.0, 1.0, 6.0, 2.0, 0x9BE06A);
            r(2.0, 6.0, 2.0, 2.0, 0xC6F07A);
            r(5.0, 7.0, 2.0, 2.0, 0x9BE06A);
            r(8.0, 6.0, 2.0, 2.0, 0xC6F07A);
        }
        41 => {
            r(1.0, 2.0, 10.0, 3.0, 0x8A3A1A);
            r(3.0, 1.0, 6.0, 2.0, 0xFF9A2E);
            r(2.0, 6.0, 2.0, 2.0, 0xFFB23E);
            r(5.0, 7.0, 2.0, 2.0, 0xFF7A2E);
            r(8.0, 6.0, 2.0, 2.0, 0xFFB23E);
        }
        42 => {
            r(1.0, 2.0, 10.0, 3.0, 0xC7D0D8);
            r(3.0, 1.0, 6.0, 2.0, 0xFFFFFF);
            r(2.0, 6.0, 2.0, 2.0, 0xFFFFFF);
            r(5.0, 7.0, 2.0, 2.0, 0xE8EEF0);
            r(8.0, 6.0, 2.0, 2.0, 0xFFFFFF);
        }
        43 => {
            r(1.0, 2.0, 10.0, 3.0, 0x8C5BC9);
            r(3.0, 1.0, 6.0, 2.0, 0xE08AF0);
            r(2.0, 6.0, 2.0, 2.0, 0xFFE88A);
            r(5.0, 6.0, 2.0, 2.0, 0x74D2E6);
            r(8.0, 7.0, 2.0, 2.0, 0xFFE88A);
        }
        44 => {
            r(1.0, 2.0, 10.0, 3.0, 0x3A3638);
            r(3.0, 1.0, 6.0, 2.0, 0x6B6468);
            r(2.0, 6.0, 2.0, 2.0, 0x9AA2AC);
            r(5.0, 7.0, 2.0, 2.0, 0x6B6468);
            r(8.0, 6.0, 2.0, 2.0, 0x9AA2AC);
        }
        45 => {
            r(1.0, 2.0, 10.0, 3.0, 0xB0301E);
            r(3.0, 1.0, 6.0, 2.0, 0xFF5A5A);
            r(2.0, 6.0, 3.0, 2.0, 0xFF9A6A);
            r(7.0, 6.0, 3.0, 2.0, 0xFF9A6A);
            r(3.0, 8.0, 2.0, 1.0, 0xFF5A5A);
            r(7.0, 8.0, 2.0, 1.0, 0xFF5A5A);
        }
        46 => {
            r(2.0, 9.0, 8.0, 3.0, 0x7B5B39);
            r(5.0, 4.0, 2.0, 5.0, 0x4D9B52);
            r(2.0, 3.0, 3.0, 2.0, 0x7BC660);
            r(7.0, 2.0, 3.0, 2.0, 0x9BD46B);
            r(5.0, 2.0, 2.0, 2.0, 0x7BC660);
        }
        // --- bombs ---
        47 | 48 => {
            r(1.0, 3.0, 10.0, 7.0, 0xC0392B);
            r(1.0, 5.0, 10.0, 2.0, 0xF4E8D0);
            r(5.0, 1.0, 2.0, 2.0, 0x8A5A32);
            r(6.0, 0.0, 2.0, 1.0, 0xFFE27A);
            if id == 48 {
                r(8.0, 8.0, 4.0, 4.0, 0xFFE27A);
                r(9.0, 9.0, 2.0, 2.0, 0x2A1C16);
            }
        }
        49 => {
            r(3.0, 4.0, 6.0, 6.0, 0x4E6B3A);
            r(4.0, 5.0, 2.0, 2.0, 0x7A9B4E);
            r(5.0, 2.0, 2.0, 2.0, 0x8C99A6);
            r(7.0, 3.0, 3.0, 1.0, 0xC7D0D8);
        }
        50 => {
            r(2.0, 4.0, 8.0, 7.0, 0x1E2226);
            r(4.0, 5.0, 2.0, 2.0, 0x4A5560);
            r(6.0, 2.0, 2.0, 2.0, 0x8A5A32);
            r(8.0, 1.0, 2.0, 2.0, 0xFFE27A);
        }
        51 => {
            r(2.0, 5.0, 8.0, 6.0, 0x8A3A1A);
            r(4.0, 3.0, 4.0, 3.0, 0xFF7A2E);
            r(5.0, 1.0, 2.0, 2.0, 0xFFE27A);
            r(6.0, 7.0, 2.0, 2.0, 0xFFB23E);
        }
        52 => {
            r(2.0, 4.0, 8.0, 7.0, 0x3A4048);
            r(5.0, 5.0, 2.0, 2.0, 0xFFE27A);
            r(8.0, 2.0, 2.0, 2.0, 0x8A5A32);
            r(3.0, 8.0, 2.0, 2.0, 0xFFB23E);
        }
        53 => {
            r(2.0, 4.0, 8.0, 7.0, 0x3A2350);
            r(4.0, 5.0, 4.0, 2.0, 0xB687F5);
            r(5.0, 7.0, 2.0, 2.0, 0x74D2E6);
            r(8.0, 2.0, 2.0, 2.0, 0xE08AF0);
        }
        54 => {
            r(1.0, 3.0, 10.0, 8.0, 0xD8471C);
            r(3.0, 4.0, 2.0, 6.0, 0xFFE27A);
            r(7.0, 4.0, 2.0, 6.0, 0xFFE27A);
            r(5.0, 1.0, 2.0, 2.0, 0x2A1C16);
        }
        55 => {
            r(2.0, 8.0, 8.0, 3.0, 0x6B4A2A);
            r(3.0, 7.0, 6.0, 1.0, 0xA06A3A);
            r(5.0, 5.0, 2.0, 2.0, 0xFF5A3A);
            r(3.0, 9.0, 1.0, 1.0, 0xC7D0D8);
            r(8.0, 9.0, 1.0, 1.0, 0xC7D0D8);
        }
        56 => {
            r(5.0, 1.0, 2.0, 2.0, 0x86D7EE);
            r(3.0, 3.0, 6.0, 3.0, 0x4FC3D9);
            r(2.0, 6.0, 8.0, 5.0, 0x2E89A3);
            r(4.0, 7.0, 2.0, 2.0, 0x86D7EE);
            r(7.0, 6.0, 2.0, 2.0, 0x8A5A32);
        }
        57 => {
            r(5.0, 5.0, 2.0, 2.0, 0xFFFFFF);
            r(5.0, 0.0, 2.0, 3.0, 0xFFE27A);
            r(5.0, 9.0, 2.0, 3.0, 0xFF6A5A);
            r(0.0, 5.0, 3.0, 2.0, 0x74D2E6);
            r(9.0, 5.0, 3.0, 2.0, 0xE08AF0);
            r(1.0, 1.0, 2.0, 2.0, 0x8FE08F);
            r(9.0, 9.0, 2.0, 2.0, 0xFFE27A);
            r(9.0, 1.0, 2.0, 2.0, 0xFF9A2E);
            r(1.0, 9.0, 2.0, 2.0, 0x8FE08F);
        }
        58 => {
            r(1.0, 7.0, 3.0, 2.0, 0xB07A45);
            r(3.0, 5.0, 3.0, 2.0, 0xB07A45);
            r(5.0, 7.0, 3.0, 2.0, 0xB07A45);
            r(8.0, 5.0, 2.0, 2.0, 0x8A5A32);
            r(9.0, 2.0, 2.0, 2.0, 0xFFE27A);
            r(10.0, 1.0, 1.0, 1.0, 0xFF7A2E);
        }
        59 => {
            r(3.0, 2.0, 6.0, 2.0, 0x2A2E33);
            r(2.0, 4.0, 8.0, 6.0, 0x1E2226);
            r(3.0, 9.0, 6.0, 1.0, 0x2A2E33);
            r(4.0, 5.0, 1.0, 1.0, 0x8C8780);
            r(7.0, 5.0, 1.0, 1.0, 0x8C8780);
            r(5.0, 7.0, 1.0, 1.0, 0x8C8780);
        }
        60 => {
            r(5.0, 5.0, 2.0, 2.0, 0xFFFFFF);
            r(5.0, 1.0, 2.0, 3.0, 0xE8EEF0);
            r(5.0, 8.0, 2.0, 3.0, 0xE8EEF0);
            r(1.0, 5.0, 3.0, 2.0, 0xE8EEF0);
            r(8.0, 5.0, 3.0, 2.0, 0xE8EEF0);
            r(4.0, 2.0, 4.0, 1.0, 0xC7D0D8);
            r(4.0, 9.0, 4.0, 1.0, 0xC7D0D8);
        }
        61 => {
            r(2.0, 2.0, 3.0, 7.0, 0xC0392B);
            r(7.0, 2.0, 3.0, 7.0, 0x3A6FB0);
            r(2.0, 8.0, 8.0, 2.0, 0x9AA2AC);
            r(1.0, 3.0, 4.0, 2.0, 0xDDE5EA);
            r(7.0, 3.0, 4.0, 2.0, 0xDDE5EA);
        }
        62 => {
            r(3.0, 3.0, 6.0, 4.0, 0x9AA2AC);
            r(2.0, 6.0, 8.0, 4.0, 0x6B7480);
            r(4.0, 5.0, 1.0, 1.0, 0x1E2226);
            r(7.0, 5.0, 1.0, 1.0, 0x1E2226);
            r(4.0, 8.0, 4.0, 1.0, 0xC7D0D8);
        }
        63 => {
            r(3.0, 3.0, 6.0, 4.0, 0xE67EB5);
            r(2.0, 6.0, 8.0, 4.0, 0xC2558F);
            r(5.0, 2.0, 3.0, 2.0, 0xF2A6CC);
            r(4.0, 5.0, 2.0, 2.0, 0x8A2E5E);
            r(8.0, 7.0, 2.0, 2.0, 0xF2A6CC);
        }
        64 => {
            r(3.0, 2.0, 6.0, 2.0, 0x8CD06A);
            r(2.0, 4.0, 8.0, 6.0, 0x5FA85A);
            r(4.0, 5.0, 2.0, 2.0, 0xB687F5);
            r(7.0, 5.0, 2.0, 2.0, 0xB687F5);
            r(4.0, 8.0, 4.0, 1.0, 0x1E2A1A);
        }
        65 => {
            r(4.0, 2.0, 4.0, 2.0, 0xE08AF0);
            r(2.0, 4.0, 2.0, 4.0, 0xB687F5);
            r(8.0, 4.0, 2.0, 4.0, 0xB687F5);
            r(4.0, 8.0, 4.0, 2.0, 0x8C5BC9);
            r(4.0, 5.0, 2.0, 2.0, 0xFFE88A);
            r(7.0, 5.0, 2.0, 2.0, 0xFFE88A);
        }
        66 => {
            r(3.0, 2.0, 6.0, 6.0, 0x3B2358);
            r(2.0, 4.0, 8.0, 4.0, 0x5B3F6E);
            r(4.0, 4.0, 2.0, 2.0, 0x9C5BC9);
            r(7.0, 4.0, 2.0, 2.0, 0x9C5BC9);
            r(5.0, 7.0, 2.0, 2.0, 0x9C5BC9);
            r(4.0, 9.0, 2.0, 1.0, 0x9C5BC9);
            r(7.0, 9.0, 2.0, 1.0, 0x9C5BC9);
        }
        67 => {
            r(5.0, 1.0, 2.0, 10.0, 0xFFF3C4);
            r(1.0, 5.0, 10.0, 2.0, 0xFFF3C4);
            r(3.0, 3.0, 6.0, 6.0, 0xFFE88A);
            r(5.0, 5.0, 2.0, 2.0, 0xFFFFFF);
        }
        68 => {
            r(1.0, 1.0, 10.0, 3.0, 0x8A2E2E);
            r(3.0, 0.0, 6.0, 2.0, 0xE05D5D);
            r(2.0, 5.0, 2.0, 2.0, 0xE05D5D);
            r(5.0, 6.0, 2.0, 2.0, 0xB03A3A);
            r(8.0, 5.0, 2.0, 2.0, 0xE05D5D);
        }
        69 => {
            r(2.0, 2.0, 3.0, 3.0, 0x74D2E6);
            r(1.0, 5.0, 5.0, 5.0, 0x4FC3D9);
            r(7.0, 5.0, 3.0, 3.0, 0xE08AF0);
            r(6.0, 8.0, 5.0, 3.0, 0xB687F5);
        }
        70 => {
            r(3.0, 2.0, 6.0, 2.0, 0x74D2E6);
            r(2.0, 4.0, 2.0, 4.0, 0x74D2E6);
            r(8.0, 4.0, 2.0, 4.0, 0x74D2E6);
            r(3.0, 8.0, 6.0, 2.0, 0x74D2E6);
            r(5.0, 5.0, 2.0, 2.0, 0xFFFFFF);
        }
        71 => {
            r(3.0, 1.0, 6.0, 2.0, 0xF2C14E);
            r(2.0, 3.0, 8.0, 6.0, 0xFFE88A);
            r(3.0, 9.0, 6.0, 2.0, 0xF2C14E);
            r(4.0, 5.0, 1.0, 2.0, 0x8A5A32);
            r(7.0, 5.0, 1.0, 2.0, 0x8A5A32);
            r(5.0, 4.0, 2.0, 4.0, 0x8A5A32);
        }
        72 => {
            r(5.0, 5.0, 2.0, 6.0, 0x4D9B52);
            r(3.0, 3.0, 6.0, 4.0, 0x7BC660);
            r(2.0, 6.0, 3.0, 2.0, 0x4D9B52);
            r(7.0, 6.0, 3.0, 2.0, 0x4D9B52);
            r(4.0, 4.0, 1.0, 2.0, 0x1E2A1A);
            r(7.0, 4.0, 1.0, 2.0, 0x1E2A1A);
        }
        73 => {
            r(0.0, 0.0, 0.0, 0.0, 0);
            r(4.0, 1.0, 4.0, 2.0, 0xB5583C);
            r(2.0, 3.0, 8.0, 4.0, 0xEAD9B5);
            r(4.0, 4.0, 2.0, 2.0, 0x2A3036);
            r(7.0, 4.0, 2.0, 2.0, 0x2A3036);
            r(3.0, 7.0, 2.0, 3.0, 0x2B3036);
            r(7.0, 7.0, 2.0, 3.0, 0x2B3036);
            r(1.0, 5.0, 2.0, 3.0, 0xCBB58B);
            r(9.0, 5.0, 2.0, 3.0, 0xCBB58B);
        }
        // --- other ---
        74 => {
            r(2.0, 4.0, 6.0, 3.0, 0xFFFFFF);
            r(4.0, 2.0, 4.0, 3.0, 0xF4F1E6);
            r(1.0, 5.0, 2.0, 2.0, 0xC7D0D8);
            r(7.0, 3.0, 2.0, 1.0, 0xF2C14E);
            r(8.0, 6.0, 4.0, 1.0, 0x6FA85A);
            r(10.0, 4.0, 1.0, 2.0, 0x6FA85A);
            r(11.0, 3.0, 1.0, 1.0, 0x8FD88A);
        }
        75 => {
            r(2.0, 1.0, 2.0, 9.0, 0xC7D0D8);
            r(8.0, 1.0, 2.0, 9.0, 0xC7D0D8);
            r(2.0, 8.0, 2.0, 2.0, 0x8A5A32);
            r(8.0, 8.0, 2.0, 2.0, 0x8A5A32);
            r(4.0, 3.0, 2.0, 2.0, 0xFF5A5A);
            r(6.0, 3.0, 2.0, 2.0, 0xFF5A5A);
        }
        76 => {
            r(3.0, 2.0, 6.0, 1.0, 0xF2C14E);
            r(2.0, 3.0, 2.0, 4.0, 0xF2C14E);
            r(8.0, 3.0, 2.0, 4.0, 0x8FD88A);
            r(3.0, 7.0, 6.0, 1.0, 0x8FD88A);
            r(4.0, 4.0, 2.0, 2.0, 0xFFFFFF);
            r(6.0, 6.0, 2.0, 2.0, 0xFFE88A);
        }
        77 => {
            r(5.0, 1.0, 2.0, 3.0, 0xFFE88A);
            r(5.0, 8.0, 2.0, 3.0, 0xFFE88A);
            r(1.0, 5.0, 3.0, 2.0, 0xFFE88A);
            r(8.0, 5.0, 3.0, 2.0, 0xFFE88A);
            r(4.0, 4.0, 4.0, 4.0, 0xF2C14E);
            r(5.0, 5.0, 2.0, 2.0, 0xFFFFFF);
        }
        78 => {
            r(2.0, 7.0, 8.0, 3.0, 0xF2C14E);
            r(2.0, 3.0, 2.0, 4.0, 0xFFE88A);
            r(5.0, 2.0, 2.0, 5.0, 0xFFE88A);
            r(8.0, 3.0, 2.0, 4.0, 0xFFE88A);
            r(4.0, 8.0, 1.0, 1.0, 0xFF5A5A);
            r(7.0, 8.0, 1.0, 1.0, 0x74D2E6);
        }
        79 => {
            r(3.0, 4.0, 5.0, 6.0, 0x8A5A32);
            r(8.0, 5.0, 2.0, 3.0, 0x8A5A32);
            r(4.0, 5.0, 3.0, 2.0, 0xC9935B);
            r(4.0, 2.0, 1.0, 2.0, 0xEAD9B5);
            r(6.0, 1.0, 1.0, 2.0, 0xEAD9B5);
        }
        id if id >= 80 => {
            const PAL: [u32; 62] = [
                0xC9B081, 0x4FA7D8, 0x8A7A66, 0xB07A4A, 0x8A8F96, 0xE05D5D, 0xF2C14E, 0xE8E2D0,
                0x55D0D8, 0x74D2E2, 0xB687F5, 0xA8AEB6, 0x4A3058, 0xF2A6C8, 0xE890B8, 0x4E9A54,
                0x8A6BA8, 0xA8C4CC, 0x8C8478, 0xA84E36, 0xC0CC9A, 0xC8C84E, 0xE8E0F0, 0xC09AC0,
                0xB0C098, 0xE85AFA, 0x3A2A5A, 0x8A7A66, 0xFF9A3E, 0x9CE0FF, 0x9AA2AC, 0xC88C6A,
                0xD8E0E8, 0x8FE0C8, 0xE8E8F4, 0xF2C14E, 0x3F8A4A, 0xF2C14E, 0xC7F0FF, 0x8FE08F,
                0xB687F5, 0xE05D5D, 0xE05D5D, 0x8FE08F, 0xE05D5D, 0xF2C14E, 0xE8EEF0, 0x8FE08F,
                0x74D2E6, 0xA7B8FF, 0xB687F5, 0xFFE27A, 0x2A2A32, 0xF4F4F4, 0xE05D5D, 0xF2C14E,
                0x5AA7F5, 0xB687F5, 0x8FE08F, 0xE05D5D, 0x74D2E6, 0xF2C14E,
            ];
            let k = (id - 80).min(PAL.len() - 1);
            let base = PAL[k];
            r(0.0, 0.0, 12.0, 12.0, shade(base, 0.45));
            r(1.0, 1.0, 10.0, 10.0, base);
            let fg = mix(base, 0xFFFFFF, 0.55);
            let dk = shade(base, 0.55);
            match k % 8 {
                0 => {
                    r(2.0, 5.0, 8.0, 2.0, dk);
                    r(5.0, 2.0, 2.0, 8.0, dk);
                    r(4.0, 4.0, 4.0, 4.0, fg);
                }
                1 => {
                    r(4.0, 2.0, 4.0, 4.0, dk);
                    r(3.0, 6.0, 6.0, 3.0, dk);
                    r(5.0, 7.0, 2.0, 2.0, fg);
                }
                2 => {
                    r(5.0, 2.0, 2.0, 4.0, dk);
                    r(3.0, 6.0, 6.0, 2.0, dk);
                    r(2.0, 8.0, 8.0, 2.0, dk);
                }
                3 => {
                    r(5.0, 2.0, 2.0, 8.0, dk);
                    r(2.0, 5.0, 8.0, 2.0, dk);
                }
                4 => {
                    r(3.0, 3.0, 6.0, 6.0, dk);
                    r(5.0, 5.0, 2.0, 2.0, fg);
                }
                5 => {
                    r(2.0, 4.0, 8.0, 4.0, dk);
                    r(4.0, 2.0, 4.0, 8.0, dk);
                    r(5.0, 5.0, 2.0, 2.0, fg);
                }
                6 => {
                    r(2.0, 2.0, 3.0, 3.0, dk);
                    r(7.0, 2.0, 3.0, 3.0, dk);
                    r(2.0, 7.0, 3.0, 3.0, fg);
                    r(7.0, 7.0, 3.0, 3.0, fg);
                }
                _ => {
                    r(2.0, 3.0, 8.0, 2.0, dk);
                    r(2.0, 7.0, 8.0, 2.0, fg);
                    r(4.0, 5.0, 4.0, 2.0, dk);
                }
            }
        }
        _ => {
            r(2.0, 2.0, 8.0, 8.0, 0x9AA2AC);
        }
    }
}

pub fn draw_species_icon(c: &mut Canvas, kind: crate::species::CreatureKind, x: f32, y: f32, s: f32) {
    use crate::species::Shape;
    let info = kind.info();
    let body = info.body;
    let accent = info.accent;
    let dark = shade(body, 0.66);
    let light = mix(body, 0xFFFFFF, 0.28);
    let eye = 0x18181C;
    let mut r = |dx: f32, dy: f32, w: f32, h: f32, color: u32| {
        c.rect(x + dx * s, y + dy * s, w * s, h * s, color);
    };
    match info.shape {
        Shape::Humanoid => {
            r(4.0, 1.0, 4.0, 4.0, light);
            r(4.0, 1.0, 4.0, 1.0, accent);
            r(5.0, 3.0, 1.0, 1.0, eye);
            r(7.0, 3.0, 1.0, 1.0, eye);
            r(3.0, 5.0, 6.0, 4.0, body);
            r(1.0, 5.0, 2.0, 3.0, dark);
            r(9.0, 5.0, 2.0, 3.0, dark);
            r(4.0, 9.0, 2.0, 2.0, dark);
            r(6.0, 9.0, 2.0, 2.0, dark);
        }
        Shape::Quadruped => {
            r(1.0, 4.0, 8.0, 4.0, body);
            r(7.0, 2.0, 4.0, 4.0, light);
            r(9.0, 3.0, 1.0, 1.0, eye);
            r(10.0, 4.0, 1.0, 1.0, accent);
            r(2.0, 8.0, 2.0, 2.0, dark);
            r(6.0, 8.0, 2.0, 2.0, dark);
            r(3.0, 4.0, 2.0, 2.0, accent);
        }
        Shape::Bird => {
            r(3.0, 4.0, 6.0, 5.0, body);
            r(6.0, 1.0, 4.0, 4.0, light);
            r(10.0, 3.0, 2.0, 1.0, accent);
            r(8.0, 2.0, 1.0, 1.0, eye);
            r(2.0, 5.0, 2.0, 3.0, dark);
            r(5.0, 9.0, 1.0, 2.0, accent);
            r(7.0, 9.0, 1.0, 2.0, accent);
        }
        Shape::Fish => {
            r(2.0, 4.0, 7.0, 4.0, body);
            r(3.0, 3.0, 4.0, 1.0, light);
            r(9.0, 3.0, 3.0, 6.0, accent);
            r(4.0, 5.0, 1.0, 1.0, eye);
        }
        Shape::Insect => {
            r(1.0, 3.0, 3.0, 4.0, mix(accent, 0xFFFFFF, 0.35));
            r(8.0, 3.0, 3.0, 4.0, mix(accent, 0xFFFFFF, 0.35));
            r(5.0, 3.0, 2.0, 6.0, body);
            r(5.0, 1.0, 2.0, 2.0, accent);
            r(4.0, 9.0, 1.0, 2.0, dark);
            r(7.0, 9.0, 1.0, 2.0, dark);
        }
        Shape::Blob => {
            r(3.0, 2.0, 6.0, 2.0, body);
            r(2.0, 3.0, 8.0, 7.0, body);
            r(4.0, 5.0, 1.0, 2.0, eye);
            r(7.0, 5.0, 1.0, 2.0, eye);
            r(4.0, 4.0, 4.0, 1.0, mix(body, 0xFFFFFF, 0.3));
        }
        Shape::Flyer => {
            r(0.0, 3.0, 4.0, 3.0, accent);
            r(8.0, 3.0, 4.0, 3.0, accent);
            r(4.0, 2.0, 4.0, 7.0, body);
            r(5.0, 4.0, 1.0, 1.0, eye);
            r(7.0, 4.0, 1.0, 1.0, eye);
            r(5.0, 9.0, 2.0, 2.0, dark);
        }
    }
}

fn tier_color(tier: &str) -> u32 {
    match tier {
        "WOOD" => 0xB07A45,
        "STONE" => 0x9AA2AC,
        "COPPER" => 0xD9824A,
        "BRONZE" => 0xC98545,
        "SILVER" => 0xDDE5EA,
        "IRON" => 0x8C99A6,
        "STEEL" => 0xB8C6D0,
        "MYTHRIL" => 0x74D2E6,
        "ADAMANTINE" => 0xB687F5,
        "LEATHER" => 0xA06A3A,
        "BONE" => 0xEDE3CC,
        _ => 0xF2C14E,
    }
}

pub fn draw_item_icon(c: &mut Canvas, item: &crate::items::Item, x: f32, y: f32, s: f32) {
    use crate::items::ItemCat;
    let col = match item.cat {
        ItemCat::Food => [0xE05D5D, 0xF2C14E, 0x7BC660, 0xE98932][item.name.len() % 4],
        ItemCat::Material | ItemCat::Resource => match item.name.as_str() {
            "WOOD" => 0xB07A45,
            "BONE" => 0xEDE3CC,
            "GEMS" => 0xE67EB5,
            "STONE" => 0x9AA2AC,
            "COMMON METAL" => 0xC98545,
            "SILVER" => 0xDDE5EA,
            "MYTHRIL" => 0x74D2E6,
            "ADAMANTINE" => 0xB687F5,
            "LEATHER" => 0xA06A3A,
            "GOLD" | "MONEY" => 0xF2C14E,
            "DRAGON SCALES" => 0xE05D5D,
            "FERTILIZER" => 0x7A9B4E,
            _ => 0xF2C14E,
        },
        ItemCat::Book => 0x5AA7F5,
        ItemCat::Special => 0xF2C14E,
        _ => tier_color(item.tier),
    };
    let dark = 0x8A5A32;
    let light = 0xDDE5EA;
    let hole = 0x14191D;
    let mut r = |dx: f32, dy: f32, w: f32, h: f32, color: u32| {
        c.rect(x + dx * s, y + dy * s, w * s, h * s, color);
    };
    match item.cat {
        ItemCat::Sword => {
            r(5.0, 1.0, 2.0, 7.0, col);
            r(5.0, 1.0, 1.0, 3.0, light);
            r(4.0, 8.0, 4.0, 1.0, 0xF2C14E);
            r(5.0, 9.0, 2.0, 3.0, dark);
        }
        ItemCat::Axe => {
            r(5.0, 1.0, 2.0, 9.0, dark);
            r(7.0, 2.0, 4.0, 4.0, col);
            r(9.0, 5.0, 2.0, 2.0, col);
        }
        ItemCat::Hammer => {
            r(5.0, 4.0, 2.0, 8.0, dark);
            r(3.0, 1.0, 6.0, 4.0, col);
            r(3.0, 1.0, 6.0, 1.0, light);
        }
        ItemCat::Spear => {
            r(5.0, 3.0, 2.0, 9.0, dark);
            r(4.0, 0.0, 4.0, 3.0, col);
            r(5.0, 0.0, 2.0, 2.0, light);
        }
        ItemCat::Bow => {
            r(4.0, 1.0, 2.0, 10.0, dark);
            r(6.0, 2.0, 1.0, 8.0, col);
            r(7.0, 3.0, 1.0, 6.0, 0xD8D2C0);
        }
        ItemCat::Helmet => {
            r(3.0, 2.0, 6.0, 5.0, col);
            r(2.0, 6.0, 8.0, 2.0, col);
            r(4.0, 4.0, 4.0, 2.0, hole);
            r(4.0, 2.0, 3.0, 1.0, light);
        }
        ItemCat::Armor => {
            r(3.0, 2.0, 6.0, 7.0, col);
            r(1.0, 2.0, 2.0, 3.0, col);
            r(9.0, 2.0, 2.0, 3.0, col);
            r(5.0, 4.0, 2.0, 3.0, hole);
            r(3.0, 2.0, 6.0, 1.0, light);
        }
        ItemCat::Boots => {
            r(3.0, 1.0, 3.0, 7.0, col);
            r(3.0, 7.0, 5.0, 3.0, col);
            r(2.0, 9.0, 7.0, 1.0, dark);
        }
        ItemCat::Amulet => {
            r(2.0, 1.0, 2.0, 4.0, 0xF2C14E);
            r(8.0, 1.0, 2.0, 4.0, 0xF2C14E);
            r(4.0, 5.0, 4.0, 4.0, col);
            r(5.0, 7.0, 2.0, 2.0, light);
        }
        ItemCat::Ring => {
            r(2.0, 4.0, 8.0, 6.0, col);
            r(4.0, 6.0, 4.0, 2.0, hole);
            r(5.0, 1.0, 2.0, 3.0, col);
        }
        ItemCat::Special => {
            r(5.0, 1.0, 2.0, 8.0, col);
            r(2.0, 4.0, 8.0, 2.0, col);
            r(4.0, 3.0, 4.0, 4.0, 0xFFF3C4);
        }
        ItemCat::Food => {
            r(3.0, 3.0, 6.0, 6.0, col);
            r(4.0, 2.0, 4.0, 1.0, col);
            r(6.0, 1.0, 2.0, 2.0, 0x4D9B52);
            r(5.0, 5.0, 1.0, 1.0, light);
        }
        ItemCat::Material => {
            r(2.0, 4.0, 8.0, 3.0, col);
            r(3.0, 3.0, 6.0, 1.0, light);
            r(2.0, 7.0, 8.0, 2.0, shade(col, 0.65));
        }
        ItemCat::Resource => {
            r(2.0, 4.0, 8.0, 6.0, col);
            r(3.0, 2.0, 6.0, 2.0, shade(col, 0.75));
            r(5.0, 5.0, 2.0, 3.0, hole);
        }
        ItemCat::Book => {
            r(2.0, 2.0, 8.0, 8.0, col);
            r(3.0, 2.0, 1.0, 8.0, light);
            r(5.0, 4.0, 4.0, 1.0, hole);
            r(5.0, 6.0, 3.0, 1.0, hole);
        }
    }
}

/// Small 10x10 badge for one creature trait, colored by its category.
pub fn draw_trait_icon(c: &mut Canvas, kind: crate::traits::TraitKind, x: f32, y: f32, s: f32) {
    let info = kind.info();
    let col = info.cat.color();
    let plate = match info.sign {
        1 => mix(0x10181E, col, 0.25),
        -1 => mix(0x1E1114, 0xB0463C, 0.25),
        _ => mix(0x10181E, col, 0.12),
    };
    c.rect(x, y, 10.0 * s, 10.0 * s, plate);
    c.frame(x, y, 10.0 * s, 10.0 * s, col, 1.0);
    let fg = if info.sign < 0 { 0xF08A7A } else { mix(col, 0xFFFFFF, 0.35) };
    let mut r = |dx: f32, dy: f32, w: f32, h: f32, color: u32| {
        c.rect(x + dx * s, y + dy * s, w * s, h * s, color);
    };
    let idx = kind as usize;
    match idx % 8 {
        0 => {
            r(4.0, 2.0, 2.0, 6.0, fg);
            r(2.0, 4.0, 6.0, 2.0, fg);
        }
        1 => {
            r(5.0, 2.0, 1.0, 1.0, fg);
            r(4.0, 3.0, 3.0, 1.0, fg);
            r(3.0, 4.0, 5.0, 2.0, fg);
            r(4.0, 6.0, 3.0, 1.0, fg);
            r(5.0, 7.0, 1.0, 1.0, fg);
        }
        2 => {
            r(4.0, 2.0, 2.0, 6.0, fg);
            r(2.0, 4.0, 2.0, 2.0, fg);
            r(6.0, 4.0, 2.0, 2.0, fg);
        }
        3 => {
            r(5.0, 2.0, 1.0, 2.0, fg);
            r(4.0, 4.0, 3.0, 2.0, fg);
            r(3.0, 6.0, 5.0, 2.0, fg);
        }
        4 => {
            r(4.0, 2.0, 2.0, 1.0, fg);
            r(3.0, 3.0, 4.0, 1.0, fg);
            r(2.0, 4.0, 6.0, 2.0, fg);
            r(3.0, 6.0, 4.0, 1.0, fg);
            r(4.0, 7.0, 2.0, 1.0, fg);
        }
        5 => {
            r(2.0, 2.0, 2.0, 2.0, fg);
            r(6.0, 2.0, 2.0, 2.0, fg);
            r(4.0, 4.0, 2.0, 2.0, fg);
            r(2.0, 6.0, 2.0, 2.0, fg);
            r(6.0, 6.0, 2.0, 2.0, fg);
        }
        6 => {
            r(2.0, 4.0, 2.0, 2.0, fg);
            r(4.0, 2.0, 2.0, 2.0, fg);
            r(6.0, 4.0, 2.0, 2.0, fg);
            r(4.0, 6.0, 2.0, 2.0, fg);
            r(4.0, 4.0, 2.0, 2.0, 0xFFFFFF);
        }
        _ => {
            r(3.0, 2.0, 4.0, 1.0, fg);
            r(2.0, 3.0, 6.0, 4.0, fg);
            r(3.0, 7.0, 4.0, 1.0, fg);
            r(4.0, 4.0, 2.0, 2.0, plate);
        }
    }
}

/// Draw a chunky little crate-with-a-world badge for the title bar.
pub fn draw_logo_badge(c: &mut Canvas, x: f32, y: f32) {
    let s = 2.0;
    // shadow
    c.rect(x + 2.0, y + 2.0, 24.0, 24.0, 0x0B1014);
    // crate
    c.rect(x, y, 24.0, 24.0, 0x8F4E2B);
    c.rect(x, y, 24.0, 6.0, 0xB96838);
    c.rect(x, y + 6.0, 24.0, 2.0, 0x4A2817);
    c.rect(x + 2.0, y + 10.0, 2.0, 12.0, 0x4A2817);
    c.rect(x + 20.0, y + 10.0, 2.0, 12.0, 0x4A2817);
    c.rect(x, y, 24.0, 2.0, 0x3E2214);
    c.rect(x, y + 22.0, 24.0, 2.0, 0x3E2214);
    c.rect(x, y, 2.0, 24.0, 0x3E2214);
    c.rect(x + 22.0, y, 2.0, 24.0, 0x3E2214);
    // inner world tile
    c.rect(x + 5.0, y + 9.0, 14.0, 12.0, 0x12344F);
    c.rect(x + 5.0, y + 9.0, 14.0, 2.0, 0x0B2336);
    // islands
    c.rect(x + 8.0, y + 12.0, 5.0, 4.0, 0x6FA650);
    c.rect(x + 9.0, y + 11.0, 3.0, 1.0, 0x86C25E);
    c.rect(x + 14.0, y + 15.0, 3.0, 3.0, 0x86C25E);
    c.rect(x + 11.0, y + 16.0, 2.0, 2.0, 0xE0CA8C);
    // rivets on the lid
    for i in [4.0f32, 12.0, 18.0] {
        c.rect(x + i, y + 2.0, 2.0 * 0.5 * s, 2.0, 0xE8B84A);
    }
    // corners on the lower plate
    c.rect(x + 20.0, y + 20.0, 2.0, 2.0, 0xE8B84A);
    c.rect(x + 2.0, y + 20.0, 2.0, 2.0, 0xE8B84A);
}
