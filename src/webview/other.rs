//! No web view on this platform yet: the app keeps its own reader, and every call does
//! nothing. See `super`.

/// No web view on this platform yet; the app keeps the native reader.
pub struct HtmlView;

/// What `snapshot` answers in (it never does).
pub const SNAPSHOT_FORMAT: image::ImageFormat = image::ImageFormat::Png;

/// No view, so nothing to run ahead.
pub const MOVES_AHEAD_WHILE_SCROLLING: bool = false;

/// The tallest email (points) a picture is taken of (`MailViews::take_snapshots`): short
/// ones only, for memory; they only stand in while a message opens or folds.
pub const TALLEST_PICTURE: f32 = 1500.;

impl HtmlView {
    pub fn show(&self, _body: &str, _images: bool, _account: Option<&str>) {}
    pub fn show_page(&self, _page: &str) {}
    pub fn when_ready(&self, _answer: impl Fn(String) + Send + 'static) {}
    pub fn set_bounds(&self, _x: f32, _y: f32, _width: f32, _height: f32) {}
    pub fn set_visible(&self, _visible: bool) {}
    /// Whether clicks on the email go to the app under it.
    pub fn set_click_through(&self, _through: bool) {}
    /// GPUI's scale for the view's window: only Linux places views in pixels itself.
    pub fn set_scale(&self, _scale: f32) {}

    pub fn set_zoom(&self, _zoom: f32) {}
    pub fn set_hole(&self, _hole: Option<(f32, f32, f32, f32)>) {}
    pub fn set_notches(&self, _notches: &[(f32, f32, f32, f32)]) {}
    pub fn paint_ahead(&self, _screen: Option<f32>) {}
    pub fn ended_for_good(&self) -> bool {
        false
    }
    pub fn set_left(&self, _left: f32) {}
    pub fn set_dark(&self, _dark: bool, _darken: bool) {}
    pub fn print(&self) {}
    pub fn copy(&self) -> bool {
        false
    }
    pub fn with_loaded(_window: &gpui::Window, _loaded: impl Fn() + 'static) -> Option<Self> {
        None
    }
    pub fn with_events(
        _window: &gpui::Window,
        _loaded: impl Fn() + 'static,
        _ended: impl Fn() + 'static,
        _hovered: impl Fn(Option<String>) + 'static,
        _pressed: impl Fn() + 'static,
    ) -> Option<Self> {
        None
    }
    pub fn place(&self, _full: (f32, f32, f32, f32), _clip: (f32, f32, f32, f32)) {}
    pub fn held_at(&self, _window: &gpui::Window) -> Option<gpui::Point<gpui::Pixels>> {
        None
    }
    pub fn run_script(&self, _script: &str, _answer: impl Fn(String) + Send + 'static) {}
    pub fn measure(&self, _answer: impl Fn(f32, Option<f32>) + Send + 'static) {}
    /// Clear or as it is: only the Mac's web view can be drawn clear while it paints, to
    /// show the picture under it (`mail_views`). Here it always shows.
    pub fn set_opaque(&self, _opaque: bool) {}
    /// A picture of the page's top `height` points: only the Mac's web view makes one
    /// (the picture an email opens with at the next launch). Here none, so an email opens
    /// as it did before.
    pub fn snapshot_top(&self, _height: f32, answer: impl Fn(Option<Vec<u8>>) + 'static) {
        answer(None);
    }
    pub fn snapshot(&self, _per_point: f32, answer: impl Fn(Option<Vec<u8>>) + 'static) {
        answer(None);
    }
    pub fn focused(&self) -> bool {
        false
    }
    pub fn blur(&self) {}
}
