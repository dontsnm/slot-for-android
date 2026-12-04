//! Interface > Info Bar > Pixel Bar: a bar that looks like an LED matrix
//! display (the Ulanzi TC001 at Low density, the TC002 at High).
//!
//! The bar is drawn as a grid of LEDs: `rows` high (8 or 16) and as many
//! columns as fill the screen's width. Text uses a 5x7 bitmap font (doubled
//! at High density); icons are 8x8. Everything is drawn into a small `Leds`
//! grid and turned into one texture, so the bar costs a few quads a frame and
//! is rebuilt only when what it shows changes. A title too long for its
//! window is cut by `Draw::Span` and slid by moving its quad, so scrolling
//! uploads nothing.

/// The bar's height in canvas units: under twice the Status Bar's 24.
pub const BAR_H: f32 = 40.0;
/// Texels across one LED in the textures.
const TEXEL: usize = 3;
/// The most columns a bar has, however wide the screen.
const MAX_COLS: u32 = 512;

pub type Rgb = [u8; 3];
pub const WHITE: Rgb = [255, 250, 235];
pub const AMBER: Rgb = [255, 176, 0];
const GREEN: Rgb = [60, 220, 90];
const RED: Rgb = [255, 60, 50];
const CYAN: Rgb = [70, 200, 255];
const BLUE: Rgb = [60, 120, 255];

/// The LED grid for a screen: 8 rows (Low) or 16 (High).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Matrix {
    pub cols: u32,
    pub rows: u32,
    /// Canvas units wide / high of one LED: they fill the width exactly.
    pub cell_w_milli: u32,
    /// The bar is at the bottom of the screen: its spare row is the bottom one,
    /// so nothing touches the screen's edge (at the top it is the top one).
    pub bottom: bool,
}

impl Matrix {
    pub fn new(canvas_w: u32, high: bool) -> Matrix {
        let rows = if high { 16 } else { 8 };
        let cell_h = BAR_H / rows as f32;
        let cols = ((canvas_w as f32 / cell_h).floor() as u32).clamp(16, MAX_COLS);
        Matrix { cols, rows, cell_w_milli: (canvas_w as f32 / cols as f32 * 1000.0).round() as u32, bottom: false }
    }
    pub fn at_bottom(self, bottom: bool) -> Matrix {
        Matrix { bottom, ..self }
    }
    /// How many LEDs one font pixel takes: 1 at Low, 2 at High.
    pub fn k(&self) -> i32 {
        (self.rows / 8) as i32
    }
    pub fn cell_w(&self) -> f32 {
        self.cell_w_milli as f32 / 1000.0
    }
    pub fn cell_h(&self) -> f32 {
        BAR_H / self.rows as f32
    }
    /// The columns kept clear at each end.
    pub fn margin(&self) -> i32 {
        3 * self.k()
    }
}

/// A grid of LEDs: each is off (None) or lit in a colour.
#[derive(Clone, Debug, PartialEq)]
pub struct Leds {
    pub cols: usize,
    pub rows: usize,
    /// 1 to leave a spare row at the top of text one row short of the bar,
    /// 0 at the bottom.
    bias: i32,
    px: Vec<Option<Rgb>>,
}

impl Leds {
    pub fn new(cols: usize, rows: usize) -> Leds {
        Leds { cols, rows, bias: 1, px: vec![None; cols * rows] }
    }
    fn for_matrix(m: Matrix, cols: usize) -> Leds {
        Leds { bias: if m.bottom { 0 } else { 1 }, ..Leds::new(cols, m.rows as usize) }
    }
    /// The first row of something `height` rows tall, centred in the bar.
    fn centred(&self, height: i32) -> i32 {
        (self.rows as i32 - height + self.bias) / 2
    }
    pub fn set(&mut self, x: i32, y: i32, colour: Rgb) {
        if x >= 0 && y >= 0 && (x as usize) < self.cols && (y as usize) < self.rows {
            self.px[y as usize * self.cols + x as usize] = Some(colour);
        }
    }
    pub fn at(&self, x: usize, y: usize) -> Option<Rgb> {
        self.px.get(y * self.cols + x).copied().flatten()
    }
    pub fn lit(&self) -> usize {
        self.px.iter().flatten().count()
    }
    /// A `k` x `k` block of LEDs: one pixel of a font or icon.
    fn block(&mut self, x: i32, y: i32, k: i32, colour: Rgb) {
        for dy in 0..k {
            for dx in 0..k {
                self.set(x + dx, y + dy, colour);
            }
        }
    }
}

/// 5x7 glyphs for ASCII 0x20..=0x5F, one byte a column, bit 0 the top row.
/// Lowercase is drawn as capitals, as LED displays do.
const FONT: [[u8; 5]; 64] = [
    [0x00, 0x00, 0x00, 0x00, 0x00], // ' '
    [0x00, 0x00, 0x5F, 0x00, 0x00], // !
    [0x00, 0x07, 0x00, 0x07, 0x00], // "
    [0x14, 0x7F, 0x14, 0x7F, 0x14], // #
    [0x24, 0x2A, 0x7F, 0x2A, 0x12], // $
    [0x23, 0x13, 0x08, 0x64, 0x62], // %
    [0x36, 0x49, 0x56, 0x20, 0x50], // &
    [0x00, 0x05, 0x03, 0x00, 0x00], // '
    [0x00, 0x1C, 0x22, 0x41, 0x00], // (
    [0x00, 0x41, 0x22, 0x1C, 0x00], // )
    [0x14, 0x08, 0x3E, 0x08, 0x14], // *
    [0x08, 0x08, 0x3E, 0x08, 0x08], // +
    [0x00, 0x50, 0x30, 0x00, 0x00], // ,
    [0x08, 0x08, 0x08, 0x08, 0x08], // -
    [0x00, 0x60, 0x60, 0x00, 0x00], // .
    [0x20, 0x10, 0x08, 0x04, 0x02], // /
    [0x3E, 0x51, 0x49, 0x45, 0x3E], // 0
    [0x00, 0x42, 0x7F, 0x40, 0x00], // 1
    [0x42, 0x61, 0x51, 0x49, 0x46], // 2
    [0x21, 0x41, 0x45, 0x4B, 0x31], // 3
    [0x18, 0x14, 0x12, 0x7F, 0x10], // 4
    [0x27, 0x45, 0x45, 0x45, 0x39], // 5
    [0x3C, 0x4A, 0x49, 0x49, 0x30], // 6
    [0x01, 0x71, 0x09, 0x05, 0x03], // 7
    [0x36, 0x49, 0x49, 0x49, 0x36], // 8
    [0x06, 0x49, 0x49, 0x29, 0x1E], // 9
    [0x00, 0x36, 0x36, 0x00, 0x00], // :
    [0x00, 0x56, 0x36, 0x00, 0x00], // ;
    [0x08, 0x14, 0x22, 0x41, 0x00], // <
    [0x14, 0x14, 0x14, 0x14, 0x14], // =
    [0x00, 0x41, 0x22, 0x14, 0x08], // >
    [0x02, 0x01, 0x51, 0x09, 0x06], // ?
    [0x32, 0x49, 0x79, 0x41, 0x3E], // @
    [0x7E, 0x11, 0x11, 0x11, 0x7E], // A
    [0x7F, 0x49, 0x49, 0x49, 0x36], // B
    [0x3E, 0x41, 0x41, 0x41, 0x22], // C
    [0x7F, 0x41, 0x41, 0x22, 0x1C], // D
    [0x7F, 0x49, 0x49, 0x49, 0x41], // E
    [0x7F, 0x09, 0x09, 0x09, 0x01], // F
    [0x3E, 0x41, 0x49, 0x49, 0x7A], // G
    [0x7F, 0x08, 0x08, 0x08, 0x7F], // H
    [0x00, 0x41, 0x7F, 0x41, 0x00], // I
    [0x20, 0x40, 0x41, 0x3F, 0x01], // J
    [0x7F, 0x08, 0x14, 0x22, 0x41], // K
    [0x7F, 0x40, 0x40, 0x40, 0x40], // L
    [0x7F, 0x02, 0x0C, 0x02, 0x7F], // M
    [0x7F, 0x04, 0x08, 0x10, 0x7F], // N
    [0x3E, 0x41, 0x41, 0x41, 0x3E], // O
    [0x7F, 0x09, 0x09, 0x09, 0x06], // P
    [0x3E, 0x41, 0x51, 0x21, 0x5E], // Q
    [0x7F, 0x09, 0x19, 0x29, 0x46], // R
    [0x46, 0x49, 0x49, 0x49, 0x31], // S
    [0x01, 0x01, 0x7F, 0x01, 0x01], // T
    [0x3F, 0x40, 0x40, 0x40, 0x3F], // U
    [0x1F, 0x20, 0x40, 0x20, 0x1F], // V
    [0x3F, 0x40, 0x38, 0x40, 0x3F], // W
    [0x63, 0x14, 0x08, 0x14, 0x63], // X
    [0x07, 0x08, 0x70, 0x08, 0x07], // Y
    [0x61, 0x51, 0x49, 0x45, 0x43], // Z
    [0x00, 0x7F, 0x41, 0x41, 0x00], // [
    [0x02, 0x04, 0x08, 0x10, 0x20], // \
    [0x00, 0x41, 0x41, 0x7F, 0x00], // ]
    [0x04, 0x02, 0x01, 0x02, 0x04], // ^
    [0x40, 0x40, 0x40, 0x40, 0x40], // _
];

/// The glyph a character is drawn as: capitals, accents dropped, the few
/// typographic marks made plain, anything else a question mark.
fn glyph_of(c: char) -> &'static [u8; 5] {
    let plain = match c {
        'À'..='Å' | 'à'..='å' | 'Ā' | 'ā' | 'Ă' | 'ă' | 'Ą' | 'ą' => 'A',
        'Ç' | 'ç' | 'Ć' | 'ć' | 'Č' | 'č' => 'C',
        'Ď' | 'ď' | 'Đ' | 'đ' => 'D',
        'È'..='Ë' | 'è'..='ë' | 'Ē' | 'ē' | 'Ę' | 'ę' | 'Ě' | 'ě' => 'E',
        'Ì'..='Ï' | 'ì'..='ï' | 'Ī' | 'ī' | 'İ' | 'ı' => 'I',
        'Ł' | 'ł' => 'L',
        'Ñ' | 'ñ' | 'Ń' | 'ń' | 'Ň' | 'ň' => 'N',
        'Ò'..='Ö' | 'ò'..='ö' | 'Ø' | 'ø' | 'Ō' | 'ō' | 'Ő' | 'ő' => 'O',
        'Ŕ' | 'ŕ' | 'Ř' | 'ř' => 'R',
        'Ś' | 'ś' | 'Š' | 'š' | 'Ş' | 'ş' => 'S',
        'Ť' | 'ť' | 'Ţ' | 'ţ' => 'T',
        'Ù'..='Ü' | 'ù'..='ü' | 'Ū' | 'ū' | 'Ů' | 'ů' | 'Ű' | 'ű' => 'U',
        'Ý' | 'ý' | 'ÿ' | 'Ÿ' => 'Y',
        'Ź' | 'ź' | 'Ż' | 'ż' | 'Ž' | 'ž' => 'Z',
        '\u{2018}' | '\u{2019}' | '\u{00B4}' | '`' => '\'',
        '\u{201C}' | '\u{201D}' => '"',
        '\u{2013}' | '\u{2014}' | '\u{2212}' | '\u{2010}' => '-',
        '\u{00D7}' => 'x',
        '\u{00B7}' | '\u{2022}' => '.',
        '\u{2026}' => '.',
        '\u{00A0}' | '\t' => ' ',
        other => other,
    };
    const BRACE_OPEN: [u8; 5] = [0x00, 0x08, 0x36, 0x41, 0x00];
    const BAR: [u8; 5] = [0x00, 0x00, 0x7F, 0x00, 0x00];
    const BRACE_CLOSE: [u8; 5] = [0x00, 0x41, 0x36, 0x08, 0x00];
    const TILDE: [u8; 5] = [0x08, 0x04, 0x08, 0x10, 0x08];
    match plain {
        '{' => return &BRACE_OPEN,
        '|' => return &BAR,
        '}' => return &BRACE_CLOSE,
        '~' => return &TILDE,
        _ => {}
    }
    let upper = plain.to_ascii_uppercase();
    let at = (upper as u32).wrapping_sub(0x20) as usize;
    FONT.get(at).unwrap_or(&FONT[(b'?' - 0x20) as usize])
}

/// Columns a text takes: 6 a character (5 and a gap), doubled at High, less
/// the gap after the last.
pub fn text_width(text: &str, k: i32) -> i32 {
    let n = text.chars().count() as i32;
    if n == 0 { 0 } else { (6 * n - 1) * k }
}

fn draw_text(leds: &mut Leds, x: i32, text: &str, colour: Rgb, k: i32) -> i32 {
    let top = leds.centred(7 * k);
    let mut at = x;
    for c in text.chars() {
        let glyph = glyph_of(c);
        for (col, bits) in glyph.iter().enumerate() {
            for row in 0..7 {
                if bits >> row & 1 == 1 {
                    leds.block(at + col as i32 * k, top + row * k, k, colour);
                }
            }
        }
        at += 6 * k;
    }
    x + text_width(text, k)
}

/// What the bar can show at its right.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Icon {
    /// Signal 0..=3.
    Wifi(u8),
    Bluetooth,
    /// SleepManager: `true` while it is working.
    Moon(bool),
    /// BasicSync, Syncthing and RetroAchievements: `true` while it is up
    /// (an installed one that is stopped shows dim).
    Sync(bool),
    Syncthing(bool),
    Trophy,
}

const WIFI: [&str; 8] = [
    ".XXXXXX.", "X......X", "..XXXX..", ".X....X.", "...XX...", "..X..X..", "........", "...XX...",
];
const WIFI_RINGS: [(usize, usize); 3] = [(4, 5), (2, 3), (0, 1)];
const BLUETOOTH: [&str; 8] = [
    "...X....", "...XX...", ".X.X.X..", "..XXX...", "..XXX...", ".X.X.X..", "...XX...", "...X....",
];
const MOON: [&str; 8] = [
    "..XXX...", ".XX.....", "XX......", "XX......", "XX......", ".XX.....", "..XXX...", "........",
];
const MOON_FILLED: [&str; 8] = [
    "..XXXX..", ".XXXXX..", "XXXXXX..", "XXXXXX..", "XXXXXX..", ".XXXXX..", "..XXXX..", "........",
];
const SYNC: [&str; 8] = [
    "..XXXX..", ".X....X.", "X...XXXX", "....XXX.", ".XXX....", "XXXX...X", ".X....X.", "..XXXX..",
];
const SYNCTHING: [&str; 8] = [
    "..XXXX..", ".X.XX.X.", "X..XX..X", "XXXXXXXX", "XXXXXXXX", "X..XX..X", ".X.XX.X.", "..XXXX..",
];
const TROPHY: [&str; 8] = [
    "XXXXXXXX", "X.XXXX.X", "X.XXXX.X", ".XXXXXX.", "..XXXX..", "...XX...", "..XXXX..", "........",
];

fn draw_art(leds: &mut Leds, x: i32, art: &[&str; 8], colour: Rgb, k: i32, dim: Option<(&[&str; 8], Rgb)>) {
    let top = leds.centred(8 * k);
    for (row, line) in art.iter().enumerate() {
        for (col, c) in line.bytes().enumerate() {
            if c == b'X' {
                leds.block(x + col as i32 * k, top + row as i32 * k, k, colour);
            }
        }
    }
    if let Some((under, shade)) = dim {
        for (row, line) in under.iter().enumerate() {
            for (col, c) in line.bytes().enumerate() {
                if c == b'X' && art[row].as_bytes()[col] != b'X' {
                    leds.block(x + col as i32 * k, top + row as i32 * k, k, shade);
                }
            }
        }
    }
}

fn dimmed(c: Rgb) -> Rgb {
    [c[0] / 3, c[1] / 3, c[2] / 3]
}

impl Icon {
    /// The columns the icon takes, at Low density.
    fn width(self) -> i32 {
        match self {
            Icon::Bluetooth => 7,
            _ => 8,
        }
    }

    fn draw(self, leds: &mut Leds, x: i32, k: i32) {
        match self {
            Icon::Wifi(level) => {
                // Lit rings for the signal, the rest dim.
                let top = leds.centred(8 * k);
                for (ring, (a, b)) in WIFI_RINGS.iter().enumerate() {
                    let colour = if ring < level as usize { CYAN } else { dimmed(CYAN) };
                    for row in *a..=*b {
                        for (col, c) in WIFI[row].bytes().enumerate() {
                            if c == b'X' {
                                leds.block(x + col as i32 * k, top + row as i32 * k, k, colour);
                            }
                        }
                    }
                }
                // The dot is always lit.
                for (col, c) in WIFI[7].bytes().enumerate() {
                    if c == b'X' {
                        leds.block(x + col as i32 * k, top + 7 * k, k, CYAN);
                    }
                }
            }
            Icon::Bluetooth => draw_art(leds, x, &BLUETOOTH, BLUE, k, None),
            Icon::Moon(working) => {
                if working {
                    draw_art(leds, x, &MOON_FILLED, AMBER, k, None)
                } else {
                    draw_art(leds, x, &MOON, dimmed(AMBER), k, None)
                }
            }
            Icon::Sync(up) => draw_art(leds, x, &SYNC, if up { GREEN } else { dimmed(GREEN) }, k, None),
            Icon::Syncthing(up) => {
                draw_art(leds, x, &SYNCTHING, if up { CYAN } else { dimmed(CYAN) }, k, None)
            }
            Icon::Trophy => draw_art(leds, x, &TROPHY, AMBER, k, None),
        }
    }
}

/// The battery: a 10 x 6 outline with a nub, filled by the charge.
fn draw_battery(leds: &mut Leds, x: i32, percent: u8, charging: bool, k: i32) {
    let top = leds.centred(6 * k);
    let colour = if charging { CYAN } else if percent < 15 { RED } else if percent < 30 { AMBER } else { GREEN };
    for col in 0..9 {
        leds.block(x + col * k, top, k, WHITE);
        leds.block(x + col * k, top + 5 * k, k, WHITE);
    }
    for row in 1..5 {
        leds.block(x, top + row * k, k, WHITE);
        leds.block(x + 8 * k, top + row * k, k, WHITE);
    }
    // The nub.
    leds.block(x + 9 * k, top + 2 * k, k, WHITE);
    leds.block(x + 9 * k, top + 3 * k, k, WHITE);
    // Seven columns of fill inside.
    let filled = ((percent.min(100) as i32 * 7 + 50) / 100).max(if percent > 0 { 1 } else { 0 });
    for col in 0..filled {
        for row in 1..5 {
            leds.block(x + (1 + col) * k, top + row * k, k, colour);
        }
    }
}

const BATTERY_W: i32 = 10;
/// The gap between things at the right, in font pixels.
const GAP: i32 = 3;

/// What the bar shows at its right: the time (when the names are in the bar,
/// not the clock's own place), icons and the battery.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Right {
    pub clock: Option<String>,
    pub icons: Vec<Icon>,
    /// (percent, charging).
    pub battery: Option<(u8, bool)>,
}

/// The bar's right side drawn from the end backwards, and the first column
/// it uses.
pub fn draw_right(m: Matrix, right: &Right) -> (Leds, i32) {
    let k = m.k();
    let mut leds = Leds::for_matrix(m, m.cols as usize);
    let mut x = m.cols as i32 - m.margin();
    if let Some((percent, charging)) = right.battery {
        x -= BATTERY_W * k + k;
        draw_battery(&mut leds, x, percent, charging, k);
        x -= GAP * k;
    }
    for icon in right.icons.iter().rev() {
        x -= icon.width() * k;
        icon.draw(&mut leds, x, k);
        x -= GAP * k;
    }
    if let Some(clock) = &right.clock {
        x -= text_width(clock, k);
        draw_text(&mut leds, x, clock, WHITE, k);
        x -= GAP * k;
    }
    (leds, x)
}

/// A line of text on its own, for the left of the bar: its LEDs, and its
/// width in columns with a margin of one gap either side.
pub fn draw_strip(m: Matrix, text: &str, colour: Rgb) -> Leds {
    let k = m.k();
    let cols = (text_width(text, k) + 2 * k).max(1) as usize;
    let mut leds = Leds::for_matrix(m, cols);
    draw_text(&mut leds, k, text, colour, k);
    leds
}

/// How far a strip has slid, in columns, `elapsed_ms` after it began, and
/// whether it is still moving. A strip that fits does not move; one that
/// does not waits, slides until its end shows, waits again, and starts over.
pub fn marquee(elapsed_ms: u64, strip_cols: i32, window_cols: i32, k: i32) -> (i32, bool) {
    if strip_cols <= window_cols || window_cols <= 0 {
        return (0, false);
    }
    const PAUSE_MS: u64 = 1500;
    const STEP_MS: u64 = 80;
    let steps = ((strip_cols - window_cols + k - 1) / k).max(1) as u64;
    let slide_ms = steps * STEP_MS;
    let cycle = PAUSE_MS + slide_ms + PAUSE_MS;
    let t = elapsed_ms % cycle;
    let offset = if t < PAUSE_MS {
        0
    } else if t < PAUSE_MS + slide_ms {
        ((t - PAUSE_MS) / STEP_MS) as i32 * k
    } else {
        steps as i32 * k
    };
    (offset.min(strip_cols - window_cols + k), true)
}

/// A texture: straight RGBA, `w` x `h` texels.
pub struct LedFace {
    pub rgba: Vec<u8>,
    pub w: u32,
    pub h: u32,
}

/// The LEDs as a texture, each `TEXEL` squared with its corners dimmed so it
/// reads as a round dot. With `unlit`, off LEDs show as faint dots on black
/// (the bar itself); without, they are transparent (a strip over the bar).
pub fn led_face(leds: &Leds, unlit: bool) -> LedFace {
    const WEIGHT: [[u8; TEXEL]; TEXEL] = [[110, 235, 110], [235, 255, 235], [110, 235, 110]];
    let (w, h) = (leds.cols * TEXEL, leds.rows * TEXEL);
    let mut rgba = vec![0u8; w * h * 4];
    for y in 0..leds.rows {
        for x in 0..leds.cols {
            let lit = leds.at(x, y);
            for (ty, weights) in WEIGHT.iter().enumerate() {
                for (tx, &weight) in weights.iter().enumerate() {
                    let at = ((y * TEXEL + ty) * w + x * TEXEL + tx) * 4;
                    match lit {
                        Some(c) if unlit => {
                            for i in 0..3 {
                                rgba[at + i] = (c[i] as u32 * weight as u32 / 255) as u8;
                            }
                            rgba[at + 3] = 255;
                        }
                        Some(c) => rgba[at..at + 4].copy_from_slice(&[c[0], c[1], c[2], weight]),
                        None if unlit => {
                            // A faint dot in the middle of the cell.
                            let faint = if tx == 1 && ty == 1 { 22 } else if tx == 1 || ty == 1 { 10 } else { 0 };
                            rgba[at..at + 4].copy_from_slice(&[faint, faint, faint + 2, 255]);
                        }
                        None => {}
                    }
                }
            }
        }
    }
    LedFace { rgba, w: w as u32, h: h as u32 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_matrix_fills_the_width_and_stays_under_twice_the_status_bar() {
        for width in [480u32, 640, 720, 800, 1120] {
            for high in [false, true] {
                let m = Matrix::new(width, high);
                assert_eq!(m.rows, if high { 16 } else { 8 });
                assert!((m.cols as f32 * m.cell_w() - width as f32).abs() < 0.5, "{width} {m:?}");
                assert!(m.cell_w() >= m.cell_h() && m.cell_w() < m.cell_h() * 1.06, "square LEDs: {m:?}");
                assert!(BAR_H <= 2.0 * 24.0);
            }
        }
        assert_eq!(Matrix::new(720, false).k(), 1);
        assert_eq!(Matrix::new(720, true).k(), 2);
        assert!(Matrix::new(10_000, true).cols <= MAX_COLS && Matrix::new(10, false).cols >= 16);
    }

    #[test]
    fn every_printable_ascii_and_the_usual_accents_have_a_glyph() {
        for c in (0x20u8..0x7f).map(|b| b as char).filter(|&c| c != '?') {
            assert_ne!(glyph_of(c), glyph_of('\u{3042}'), "{c:?} would show as ?");
        }
        assert_eq!(glyph_of('a'), glyph_of('A'));
        assert_eq!(glyph_of('é'), glyph_of('E'));
        assert_eq!(glyph_of('Ñ'), glyph_of('N'));
        assert_eq!(glyph_of('’'), glyph_of('\''));
        assert_eq!(glyph_of('ß'), glyph_of('?'), "unknown is a question mark");
        assert_eq!(glyph_of('\u{3042}'), glyph_of('?'));
    }

    #[test]
    fn text_is_six_columns_a_letter_and_doubles_at_high_density() {
        assert_eq!(text_width("", 1), 0);
        assert_eq!(text_width("AB", 1), 11);
        assert_eq!(text_width("AB", 2), 22);
        let m = Matrix::new(720, false);
        let strip = draw_strip(m, "ab", WHITE);
        assert_eq!(strip.cols as i32, text_width("AB", 1) + 2);
        assert!(strip.lit() > 20);
        let high = draw_strip(Matrix::new(720, true), "ab", WHITE);
        assert_eq!(high.rows, 16);
        assert_eq!(high.lit(), strip.lit() * 4, "the same letters, each LED four");
    }

    #[test]
    fn the_spare_row_goes_to_the_side_away_from_the_screens_edge() {
        let rows_of = |bottom: bool| {
            let strip = draw_strip(Matrix::new(720, false).at_bottom(bottom), "E", WHITE);
            (0..8).filter(|&y| (0..strip.cols).any(|x| strip.at(x, y).is_some())).collect::<Vec<_>>()
        };
        assert_eq!(rows_of(false), (1..8).collect::<Vec<_>>(), "at the top: the top row is spare");
        assert_eq!(rows_of(true), (0..7).collect::<Vec<_>>(), "at the bottom: the bottom row is");
        let high = draw_strip(Matrix::new(720, true).at_bottom(true), "E", WHITE);
        let used: Vec<usize> = (0..16).filter(|&y| (0..high.cols).any(|x| high.at(x, y).is_some())).collect();
        assert_eq!((used[0], used[used.len() - 1]), (1, 14), "at High one spare row each side either way");
    }

    #[test]
    fn the_right_side_packs_from_the_edge_and_never_runs_off_the_bar() {
        let right = Right {
            clock: Some("12:34".into()),
            icons: vec![Icon::Moon(true), Icon::Sync(false), Icon::Wifi(2), Icon::Bluetooth],
            battery: Some((72, false)),
        };
        for width in [480u32, 640, 720] {
            for high in [false, true] {
                let m = Matrix::new(width, high);
                let (leds, first) = draw_right(m, &right);
                assert!(first > 0 && first < m.cols as i32 - 40, "{width} {high}: {first}");
                assert!(leds.lit() > 60);
                for y in 0..leds.rows {
                    for x in 0..(first.max(0) as usize) {
                        assert!(leds.at(x, y).is_none(), "lit left of the zone at {x},{y}");
                    }
                    assert!(leds.at(m.cols as usize - 1, y).is_none(), "the margin stays dark");
                }
            }
        }
        // Less on the right leaves more room.
        let m = Matrix::new(720, false);
        assert!(draw_right(m, &Right::default()).1 > draw_right(m, &right).1);
    }

    #[test]
    fn the_battery_fills_with_the_charge_and_changes_colour() {
        let lit_in = |percent, charging| {
            let mut leds = Leds::new(14, 8);
            draw_battery(&mut leds, 1, percent, charging, 1);
            (leds.lit(), (2..9).filter_map(|x| leds.at(x, 2)).next())
        };
        let (full, full_colour) = lit_in(100, false);
        let (half, _) = lit_in(50, false);
        let (empty, _) = lit_in(0, false);
        assert!(full > half && half > empty);
        assert_eq!(full_colour, Some(GREEN));
        assert_eq!(lit_in(10, false).1, Some(RED));
        assert_eq!(lit_in(20, false).1, Some(AMBER));
        assert_eq!(lit_in(60, true).1, Some(CYAN));
    }

    #[test]
    fn a_long_title_waits_slides_to_its_end_waits_and_starts_over() {
        assert_eq!(marquee(5_000, 50, 60, 1), (0, false), "fits: still");
        let (strip, window) = (200, 80);
        assert_eq!(marquee(0, strip, window, 1), (0, true));
        assert_eq!(marquee(1_400, strip, window, 1).0, 0, "waits first");
        let slid = marquee(1_500 + 80 * 40, strip, window, 1).0;
        assert_eq!(slid, 40, "a column every 80 ms");
        let end = marquee(1_500 + 80 * 120 + 100, strip, window, 1).0;
        assert_eq!(end, strip - window, "it stops when the end shows");
        let cycle = 1_500 + 80 * 120 + 1_500;
        assert_eq!(marquee(cycle as u64 + 10, strip, window, 1).0, 0, "and starts over");
        // At High density it moves two columns at a time.
        assert!(marquee(1_500 + 80 * 5, 300, 100, 2).0 % 2 == 0);
        let all: Vec<i32> = (0..600).map(|i| marquee(i * 37, strip, window, 1).0).collect();
        assert!(all.iter().all(|&o| (0..=strip - window).contains(&o)));
    }

    #[test]
    fn the_texture_makes_each_led_a_round_dot_and_a_strip_is_transparent_where_off() {
        let mut leds = Leds::new(2, 2);
        leds.set(0, 0, [200, 100, 50]);
        let bar = led_face(&leds, true);
        assert_eq!((bar.w, bar.h), (6, 6));
        let px = |face: &LedFace, x: usize, y: usize| {
            let at = (y * face.w as usize + x) * 4;
            [face.rgba[at], face.rgba[at + 1], face.rgba[at + 2], face.rgba[at + 3]]
        };
        assert_eq!(px(&bar, 1, 1), [200, 100, 50, 255], "the dot's centre is the colour");
        assert!(px(&bar, 0, 0)[0] < 100, "its corner is dimmed");
        assert!(px(&bar, 4, 4)[0] > 0 && px(&bar, 4, 4)[0] < 40, "an unlit LED is a faint dot");
        assert_eq!(px(&bar, 4, 4)[3], 255, "on an opaque bar");
        let strip = led_face(&leds, false);
        assert_eq!(px(&strip, 1, 1)[3], 255);
        assert_eq!(px(&strip, 4, 4)[3], 0, "transparent where off");
    }

    #[test]
    fn the_icons_fit_their_eight_columns_and_the_wifi_lights_its_rings_by_signal() {
        let lit = |icon: Icon| {
            let mut leds = Leds::new(10, 8);
            icon.draw(&mut leds, 1, 1);
            let bright = (0..10).flat_map(|x| (0..8).map(move |y| (x, y)))
                .filter_map(|(x, y)| leds.at(x, y)).filter(|c| c[0] as u32 + c[1] as u32 + c[2] as u32 > 200).count();
            (leds, bright)
        };
        for icon in [Icon::Wifi(3), Icon::Bluetooth, Icon::Moon(true), Icon::Moon(false), Icon::Sync(true),
                     Icon::Syncthing(true), Icon::Trophy] {
            let (leds, _) = lit(icon);
            assert!(leds.lit() > 8, "{icon:?} draws");
            for y in 0..8 {
                assert!(leds.at(0, y).is_none() && leds.at(9, y).is_none(), "{icon:?} stays in its columns");
            }
        }
        let (zero, one, three) = (lit(Icon::Wifi(0)).1, lit(Icon::Wifi(1)).1, lit(Icon::Wifi(3)).1);
        assert!(zero < one && one < three);
        assert!(lit(Icon::Moon(true)).1 > lit(Icon::Moon(false)).1, "working shows brighter");
    }
}
