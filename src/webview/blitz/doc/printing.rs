//! Render a reader print page on the calling print worker. No UI events or
//! interactive view IDs are needed. Reuse the reader's image policy and tile rasterizer.
use super::*;
use crate::{
    paginate::{self, Measure, Sheet},
    pdf,
};

pub(crate) fn print_pdf(
    html: &str,
    title: &str,
    sheet: Sheet,
    images: bool,
) -> Result<Vec<u8>, String> {
    std::panic::catch_unwind(|| render(html, title, sheet, images))
        .map_err(|_| "Blitz could not lay out the print job".to_string())?
}

fn render(html: &str, title: &str, sheet: Sheet, images: bool) -> Result<Vec<u8>, String> {
    if html.len() > LARGEST {
        return Err("Print page is too large".into());
    }
    let mut width = sheet.layout_width(0.);
    let viewport = |w| {
        let scale = sheet.scale(w);
        Viewport::new(
            (f64::from(w) * scale).round() as u32,
            1,
            scale as f32,
            ColorScheme::Light,
        )
    };
    let loading = Arc::new(AtomicUsize::new(0));
    let gone = Arc::new(AtomicBool::new(false));
    let net = Arc::new(MailNet::new(
        images,
        gone.clone(),
        loading.clone(),
        // A page prints a GIF's first frame: none is played.
        Default::default(),
    ));
    let mut doc = HtmlDocument::from_html(
        html,
        DocumentConfig {
            viewport: Some(viewport(width)),
            net_provider: Some(net.clone()),
            font_ctx: Some(crate::webview::blitz::fonts()),
            ..Default::default()
        },
    );
    if too_big(&doc) {
        net.refuse_held();
        return Err("Print page is too complex".into());
    }
    net.release(&crate::webview::blitz::net::web_fonts(&doc));
    let start = Instant::now();
    loop {
        let settled = loading.load(Ordering::Acquire) == 0;
        doc.resolve_frame(Timestamp::from_duration(start.elapsed()));
        if (settled && loading.load(Ordering::Acquire) == 0)
            || start.elapsed() > Duration::from_secs(8)
        {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    gone.store(true, Ordering::Relaxed);
    let wider = sheet.layout_width(f64::from(content_width(&doc)));
    if wider > width {
        width = wider;
        doc.set_viewport(viewport(width));
        doc.resolve_frame(Timestamp::from_duration(start.elapsed()));
    }
    let page = sheet.page_height(width);
    let scale = doc.viewport().scale_f64();
    let pixels = (f64::from(width) * scale).round() as u32;
    let height = f64::from(measure(&doc));
    if page == 0
        || pixels == 0
        || pixels > 8192
        || !height.is_finite()
        || height > 500. * f64::from(page)
        || f64::from(pixels) * scale * f64::from(page) > 32_000_000.
    {
        return Err("Print job exceeds the supported page size or length".into());
    }
    let mut m = Measure {
        h: height,
        w: f64::from(width),
        ..Default::default()
    };
    for (id, _) in inline_roots(&doc) {
        let (Some(node), Some(rect)) = (doc.get_node(id), doc.get_client_bounding_rect(id)) else {
            continue;
        };
        let Some(text) = node
            .element_data()
            .and_then(|el| el.inline_layout_data.as_ref())
        else {
            continue;
        };
        let layout = node.final_layout();
        let x = rect.x + f64::from(layout.padding.left + layout.border.left);
        let y = rect.y + f64::from(layout.padding.top + layout.border.top + text.block_offset);
        // Parley measures device pixels. Pagination and DOM geometry use CSS pixels.
        let css = |value: f32| f64::from(value / text.layout.scale());
        for line in text.layout.lines() {
            let metrics = line.metrics();
            let top = y + css(metrics.block_min_coord);
            let bottom = y + css(metrics.block_max_coord);
            let Some(label) = text.text.get(line.text_range()) else {
                continue;
            };
            if label.trim().is_empty() || bottom <= top {
                continue;
            }
            m.lines.push([top, bottom]);
            m.words.push((
                x + css(metrics.offset),
                top,
                css(metrics.advance),
                bottom - top,
                bottom - top,
                label.trim_end().to_owned(),
            ));
        }
    }
    let mut stack = vec![doc.root_node().id];
    while let Some(id) = stack.pop() {
        let Some(node) = doc.get_node(id) else {
            continue;
        };
        stack.extend(node.children.iter().copied());
        if node.is_element()
            && let Some(rect) = doc.get_client_bounding_rect(id)
        {
            if node.data.is_element_with_tag_name(&local_name!("img")) {
                m.keep.push([rect.y, rect.y + rect.height]);
            } else if node.data.is_element_with_tag_name(&local_name!("a"))
                && let Some(href) = node.attr(local_name!("href"))
                && crate::webview::leaves_app(href, true)
            {
                m.links
                    .push((rect.x, rect.y, rect.width, rect.height, href.to_owned()));
            }
        }
    }
    let starts = paginate::breaks(&m, page);
    if starts.len() > 500 {
        return Err("Too many printed pages".into());
    }
    let mut pages = Vec::new();
    let mut bytes = 0;
    for (index, &top) in starts.iter().enumerate() {
        let bottom = starts
            .get(index + 1)
            .copied()
            .unwrap_or(height.ceil() as u32)
            .max(top + 1)
            .min(top + page);
        let first = (f64::from(top) * scale).round() as u32;
        let end = (f64::from(bottom) * scale).round() as u32;
        let mut bgra = Vec::with_capacity(((end - first) * pixels * 4) as usize);
        for offset in (first..end).step_by(TILE as usize) {
            let rows = TILE.min(end - offset);
            let scene = record(&mut doc, pixels, rows, offset, scale, Color::WHITE, false);
            bgra.extend(raster(&scene, pixels, rows));
        }
        for p in bgra.as_chunks_mut::<4>().0 {
            p.swap(0, 2);
        }
        let picture = pdf::picture(&bgra, pixels, pixels as usize * 4, end - first);
        bytes += picture.data.len();
        if bytes > 128 << 20 {
            return Err("Print job too large".into());
        }
        pages.push(pdf::page(&m, sheet, width, top, bottom, picture));
    }
    Ok(pdf::document(title, (sheet.width, sheet.height), &pages))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn printable_link_and_multiple_pages() {
        let html = format!(
            "<body><a href='https://example.org'>Reader</a>{}</body>",
            "<p>Text line</p>".repeat(40)
        );
        let pdf = print_pdf(&html, "Test", Sheet::new(300., 400., [0.; 4]), false).unwrap();
        assert!(pdf.starts_with(b"%PDF-"));
        assert!(String::from_utf8_lossy(&pdf).contains("/URI <68747470733A2F2F"));
        assert!(pdf.windows(11).filter(|s| *s == b"/Type /Page").count() > 2);
    }
}
