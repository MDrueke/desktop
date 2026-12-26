//! The print page as a PDF: loaded into a headless WPE web view of its own
//! (`wpe_print.c`), measured (`measure.js`), broken into pages (`paginate`), photographed
//! page by page at 300 dpi and written out (`pdf`).
//!
//! WPE has no print operation, no print-to-PDF and no paginated drawing (2.54's API has
//! none, and its web process has no `DrawPagesForPrinting`), so the pages are WebKit's own
//! drawing of the page, as pictures, with the text laid over them invisibly so it can still
//! be selected, searched and copied.
//!
//! Every WPE call runs on WPE's GLib thread, through `run`; this side only waits for the
//! answers, so it runs on any executor.

use std::ffi::{CStr, CString, c_char, c_int, c_void};

use futures::channel::oneshot;

use super::paginate::{self, Measure, Sheet};
use super::pdf;

/// `wpe_print.c`'s functions, from the WPE shared object.
pub struct Fns {
    pub new: unsafe extern "C" fn(scale: f64, width: c_int, height: c_int) -> *mut c_void,
    pub resize: unsafe extern "C" fn(view: *mut c_void, width: c_int, height: c_int, scale: f64),
    pub load:
        unsafe extern "C" fn(view: *mut c_void, html: *const c_char, done: Done, ctx: *mut c_void),
    pub eval: unsafe extern "C" fn(
        view: *mut c_void,
        script: *const c_char,
        done: Done,
        ctx: *mut c_void,
    ),
    pub snapshot: unsafe extern "C" fn(view: *mut c_void, done: Done, ctx: *mut c_void),
    pub wait: unsafe extern "C" fn(view: *mut c_void, ms: c_int, done: Done, ctx: *mut c_void),
    pub free: unsafe extern "C" fn(view: *mut c_void),
}

impl Fns {
    /// Every function, from what `symbol` finds under its name in the shared object.
    #[allow(clippy::missing_transmute_annotations)] // each field's type says it
    pub fn find(symbol: impl Fn(&str) -> Result<*mut c_void, String>) -> Result<Self, String> {
        // SAFETY: each is of its field's type in `wpe_print.c`.
        Ok(unsafe {
            Fns {
                new: std::mem::transmute(symbol("nimbra_print_new")?),
                resize: std::mem::transmute(symbol("nimbra_print_resize")?),
                load: std::mem::transmute(symbol("nimbra_print_load")?),
                eval: std::mem::transmute(symbol("nimbra_print_eval")?),
                snapshot: std::mem::transmute(symbol("nimbra_print_snapshot")?),
                wait: std::mem::transmute(symbol("nimbra_print_wait")?),
                free: std::mem::transmute(symbol("nimbra_print_free")?),
            }
        })
    }
}

/// `nimbra_print_done`.
pub type Done = unsafe extern "C" fn(
    ctx: *mut c_void,
    error: *const c_char,
    text: *const c_char,
    pixels: *const u8,
    width: c_int,
    height: c_int,
    stride: c_int,
);

/// Runs a closure on WPE's GLib thread; false when WPE cannot run (the closure is then
/// dropped unrun).
pub type Run = fn(Box<dyn FnOnce() + Send>) -> bool;

/// What a request answers.
enum Answer {
    Nothing,
    Text(String),
    Bitmap(Bitmap),
}

/// A snapshot: premultiplied BGRA rows `stride` bytes apart.
struct Bitmap {
    width: u32,
    height: u32,
    stride: usize,
    bgra: Vec<u8>,
}

type Reply = oneshot::Sender<Result<Answer, String>>;

unsafe extern "C" fn done(
    ctx: *mut c_void,
    error: *const c_char,
    text: *const c_char,
    pixels: *const u8,
    width: c_int,
    height: c_int,
    stride: c_int,
) {
    // SAFETY: `ctx` is the `Box<Reply>` a request leaked for this one call.
    let reply = unsafe { Box::from_raw(ctx as *mut Reply) };
    let string = |p: *const c_char| unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned();
    let answer = if !error.is_null() {
        Err(string(error))
    } else if !text.is_null() {
        Ok(Answer::Text(string(text)))
    } else if !pixels.is_null() && width > 0 && height > 0 && stride >= width * 4 {
        let (w, h, stride) = (width as u32, height as u32, stride as usize);
        // SAFETY: the C side checked the snapshot holds `stride * height` bytes.
        let bgra = unsafe { std::slice::from_raw_parts(pixels, stride * h as usize) }.to_vec();
        Ok(Answer::Bitmap(Bitmap {
            width: w,
            height: h,
            stride,
            bgra,
        }))
    } else {
        Ok(Answer::Nothing)
    };
    let _ = reply.send(answer);
}

/// The headless view, owned on WPE's thread and freed there.
struct View {
    fns: &'static Fns,
    run: Run,
    handle: usize,
}

impl View {
    async fn new(
        fns: &'static Fns,
        run: Run,
        width: u32,
        height: u32,
        scale: f64,
    ) -> Result<View, String> {
        let (tx, rx) = oneshot::channel();
        let started = run(Box::new(move || {
            // SAFETY: on WPE's thread, as `wpe_print.c` needs.
            let handle = unsafe { (fns.new)(scale, width as c_int, height as c_int) } as usize;
            let _ = tx.send(handle);
        }));
        if !started {
            return Err("WPE is not available".into());
        }
        match rx.await {
            Ok(handle) if handle != 0 => Ok(View { fns, run, handle }),
            _ => Err("no headless web view".into()),
        }
    }

    /// Sends one request, with `call` given the view and the reply's context.
    async fn ask(
        &self,
        call: impl FnOnce(&'static Fns, *mut c_void, *mut c_void) + Send + 'static,
    ) -> Result<Answer, String> {
        let (tx, rx) = oneshot::channel::<Result<Answer, String>>();
        let reply: Box<Reply> = Box::new(tx);
        let (fns, handle) = (self.fns, self.handle);
        // The reply is leaked only once on WPE's thread: a closure dropped unrun drops it,
        // and the wait below ends.
        let started = (self.run)(Box::new(move || {
            call(
                fns,
                handle as *mut c_void,
                Box::into_raw(reply) as *mut c_void,
            );
        }));
        if !started {
            return Err("WPE is not available".into());
        }
        rx.await.map_err(|_| "WPE went away".to_string())?
    }

    async fn load(&self, html: &str) -> Result<(), String> {
        let html = CString::new(html.replace('\0', "")).map_err(|e| e.to_string())?;
        self.ask(move |fns, view, ctx| unsafe { (fns.load)(view, html.as_ptr(), done, ctx) })
            .await
            .map(|_| ())
    }

    async fn eval(&self, script: &str) -> Result<String, String> {
        let script = CString::new(script).map_err(|e| e.to_string())?;
        match self
            .ask(move |fns, view, ctx| unsafe { (fns.eval)(view, script.as_ptr(), done, ctx) })
            .await?
        {
            Answer::Text(text) => Ok(text),
            _ => Ok(String::new()),
        }
    }

    async fn snapshot(&self) -> Result<Bitmap, String> {
        match self
            .ask(|fns, view, ctx| unsafe { (fns.snapshot)(view, done, ctx) })
            .await?
        {
            Answer::Bitmap(bitmap) => Ok(bitmap),
            _ => Err("no snapshot".into()),
        }
    }

    async fn wait(&self, ms: u32) {
        let _ = self
            .ask(move |fns, view, ctx| unsafe { (fns.wait)(view, ms as c_int, done, ctx) })
            .await;
    }

    /// Resizes and rescales, and waits until the page has the new size.
    async fn resize(&self, width: u32, height: u32, scale: f64) -> Result<(), String> {
        let (fns, handle) = (self.fns, self.handle);
        (self.run)(Box::new(move || unsafe {
            (fns.resize)(
                handle as *mut c_void,
                width as c_int,
                height as c_int,
                scale,
            )
        }));
        for _ in 0..100 {
            if self
                .eval("String(innerWidth)+' '+String(innerHeight)")
                .await?
                == format!("{width} {height}")
            {
                return Ok(());
            }
            self.wait(10).await;
        }
        Err("the view did not take its size".into())
    }
}

impl Drop for View {
    fn drop(&mut self) {
        let (fns, handle) = (self.fns, self.handle);
        (self.run)(Box::new(move || unsafe {
            (fns.free)(handle as *mut c_void)
        }));
    }
}

/// Gives emails their shadow roots where the page's declarative ones were not attached
/// (as `print::READY` does), then answers "1" once its fonts and every picture have
/// arrived (or failed), "" before. Fixed text; the page's own scripts never run.
const SETTLED: &str = "(function(){if(document.readyState!=='complete')return '';\
document.querySelectorAll('template[shadowrootmode]').forEach(function(t){var h=t.parentNode;\
if(h&&!h.shadowRoot){h.attachShadow({mode:'open'}).appendChild(t.content);}t.remove();});\
var roots=[document],done=document.fonts.status==='loaded';\
while(roots.length){var r=roots.pop();r.querySelectorAll('*').forEach(function(e){\
if(e.shadowRoot)roots.push(e.shadowRoot);if(e.tagName==='IMG'&&!e.complete)done=false;});}\
return done?'1':'';})()";

const MEASURE: &str = include_str!("measure.js");

/// How long the page's pictures may take to arrive before it prints without them.
const PATIENCE_MS: u32 = 8000;

/// The print page `html` (`print::document`) as a PDF on `sheet`, titled `title`.
pub async fn render(
    fns: &'static Fns,
    run: Run,
    html: &str,
    title: &str,
    sheet: Sheet,
) -> Result<Vec<u8>, String> {
    let mut width = sheet.layout_width(0.0);
    let mut page = sheet.page_height(width);
    let view = View::new(fns, run, width, page, sheet.scale(width)).await?;
    view.load(html).await?;
    let mut waited = 0;
    while view.eval(SETTLED).await? != "1" && waited < PATIENCE_MS {
        view.wait(100).await;
        waited += 100;
    }
    let mut measure: Measure = parse(&view.eval(MEASURE).await?)?;
    // A wide email: laid out wider, to be shrunk onto the paper.
    let wider = sheet.layout_width(measure.w);
    if wider > width {
        width = wider;
        page = sheet.page_height(width);
        view.resize(width, page, sheet.scale(width)).await?;
        measure = parse(&view.eval(MEASURE).await?)?;
    }
    let starts = paginate::breaks(&measure, page);
    // Room below the last page, so every page can be scrolled to the top of the view.
    view.eval(&format!(
        "document.documentElement.style.paddingBottom='{page}px';''"
    ))
    .await?;
    // Points per CSS pixel.
    let k = sheet.content_width() / f64::from(width);
    let mut pages = Vec::with_capacity(starts.len());
    for (i, &top) in starts.iter().enumerate() {
        let bottom = starts
            .get(i + 1)
            .copied()
            .unwrap_or_else(|| (measure.h.ceil() as u32).max(top + 1))
            .min(top + page);
        let at = view
            .eval(&format!(
                "window.scrollTo(0,{top});String(Math.round(scrollY))"
            ))
            .await?;
        if at != top.to_string() {
            return Err(format!("page {} scrolled to {at}, not {top}", i + 1));
        }
        let bitmap = view.snapshot().await?;
        // The page's part of the view (all of it but on the last page and above a break).
        let rows =
            (f64::from(bitmap.height) * f64::from(bottom - top) / f64::from(page)).round() as u32;
        let rows = rows.min(bitmap.height);
        let picture = pdf::picture(&bitmap.bgra, bitmap.width, bitmap.stride, rows);
        drop(bitmap);
        let (top_px, bottom_px) = (f64::from(top), f64::from(bottom));
        let place = |x: f64, y: f64, w: f64, h: f64| pdf::Rect {
            x: sheet.left + x * k,
            y: sheet.top + (y - top_px) * k,
            w: w * k,
            h: h * k,
        };
        let words = measure
            .words
            .iter()
            .filter(|(x, y, _, h, _, _)| {
                let middle = y + h / 2.0;
                middle >= top_px && middle < bottom_px && *x < f64::from(width)
            })
            .map(|(x, y, w, h, _, text)| (place(*x, *y, *w, *h), text.clone()))
            .collect();
        let links = measure
            .links
            .iter()
            .filter(|(_, y, _, h, _)| {
                let middle = y + h / 2.0;
                middle >= top_px && middle < bottom_px
            })
            .map(|(x, y, w, h, uri)| (place(*x, *y, *w, *h), uri.clone()))
            .collect();
        pages.push(pdf::Page {
            at: pdf::Rect {
                x: sheet.left,
                y: sheet.top,
                w: f64::from(width) * k,
                h: f64::from(bottom - top) * k,
            },
            picture,
            words,
            links,
        });
    }
    drop(view);
    Ok(pdf::document(title, (sheet.width, sheet.height), &pages))
}

fn parse(json: &str) -> Result<Measure, String> {
    serde_json::from_str(json).map_err(|e| format!("measure: {e}"))
}
