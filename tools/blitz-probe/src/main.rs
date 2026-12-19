//! Blitz reader spike: renders HTML email files to PNG the way Nimbra's Blitz reader would,
//! and prints how long each step takes.
//!
//!     blitz-probe [--width CSS_PX] [--scale F] [--dark] [--check-tiles] [--out DIR] FILE.html...
//!
//! Each email is wrapped like `webview::document_with` wraps it (Nimbra's defaults, no
//! remote anything), laid out at the width, and painted in 256-device-pixel tiles, as the
//! app paints them. `--check-tiles` also paints it in one piece and counts the pixels where
//! the tiles differ (seams).

use std::path::{Path, PathBuf};
use std::time::Instant;

use anyrender::{AntiAliasing, PaintScene as _, render_to_buffer};
use anyrender_vello_cpu::VelloCpuImageRenderer;
use blitz_dom::{DocumentConfig, util::Color};
use blitz_html::HtmlDocument;
use blitz_paint::paint_scene;
use blitz_traits::net::{NetHandler, NetProvider, Request};
use blitz_traits::shell::{ColorScheme, Viewport};
use kurbo::Rect;
use peniko::Fill;

/// The tile height the app paints in, in device pixels (`webview::wpe::TILE`).
const TILE: u32 = 256;

/// Nimbra's `webview::DEFAULTS` (src/webview/mod.rs), kept in step by hand.
const DEFAULTS: &str = ":where(html){font:14px/1.5 Geist,-apple-system,BlinkMacSystemFont,'Helvetica Neue',Arial,sans-serif}\
html{padding:20px!important}body{margin:0!important}:where(body){display:flow-root}\
:where(pre,code,tt){font-family:ui-monospace,SFMono-Regular,Menlo,monospace;font-size:0.92em}";

struct Options {
    width: u32,
    scale: f32,
    dark: bool,
    out: PathBuf,
    check_tiles: bool,
    files: Vec<PathBuf>,
}

fn options() -> Options {
    let mut o = Options {
        width: 720,
        scale: 2.0,
        dark: false,
        out: PathBuf::from("blitz-out"),
        check_tiles: false,
        files: Vec::new(),
    };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--width" => o.width = args.next().and_then(|v| v.parse().ok()).expect("--width N"),
            "--scale" => o.scale = args.next().and_then(|v| v.parse().ok()).expect("--scale F"),
            "--dark" => o.dark = true,
            "--check-tiles" => o.check_tiles = true,
            "--out" => o.out = args.next().expect("--out DIR").into(),
            _ => o.files.push(arg.into()),
        }
    }
    o
}

/// The page Nimbra builds around an email body (`webview::document_with`, minus its
/// bundled font and the policy `<meta>`, which Blitz has no use for: it runs no script and
/// fetches only through the provider).
fn document(body: &str) -> String {
    format!("<!doctype html><meta charset=\"utf-8\"><style>{DEFAULTS}</style>{body}")
}

fn ms(since: Instant) -> f64 {
    since.elapsed().as_secs_f64() * 1000.0
}

/// What the reader's provider will do at least: `data:` answered from the URL, everything
/// else refused. Every request gets an answer: Blitz waits for a stylesheet it never hears
/// back about, and paints nothing until then.
struct MailNet;

impl NetProvider for MailNet {
    fn fetch(&self, _doc_id: usize, request: Request, handler: Box<dyn NetHandler>) {
        let url = request.url.to_string();
        if request.url.scheme() == "data" {
            if let Ok(decoded) = data_url::DataUrl::process(&url).and_then(|d| {
                d.decode_to_vec().map_err(|_| data_url::DataUrlError::NotADataUrl)
            }) {
                let bytes = decoded.0;
                return handler.bytes(url.clone(), bytes.into());
            }
        }
        if std::env::var_os("PROBE_DEBUG").is_some() {
            eprintln!("  refused {}", &url[..url.len().min(80)]);
        }
        handler.error(url, "refused".into());
    }
}

/// Paints `height` device rows of the document from row `y` down.
fn paint(doc: &mut HtmlDocument, width: u32, height: u32, y: u32) -> Vec<u8> {
    render_to_buffer::<VelloCpuImageRenderer, _>(
        |scene| {
            scene.fill(
                Fill::NonZero,
                Default::default(),
                Color::WHITE,
                Default::default(),
                &Rect::new(0.0, 0.0, width as f64, height as f64),
                AntiAliasing::Enabled,
            );
            // `paint_scene`'s offsets place the page in the surface; the part painted is
            // chosen by the viewport's scroll, in CSS pixels.
            let scale = doc.as_ref().viewport().scale_f64();
            doc.as_mut()
                .set_viewport_scroll(blitz_dom::Point { x: 0.0, y: y as f64 / scale });
            paint_scene(scene, doc.as_mut(), 1.0, width, height, 0, 0);
        },
        width,
        height,
    )
}

/// How tall the email is in CSS pixels, as Nimbra's `MEASURE` asks the page: the body's
/// bottom plus the page's bottom padding, or the content's own overflow when it runs past.
fn measure(doc: &HtmlDocument) -> f32 {
    let base = doc.as_ref();
    let root = base.root_element();
    let html = root.final_layout();
    let body = root
        .children
        .iter()
        .filter_map(|id| base.get_node(*id))
        .find(|n| n.data.is_element_with_tag_name(&blitz_dom::local_name!("body")));
    let body_bottom = body.map_or(0.0, |b| {
        let l = b.final_layout();
        l.location.y + l.size.height.max(l.scroll_height())
    });
    // A page that runs past its body (`html, body { height: 100% }` with more content, as
    // Cerberus has it) is as tall as its lowest box, as `scrollHeight` is in a browser.
    let mut lowest = 0.0f64;
    let mut stack = vec![root.id];
    while let Some(id) = stack.pop() {
        let Some(node) = base.get_node(id) else { continue };
        if node.is_element() && id != root.id {
            if let Some(rect) = base.get_client_bounding_rect(id) {
                lowest = lowest.max(rect.y + rect.height);
            }
        }
        stack.extend(node.children.iter().copied());
    }
    if std::env::var_os("PROBE_DEBUG").is_some() {
        eprintln!(
            "  html size={:?} padding={:?} body_bottom={body_bottom} lowest={lowest}",
            html.size, html.padding
        );
    }
    (body_bottom + html.padding.bottom + html.border.bottom)
        .max(lowest as f32 + html.padding.bottom)
        .max(html.scroll_height())
}

fn render(path: &Path, o: &Options) -> Result<(), String> {
    let body = std::fs::read(path).map_err(|e| e.to_string())?;
    let body = String::from_utf8_lossy(&body);
    let total = Instant::now();

    let t = Instant::now();
    let device_width = (o.width as f32 * o.scale).round() as u32;
    let scheme = if o.dark { ColorScheme::Dark } else { ColorScheme::Light };
    let mut doc = HtmlDocument::from_html(
        &document(&body),
        DocumentConfig {
            viewport: Some(Viewport::new(
                device_width,
                (800.0 * o.scale) as u32,
                o.scale,
                scheme,
            )),
            net_provider: Some(std::sync::Arc::new(MailNet)),
            ..Default::default()
        },
    );
    let parse = ms(t);

    let t = Instant::now();
    doc.as_mut().resolve_at_time_origin();
    // data: images arrive through the provider during the first pass; lay them out.
    doc.as_mut().resolve_at_time_origin();
    let layout = ms(t);

    let css_height = measure(&doc);
    let device_height = ((css_height * o.scale).ceil() as u32).max(1);

    let t = Instant::now();
    let mut pixels = Vec::with_capacity((device_width * device_height * 4) as usize);
    let tiles = device_height.div_ceil(TILE);
    for tile in 0..tiles {
        let top = tile * TILE;
        let rows = TILE.min(device_height - top);
        pixels.extend(paint(&mut doc, device_width, rows, top));
    }
    let paint_ms = ms(t);

    let mut seams = String::new();
    if o.check_tiles {
        let whole = paint(&mut doc, device_width, device_height, 0);
        let differ = whole
            .chunks_exact(4)
            .zip(pixels.chunks_exact(4))
            .filter(|(a, b)| a.iter().zip(b.iter()).any(|(x, y)| x.abs_diff(*y) > 8))
            .count();
        seams = format!(" seams:{differ}px");
    }

    std::fs::create_dir_all(&o.out).map_err(|e| e.to_string())?;
    let name = format!(
        "{}-{}w-{}x{}.png",
        path.file_stem().unwrap_or_default().to_string_lossy(),
        o.width,
        o.scale,
        if o.dark { "-dark" } else { "" }
    );
    image::save_buffer(
        o.out.join(name),
        &pixels,
        device_width,
        device_height,
        image::ColorType::Rgba8,
    )
    .map_err(|e| e.to_string())?;

    println!(
        "{:<36} h={:>6.0}css parse={:>6.1}ms layout={:>7.1}ms paint={:>7.1}ms ({} tiles) total={:>7.1}ms{seams}",
        path.file_name().unwrap_or_default().to_string_lossy(),
        css_height,
        parse,
        layout,
        paint_ms,
        tiles,
        ms(total),
    );
    Ok(())
}

fn main() {
    let o = options();
    if o.files.is_empty() {
        eprintln!(
            "usage: blitz-probe [--width N] [--scale F] [--dark] [--check-tiles] [--out DIR] FILE.html..."
        );
        std::process::exit(2);
    }
    let mut failed = 0;
    for file in &o.files {
        // A panic in Blitz on one email must not end the run: the app will isolate it too.
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| render(file, &o))) {
            Ok(Ok(())) => {}
            Ok(Err(e)) => {
                failed += 1;
                println!("{:<36} ERROR {e}", file.display());
            }
            Err(_) => {
                failed += 1;
                println!("{:<36} PANIC", file.display());
            }
        }
    }
    if failed > 0 {
        std::process::exit(1);
    }
}
