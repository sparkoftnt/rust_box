/// A tiny software pixel canvas that renders in logical pixels and scales to the
/// physical frame buffer. All coordinates passed to drawing calls are logical.
pub struct Canvas<'a> {
    pub buf: &'a mut [u32],
    pub pw: usize,
    pub ph: usize,
    pub scale: f32,
    clip_x0: i32,
    clip_y0: i32,
    clip_x1: i32,
    clip_y1: i32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    pub fn contains(&self, px: f32, py: f32) -> bool {
        px >= self.x && py >= self.y && px < self.x + self.w && py < self.y + self.h
    }

}

#[inline]
pub fn mix(a: u32, b: u32, t: f32) -> u32 {
    let t = t.clamp(0.0, 1.0);
    let ar = ((a >> 16) & 0xFF) as f32;
    let ag = ((a >> 8) & 0xFF) as f32;
    let ab = (a & 0xFF) as f32;
    let br = ((b >> 16) & 0xFF) as f32;
    let bg = ((b >> 8) & 0xFF) as f32;
    let bb = (b & 0xFF) as f32;
    let r = (ar + (br - ar) * t).round() as u32;
    let g = (ag + (bg - ag) * t).round() as u32;
    let bl = (ab + (bb - ab) * t).round() as u32;
    (r << 16) | (g << 8) | bl
}

/// Multiply brightness. Keeps channels in range.
#[inline]
pub fn shade(c: u32, f: f32) -> u32 {
    let r = (((c >> 16) & 0xFF) as f32 * f).clamp(0.0, 255.0) as u32;
    let g = (((c >> 8) & 0xFF) as f32 * f).clamp(0.0, 255.0) as u32;
    let b = ((c & 0xFF) as f32 * f).clamp(0.0, 255.0) as u32;
    (r << 16) | (g << 8) | b
}

#[inline]
fn blend_px(dst: u32, src: u32, a: u32) -> u32 {
    if a >= 255 {
        return src & 0x00FF_FFFF;
    }
    if a == 0 {
        return dst;
    }
    let ia = 256 - a;
    let r = (((dst >> 16) & 0xFF) * ia + ((src >> 16) & 0xFF) * a) >> 8;
    let g = (((dst >> 8) & 0xFF) * ia + ((src >> 8) & 0xFF) * a) >> 8;
    let b = ((dst & 0xFF) * ia + (src & 0xFF) * a) >> 8;
    (r << 16) | (g << 8) | b
}

impl<'a> Canvas<'a> {
    pub fn new(buf: &'a mut [u32], pw: usize, ph: usize, scale: f32) -> Self {
        Self {
            buf,
            pw,
            ph,
            scale: scale.max(0.1),
            clip_x0: 0,
            clip_y0: 0,
            clip_x1: pw as i32,
            clip_y1: ph as i32,
        }
    }

    #[inline]
    fn sx(&self, x: f32) -> i32 {
        (x * self.scale).round() as i32
    }

    #[inline]
    fn sy(&self, y: f32) -> i32 {
        (y * self.scale).round() as i32
    }

    pub fn set_clip(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.clip_x0 = self.sx(x).max(0);
        self.clip_y0 = self.sy(y).max(0);
        self.clip_x1 = self.sx(x + w).min(self.pw as i32);
        self.clip_y1 = self.sy(y + h).min(self.ph as i32);
    }

    pub fn reset_clip(&mut self) {
        self.clip_x0 = 0;
        self.clip_y0 = 0;
        self.clip_x1 = self.pw as i32;
        self.clip_y1 = self.ph as i32;
    }

    pub fn clear(&mut self, color: u32) {
        let c = color & 0x00FF_FFFF;
        self.buf.fill(c);
    }

    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: u32) {
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        let mut x0 = self.sx(x);
        let mut y0 = self.sy(y);
        let mut x1 = self.sx(x + w);
        let mut y1 = self.sy(y + h);
        if x1 <= x0 {
            x1 = x0 + 1;
        }
        if y1 <= y0 {
            y1 = y0 + 1;
        }
        x0 = x0.max(self.clip_x0);
        y0 = y0.max(self.clip_y0);
        x1 = x1.min(self.clip_x1);
        y1 = y1.min(self.clip_y1);
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        let c = color & 0x00FF_FFFF;
        let w_px = self.pw;
        for py in y0..y1 {
            let row = py as usize * w_px;
            self.buf[row + x0 as usize..row + x1 as usize].fill(c);
        }
    }

    pub fn rect_alpha(&mut self, x: f32, y: f32, w: f32, h: f32, color: u32, alpha: u8) {
        if w <= 0.0 || h <= 0.0 || alpha == 0 {
            return;
        }
        let mut x0 = self.sx(x);
        let mut y0 = self.sy(y);
        let mut x1 = self.sx(x + w);
        let mut y1 = self.sy(y + h);
        if x1 <= x0 {
            x1 = x0 + 1;
        }
        if y1 <= y0 {
            y1 = y0 + 1;
        }
        x0 = x0.max(self.clip_x0);
        y0 = y0.max(self.clip_y0);
        x1 = x1.min(self.clip_x1);
        y1 = y1.min(self.clip_y1);
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        if alpha >= 255 {
            self.rect(x, y, w, h, color);
            return;
        }
        let src = color & 0x00FF_FFFF;
        let a = alpha as u32;
        let w_px = self.pw;
        for py in y0..y1 {
            let row = py as usize * w_px;
            for dst in &mut self.buf[row + x0 as usize..row + x1 as usize] {
                *dst = blend_px(*dst, src, a);
            }
        }
    }

    pub fn frame(&mut self, x: f32, y: f32, w: f32, h: f32, color: u32, thick: f32) {
        self.rect(x, y, w, thick, color);
        self.rect(x, y + h - thick, w, thick, color);
        self.rect(x, y + thick, thick, h - thick * 2.0, color);
        self.rect(x + w - thick, y + thick, thick, h - thick * 2.0, color);
    }

    /// Alpha version of a line, used for glows.
    pub fn line_alpha(
        &mut self,
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        color: u32,
        thick: f32,
        alpha: u8,
    ) {
        let dx = x1 - x0;
        let dy = y1 - y0;
        let len = (dx * dx + dy * dy).sqrt();
        if len < 0.01 {
            return;
        }
        let steps = (len * self.scale * 0.9).ceil().max(1.0) as i32;
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let x = x0 + dx * t;
            let y = y0 + dy * t;
            self.rect_alpha(
                x - thick * 0.5,
                y - thick * 0.5,
                thick,
                thick,
                color,
                alpha,
            );
        }
    }
}

/// Cheap deterministic hash for per-tile variation.
#[inline]
pub fn hash1(a: u32, b: u32, seed: u32) -> u32 {
    let mut h = a
        .wrapping_mul(0x27d4_eb2d)
        ^ b.wrapping_mul(0x1656_67b1)
        ^ seed.wrapping_mul(0x9e37_79b1);
    h ^= h >> 15;
    h = h.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 13;
    h = h.wrapping_mul(0xc2b2_ae35);
    h ^ (h >> 16)
}

#[inline]
pub fn hash01(a: u32, b: u32, seed: u32) -> f32 {
    (hash1(a, b, seed) & 0x00FF_FFFF) as f32 / 16_777_215.0
}
