//! The system's text for the user flows (`flow_tests`), with what it made kept: each line
//! it laid out and each letter it drew, for the next flow that has it. On a Mac they are
//! kept in a file too (`Store`), as each of a run's processes would make most of them again.

use super::*;
use std::path::Path;

/// The system's text; on a Mac, the one that can say what a font is.
#[cfg(target_os = "macos")]
type SystemText = gpui_platform_apple::AppleTextSystem;
#[cfg(not(target_os = "macos"))]
type SystemText = dyn gpui::PlatformTextSystem;

pub(super) fn system_text() -> Arc<dyn gpui::PlatformTextSystem> {
    #[cfg(target_os = "macos")]
    let text = Arc::new(SystemText::new());
    #[cfg(not(target_os = "macos"))]
    let text = gpui_platform::current_platform(true).text_system();
    gpui::PlatformTextSystem::add_fonts(&*text, crate::bundled_fonts())
        .expect("bundled fonts should load");
    Arc::new(KeptText {
        text,
        unloaded: Mutex::default(),
        lines: Mutex::default(),
        store: STORE.as_ref(),
    })
}

/// Writes what this process made that the file did not have beside it, for
/// `scripts/flows.py` to add.
pub(super) fn keep_new_text() {
    let Some(file) = std::env::var_os("NIMBRA_FLOWS_TEXT") else {
        return;
    };
    let new = std::mem::take(&mut *NEW.lock().unwrap_or_else(PoisonError::into_inner));
    if !new.is_empty() {
        let to = Path::new(&file).with_extension(format!("{}.new", std::process::id()));
        std::fs::write(to, new).expect("the new text kept");
    }
}

/// What `make` makes of `from`, which nothing else changes, for a flow; made each time in
/// the other tests.
pub(crate) fn kept(from: &[&[u8]], make: impl FnOnce() -> Option<Vec<u8>>) -> Option<Vec<u8>> {
    let Some(store) = &*STORE else {
        return make();
    };
    let key = bits(&from.concat());
    let stored = store.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(Reader(bytes)) = stored.get(key) {
        return Some(bytes.to_vec());
    }
    drop(stored);
    let made = make()?;
    keep(key, &made);
    Some(made)
}

/// The file, in a run of the flows.
static STORE: LazyLock<Option<Mutex<Store>>> = LazyLock::new(|| {
    let file = std::env::var_os("NIMBRA_FLOWS_TEXT").filter(|_| cfg!(target_os = "macos"));
    file.map(|file| Mutex::new(Store::read(Path::new(&file))))
});

/// What this process made that the file did not have.
static NEW: Mutex<Vec<u8>> = Mutex::new(Vec::new());

/// What the file has: one entry after another, each its key (16 bytes), its length (4) and
/// what it is.
struct Store {
    bytes: Vec<u8>,
    places: Hashed<std::ops::Range<usize>>,
    /// What each font is, by its number: that is only this process's.
    fonts: HashMap<gpui::FontId, u128>,
}

impl Store {
    fn read(file: &Path) -> Self {
        let bytes = std::fs::read(file).unwrap_or_default();
        let mut places = Hashed::with_capacity_and_hasher(bytes.len() / 200, Default::default());
        let mut at = 0;
        while let Some(head) = bytes.get(at..at + 20) {
            let key = u128::from_le_bytes(head[..16].try_into().expect("16 bytes"));
            let len = u32::from_le_bytes(head[16..].try_into().expect("4 bytes")) as usize;
            places.insert(key, at + 20..at + 20 + len);
            at += 20 + len;
        }
        Self {
            bytes,
            places,
            fonts: HashMap::new(),
        }
    }

    fn get(&self, key: u128) -> Option<Reader<'_>> {
        let place = self.places.get(&key)?.clone();
        self.bytes.get(place).map(Reader)
    }
}

fn keep(key: u128, entry: &[u8]) {
    let mut new = NEW.lock().unwrap_or_else(PoisonError::into_inner);
    new.extend_from_slice(&key.to_le_bytes());
    new.extend_from_slice(&(entry.len() as u32).to_le_bytes());
    new.extend_from_slice(entry);
}

/// An entry read from its start.
struct Reader<'a>(&'a [u8]);

impl Reader<'_> {
    fn u32(&mut self) -> Option<u32> {
        let (first, rest) = self.0.split_first_chunk()?;
        self.0 = rest;
        Some(u32::from_le_bytes(*first))
    }

    fn i32(&mut self) -> Option<i32> {
        self.u32().map(|n| n as i32)
    }

    fn pixels(&mut self) -> Option<gpui::Pixels> {
        self.u32().map(|n| gpui::px(f32::from_bits(n)))
    }

    fn text(&mut self) -> Option<&str> {
        let len = self.u32()? as usize;
        let (first, rest) = self.0.split_at_checked(len)?;
        self.0 = rest;
        std::str::from_utf8(first).ok()
    }
}

struct Writer(Vec<u8>);

impl Writer {
    fn u32(&mut self, n: u32) -> &mut Self {
        self.0.extend_from_slice(&n.to_le_bytes());
        self
    }

    fn pixels(&mut self, n: gpui::Pixels) -> &mut Self {
        self.u32(f32::from(n).to_bits())
    }

    fn text(&mut self, text: &str) -> &mut Self {
        self.u32(text.len() as u32);
        self.0.extend_from_slice(text.as_bytes());
        self
    }
}

/// A font the file's lines are set in that the system has not loaded: it takes longer than
/// a flow (Chinese, Japanese and Korean ones), and is only needed to draw a new letter.
struct Unloaded {
    name: String,
    /// A line that has it: laid out, it has the system load it.
    line: (String, gpui::Pixels, Vec<gpui::FontRun>),
}

struct KeptText {
    text: Arc<SystemText>,
    /// Those by the number they go by here, from the last there is.
    unloaded: Mutex<Vec<Unloaded>>,
    lines: Mutex<Hashed<gpui::LineLayout>>,
    store: Option<&'static Mutex<Store>>,
}

impl KeptText {
    fn store(&self) -> Option<std::sync::MutexGuard<'_, Store>> {
        let store = self.store.as_ref()?;
        Some(store.lock().unwrap_or_else(PoisonError::into_inner))
    }

    fn unloaded(&self) -> std::sync::MutexGuard<'_, Vec<Unloaded>> {
        self.unloaded.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The font of a stored line's run.
    fn stored_font(
        &self,
        name: &str,
        line: (&str, gpui::Pixels, &[gpui::FontRun]),
    ) -> gpui::FontId {
        let mut unloaded = self.unloaded();
        // The same number from then on, also once loaded.
        if let Some(n) = unloaded.iter().position(|font| font.name == name) {
            return gpui::FontId(usize::MAX - n);
        }
        if let Some(font) = self.named(name) {
            return font;
        }
        unloaded.push(Unloaded {
            name: name.into(),
            line: (line.0.into(), line.1, line.2.to_vec()),
        });
        gpui::FontId(usize::MAX - (unloaded.len() - 1))
    }

    /// The system's number for the font, loaded if it was not.
    fn loaded(&self, font: gpui::FontId) -> gpui::FontId {
        let unloaded = self.unloaded();
        let Some(Unloaded { name, line }) = unloaded.get(usize::MAX - font.0) else {
            return font;
        };
        if self.named(name).is_none() {
            let (text, size, runs) = line;
            gpui::PlatformTextSystem::layout_line(&*self.text, text, *size, runs);
        }
        self.named(name).expect("the line's own font")
    }

    fn loaded_glyph(&self, glyph: &gpui::RenderGlyphParams) -> gpui::RenderGlyphParams {
        gpui::RenderGlyphParams {
            font_id: self.loaded(glyph.font_id),
            ..glyph.clone()
        }
    }

    /// The font's own name, which says what it draws; none where the system is not asked.
    fn name_of(&self, font: gpui::FontId) -> Option<String> {
        if let Some(font) = self.unloaded().get(usize::MAX - font.0) {
            return Some(font.name.clone());
        }
        #[cfg(target_os = "macos")]
        return self.text.font_name(font);
        #[cfg(not(target_os = "macos"))]
        return None::<String>.filter(|_| font.0 > 0);
    }

    fn named(&self, name: &str) -> Option<gpui::FontId> {
        #[cfg(target_os = "macos")]
        return self.text.font_named(name);
        #[cfg(not(target_os = "macos"))]
        return None.filter(|_| !name.is_empty());
    }

    /// A line's key in the file: its text, and the fonts asked for, as they were asked for.
    fn line_key(&self, text: &str, size: gpui::Pixels, runs: &[gpui::FontRun]) -> Option<u128> {
        let store = self.store()?;
        let mut key = Writer(b"line".to_vec());
        key.pixels(size).text(text);
        for run in runs {
            key.u32(run.len as u32);
            let font = store.fonts.get(&run.font_id)?;
            key.0.extend_from_slice(&font.to_le_bytes());
        }
        Some(bits(&key.0))
    }

    /// The line as the file has it.
    fn stored_line(
        &self,
        key: u128,
        line: (&str, gpui::Pixels, &[gpui::FontRun]),
    ) -> Option<gpui::LineLayout> {
        let store = self.store()?;
        let mut from = store.get(key)?;
        let (font_size, width) = (from.pixels()?, from.pixels()?);
        let (ascent, descent) = (from.pixels()?, from.pixels()?);
        let len = from.u32()? as usize;
        let mut runs = Vec::new();
        for _ in 0..from.u32()? {
            let font_id = self.stored_font(from.text()?, line);
            let glyphs = (0..from.u32()?).map(|_| {
                Some(gpui::ShapedGlyph {
                    id: gpui::GlyphId(from.u32()?),
                    position: gpui::point(from.pixels()?, from.pixels()?),
                    index: from.u32()? as usize,
                    is_emoji: from.u32()? == 1,
                })
            });
            let glyphs = glyphs.collect::<Option<Vec<_>>>()?;
            runs.push(gpui::ShapedRun {
                font_id,
                glyphs: gpui::ShapedGlyphs::from_vec(glyphs),
            });
        }
        Some(gpui::LineLayout {
            font_size,
            width,
            ascent,
            descent,
            runs,
            len,
        })
    }

    fn keep_line(&self, key: u128, line: &gpui::LineLayout) -> Option<()> {
        let mut to = Writer(Vec::new());
        to.pixels(line.font_size).pixels(line.width);
        to.pixels(line.ascent).pixels(line.descent);
        to.u32(line.len as u32).u32(line.runs.len() as u32);
        for run in &line.runs {
            to.text(&self.name_of(run.font_id)?);
            to.u32(run.glyphs.len() as u32);
            for glyph in run.glyphs.iter() {
                to.u32(glyph.id.0);
                to.pixels(glyph.position.x).pixels(glyph.position.y);
                to.u32(glyph.index as u32).u32(u32::from(glyph.is_emoji));
            }
        }
        keep(key, &to.0);
        Some(())
    }

    /// A letter's key in the file, for its place (`bounds`) or its pixels.
    fn glyph_key(&self, of: &[u8], glyph: &gpui::RenderGlyphParams) -> Option<u128> {
        self.store.as_ref()?;
        let mut key = Writer(of.to_vec());
        key.text(&self.name_of(glyph.font_id)?);
        key.u32(glyph.glyph_id.0).pixels(glyph.font_size);
        key.u32(glyph.scale_factor.to_bits());
        let variant = glyph.subpixel_variant;
        key.0.extend([
            variant.x,
            variant.y,
            u8::from(glyph.is_emoji),
            u8::from(glyph.subpixel_rendering),
            glyph.dilation,
        ]);
        Some(bits(&key.0))
    }
}

impl gpui::PlatformTextSystem for KeptText {
    fn add_fonts(&self, fonts: Vec<Cow<'static, [u8]>>) -> anyhow::Result<()> {
        self.text.add_fonts(fonts)
    }

    fn set_missing_glyph_sink(&self, sink: Option<Arc<dyn gpui::MissingGlyphSink>>) {
        self.text.set_missing_glyph_sink(sink);
    }

    fn all_font_names(&self) -> Vec<String> {
        self.text.all_font_names()
    }

    fn font_id(&self, font: &gpui::Font) -> anyhow::Result<gpui::FontId> {
        let id = self.text.font_id(font)?;
        if let Some(mut store) = self.store() {
            store
                .fonts
                .entry(id)
                .or_insert_with(|| bits(format!("{font:?}").as_bytes()));
        }
        Ok(id)
    }

    fn prewarm_fonts(&self, fonts: &[gpui::FontId]) {
        self.text.prewarm_fonts(fonts);
    }

    fn font_metrics(&self, font: gpui::FontId) -> gpui::FontMetrics {
        let key = self.store.as_ref().and_then(|_| {
            let mut key = Writer(b"metrics".to_vec());
            key.text(&self.name_of(font)?);
            Some(bits(&key.0))
        });
        let stored = key.and_then(|key| {
            let store = self.store()?;
            let mut from = store.get(key)?;
            let units_per_em = from.u32()?;
            let mut next = || from.pixels().map(f32::from);
            Some(gpui::FontMetrics {
                units_per_em,
                ascent: next()?,
                descent: next()?,
                line_gap: next()?,
                underline_position: next()?,
                underline_thickness: next()?,
                cap_height: next()?,
                x_height: next()?,
                bounding_box: gpui::Bounds {
                    origin: gpui::point(next()?, next()?),
                    size: gpui::size(next()?, next()?),
                },
            })
        });
        if let Some(metrics) = stored {
            return metrics;
        }
        let metrics = self.text.font_metrics(self.loaded(font));
        if let Some(key) = key {
            let around = metrics.bounding_box;
            let mut to = Writer(Vec::new());
            to.u32(metrics.units_per_em);
            for n in [
                metrics.ascent,
                metrics.descent,
                metrics.line_gap,
                metrics.underline_position,
                metrics.underline_thickness,
                metrics.cap_height,
                metrics.x_height,
                around.origin.x,
                around.origin.y,
                around.size.width,
                around.size.height,
            ] {
                to.u32(n.to_bits());
            }
            keep(key, &to.0);
        }
        metrics
    }

    fn typographic_bounds(
        &self,
        font: gpui::FontId,
        glyph: gpui::GlyphId,
    ) -> anyhow::Result<gpui::Bounds<f32>> {
        self.text.typographic_bounds(self.loaded(font), glyph)
    }

    fn advance(&self, font: gpui::FontId, glyph: gpui::GlyphId) -> anyhow::Result<gpui::Size<f32>> {
        self.text.advance(self.loaded(font), glyph)
    }

    fn glyph_for_char(&self, font: gpui::FontId, c: char) -> Option<gpui::GlyphId> {
        self.text.glyph_for_char(self.loaded(font), c)
    }

    fn glyph_raster_bounds(
        &self,
        glyph: &gpui::RenderGlyphParams,
    ) -> anyhow::Result<gpui::Bounds<gpui::DevicePixels>> {
        let key = self.glyph_key(b"bounds", glyph);
        let stored = key.and_then(|key| {
            let store = self.store()?;
            let mut from = store.get(key)?;
            let mut next = || from.i32().map(gpui::DevicePixels);
            Some(gpui::Bounds {
                origin: gpui::point(next()?, next()?),
                size: gpui::size(next()?, next()?),
            })
        });
        if let Some(bounds) = stored {
            return Ok(bounds);
        }
        let bounds = self.text.glyph_raster_bounds(&self.loaded_glyph(glyph))?;
        if let Some(key) = key {
            let mut to = Writer(Vec::new());
            to.u32(bounds.origin.x.0 as u32)
                .u32(bounds.origin.y.0 as u32);
            to.u32(bounds.size.width.0 as u32)
                .u32(bounds.size.height.0 as u32);
            keep(key, &to.0);
        }
        Ok(bounds)
    }

    fn rasterize_glyph(
        &self,
        glyph: &gpui::RenderGlyphParams,
        bounds: gpui::Bounds<gpui::DevicePixels>,
    ) -> anyhow::Result<(gpui::Size<gpui::DevicePixels>, Vec<u8>)> {
        let key = self.glyph_key(b"pixels", glyph);
        let stored = key.and_then(|key| {
            let store = self.store()?;
            let mut from = store.get(key)?;
            let mut next = || from.i32().map(gpui::DevicePixels);
            let size = gpui::size(next()?, next()?);
            Some((size, from.0.to_vec()))
        });
        if let Some(stored) = stored {
            return Ok(stored);
        }
        let (size, pixels) = self
            .text
            .rasterize_glyph(&self.loaded_glyph(glyph), bounds)?;
        if let Some(key) = key {
            let mut to = Writer(Vec::new());
            to.u32(size.width.0 as u32).u32(size.height.0 as u32);
            to.0.extend_from_slice(&pixels);
            keep(key, &to.0);
        }
        Ok((size, pixels))
    }

    fn layout_line(
        &self,
        text: &str,
        size: gpui::Pixels,
        runs: &[gpui::FontRun],
    ) -> gpui::LineLayout {
        let mut key = Vec::with_capacity(text.len() + 16 * runs.len() + 8);
        for run in runs {
            key.extend_from_slice(&run.len.to_le_bytes());
            key.extend_from_slice(&run.font_id.0.to_le_bytes());
        }
        key.extend_from_slice(&f32::from(size).to_le_bytes());
        key.extend_from_slice(text.as_bytes());
        let key = bits(&key);
        let lines = || self.lines.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(line) = lines().get(&key) {
            return line.clone();
        }
        let stored = self.line_key(text, size, runs);
        let line = stored
            .and_then(|stored| self.stored_line(stored, (text, size, runs)))
            .unwrap_or_else(|| {
                let line = self.text.layout_line(text, size, runs);
                if let Some(stored) = stored {
                    self.keep_line(stored, &line);
                }
                line
            });
        lines().insert(key, line.clone());
        line
    }

    fn recommended_rendering_mode(
        &self,
        font: gpui::FontId,
        size: gpui::Pixels,
    ) -> gpui::TextRenderingMode {
        self.text.recommended_rendering_mode(font, size)
    }

    fn glyph_dilation_for_color(&self, color: gpui::Hsla) -> u8 {
        self.text.glyph_dilation_for_color(color)
    }
}
