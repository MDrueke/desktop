// Nimbra's glue to WPE WebKit: web views rendered offscreen into shared-memory buffers,
// which the app draws itself (`src/webview/wpe/`), with its input fed back in.
//
// The API is the `nimbra_wpe_*` names below and nothing else (`loader.rs`, which declares
// them for the app): the app never calls WebKit itself.
//
// Threads: every function runs on the one thread that runs WebKit, with its own GLib main
// context (`thread.rs`), and every callback in `NimbraWpeHost` is called on it too.
//
// Memory: the app owns each view's `ctx` and frees it after `nimbra_wpe_view_free`, which
// disconnects every handler first, so no callback reaches a freed `ctx`. Strings handed to
// callbacks are only valid during the call.
//
// Other C files in this folder go into the same library (the input method, printing).
//
// The app opens this library at its first web view, by when an update may have replaced the
// file: `nimbra_wpe_build` says which build it is, and the app uses only its own.

#include <wpe/webkit.h>
#include <wpe/wpe-platform.h>
#include <dlfcn.h>
#include <fcntl.h>
#include <poll.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <unistd.h>

// DRM's 32-bit BGRA (drm_fourcc.h's DRM_FORMAT_ARGB8888), rows one after the other
// (DRM_FORMAT_MOD_LINEAR): the frames' format when WebKit draws on a GPU it was told.
#define NIMBRA_FORMAT_ARGB8888 0x34325241u
#define NIMBRA_MODIFIER_LINEAR 0ull

// The least time between two frames of an email drawn on the GPU (`pace_rendered`).
#define NIMBRA_FRAME_TIME (G_USEC_PER_SEC / 60)

// What the app is told, on WebKit's thread. `ctx` is the view's own, from `nimbra_wpe_view_new`.
typedef struct {
    // A frame: BGRA pixels, `width` by `height` device pixels, `stride` bytes a row. `damage`
    // holds `n_damage` rectangles (x, y, width, height) that changed since the last frame;
    // none means all of it. `tag` is the last one `nimbra_wpe_view_scroll_to` had applied.
    void (*frame)(void *ctx, const guint8 *pixels, gsize size, int width, int height, int stride,
                  const int *damage, int n_damage, double tag);
    // The page has loaded, images and all.
    void (*loaded)(void *ctx);
    // The web process drawing the page has gone.
    void (*ended)(void *ctx);
    // The link under the pointer, or NULL.
    void (*hovered)(void *ctx, const char *link);
    // The pointer's shape over the page, as a CSS cursor name.
    void (*cursor)(void *ctx, const char *name);
    // Whether a navigation may go ahead (1) or not (0): `clicked` when it is a link the
    // user clicked, `new_window` when it asks for a new window.
    int (*decide)(void *ctx, const char *uri, int new_window, int clicked);
    // A right-click: the link and the picture under it (their addresses, or NULL) and
    // NIMBRA_WPE_MENU_* flags.
    void (*menu)(void *ctx, const char *link, const char *image, int flags);
    // Text the page copied (any view: the clipboard is the display's).
    void (*copied)(const char *text);

    // The message editor's (`nimbra_wpe_editor_new`):
    // A message from its page (`window.ipc.postMessage`), as the page sent it.
    void (*ipc)(void *ctx, const char *message);
    // Where the caret is, in the view's points, for the input method's candidate window.
    void (*caret)(void *ctx, int x, int y, int width, int height);
    // An editable field got (1) or lost (0) the keyboard: whether text input is wanted.
    void (*editable)(void *ctx, int editable);
    // WebKit dropped the composition being typed (a click elsewhere, a script).
    void (*im_reset)(void *ctx);
    // The HTML of what the page copied, just before its text (`copied`).
    void (*copied_html)(const char *html);
    // The spelling suggestions of a right-click, one a line, just before `menu`; picked
    // with `nimbra_wpe_view_menu_guess`.
    void (*guesses)(void *ctx, const char *words);

    // Any view's: the page's accessible in its web process, for screen readers, as
    // "<bus name>:<object path>" on the accessibility bus (a new one each web process).
    void (*accessible)(void *ctx, const char *plug);
} NimbraWpeHost;

enum {
    NIMBRA_WPE_MENU_SELECTION = 1 << 0,
    NIMBRA_WPE_MENU_EDITABLE = 1 << 1,
    NIMBRA_WPE_MENU_IMAGE = 1 << 2,
};

static NimbraWpeHost host;

const char nimbra_wpe_build[] = NIMBRA_WPE_BUILD;

// ---- The display, toplevel, view and clipboard WebKit draws through -------------------

#define NIMBRA_TYPE_DISPLAY (nimbra_display_get_type())
G_DECLARE_FINAL_TYPE(NimbraDisplay, nimbra_display, NIMBRA, DISPLAY, WPEDisplay)
struct _NimbraDisplay {
    WPEDisplay parent;
    WPEKeymap *keymap;
    WPEClipboard *clipboard;
    // The GPU WebKit draws on, when the app chose one (`gpu.rs`); NULL leaves it to WebKit.
    WPEDRMDevice *drm;
};
G_DEFINE_FINAL_TYPE(NimbraDisplay, nimbra_display, WPE_TYPE_DISPLAY)

#define NIMBRA_TYPE_TOPLEVEL (nimbra_toplevel_get_type())
G_DECLARE_FINAL_TYPE(NimbraToplevel, nimbra_toplevel, NIMBRA, TOPLEVEL, WPEToplevel)
struct _NimbraToplevel {
    WPEToplevel parent;
};
G_DEFINE_FINAL_TYPE(NimbraToplevel, nimbra_toplevel, WPE_TYPE_TOPLEVEL)

#define NIMBRA_TYPE_VIEW (nimbra_view_get_type())
G_DECLARE_FINAL_TYPE(NimbraView, nimbra_view, NIMBRA, VIEW, WPEView)
struct _NimbraView {
    WPEView parent;
    // The app's, until the view is freed (then NULL: a late frame goes nowhere).
    void *ctx;
    // What WebKit hands the page's accessible to (`get_accessible`), made at its first ask.
    WPEViewAccessible *accessible;
    // The last tag `nimbra_wpe_view_scroll_to` applied.
    double tag;
    // An email drawn on the GPU, whose frames are paced (`pace_rendered`): when WebKit was
    // last told one was rendered, the one it is still to be told of, and the timer for it.
    gboolean paced;
    gint64 told;
    WPEBuffer *held;
    GSource *due;
};
G_DEFINE_FINAL_TYPE(NimbraView, nimbra_view, WPE_TYPE_VIEW)

// The view's side of the screen reader's link to its page (WPE's WPEViewAccessible, as
// GTK's AtkSocket): WebKit's web process puts the page on the accessibility bus and hands
// over where (`bind`); the app lists it under the view's node in the window's tree, which
// tells the page its parent (the patched accesskit_unix, `set_embedded_child`).
#define NIMBRA_TYPE_ACCESSIBLE (nimbra_accessible_get_type())
G_DECLARE_FINAL_TYPE(NimbraAccessible, nimbra_accessible, NIMBRA, ACCESSIBLE, GObject)
struct _NimbraAccessible {
    GObject parent;
    // The view that owns it (not a reference: the view frees it first).
    NimbraView *view;
};
static void nimbra_accessible_iface_init(WPEViewAccessibleInterface *iface);
G_DEFINE_FINAL_TYPE_WITH_CODE(NimbraAccessible, nimbra_accessible, G_TYPE_OBJECT,
                              G_IMPLEMENT_INTERFACE(WPE_TYPE_VIEW_ACCESSIBLE, nimbra_accessible_iface_init))

#define NIMBRA_TYPE_CLIPBOARD (nimbra_clipboard_get_type())
G_DECLARE_FINAL_TYPE(NimbraClipboard, nimbra_clipboard, NIMBRA, CLIPBOARD, WPEClipboard)
struct _NimbraClipboard {
    WPEClipboard parent;
    // Set while the app itself puts text in, which is not the page copying.
    gboolean setting;
};
G_DEFINE_FINAL_TYPE(NimbraClipboard, nimbra_clipboard, WPE_TYPE_CLIPBOARD)

// The input method (`input_method.c`, when there is one): WebKit asks the display for one
// per view. Weak, so this library builds and runs without it.
extern WPEInputMethodContext *nimbra_input_method_context_new(WPEDisplay *display, WPEView *view)
    __attribute__((weak));

static void clipboard_changed(WPEClipboard *clipboard, GPtrArray *formats, gboolean is_local,
                              WPEClipboardContent *content) {
    WPE_CLIPBOARD_CLASS(nimbra_clipboard_parent_class)->changed(clipboard, formats, is_local, content);
    if (NIMBRA_CLIPBOARD(clipboard)->setting || !is_local || !content || !host.copied)
        return;
    // Its HTML first (the editor's copies have it), which the app puts on the system's
    // clipboard with the text.
    GBytes *html = wpe_clipboard_content_get_bytes(content, "text/html");
    if (html && host.copied_html) {
        gsize size = 0;
        const char *data = g_bytes_get_data(html, &size);
        char *copy = g_strndup(data, size);
        host.copied_html(copy);
        g_free(copy);
    }
    const char *text = wpe_clipboard_content_get_text(content);
    if (text)
        host.copied(text);
}

static void nimbra_clipboard_class_init(NimbraClipboardClass *klass) {
    WPE_CLIPBOARD_CLASS(klass)->changed = clipboard_changed;
}
static void nimbra_clipboard_init(NimbraClipboard *clipboard) {}

static gboolean tell_rendered(gpointer data) {
    NimbraView *self = data;
    WPEBuffer *buffer = g_steal_pointer(&self->held);
    g_clear_pointer(&self->due, g_source_unref);
    self->told = g_get_monotonic_time();
    wpe_view_buffer_rendered(WPE_VIEW(self), buffer);
    g_object_unref(buffer);
    return G_SOURCE_REMOVE;
}

// Tells WebKit a frame was rendered, `NIMBRA_FRAME_TIME` after the last at the soonest. That
// is its cue for an animation's next frame, and drawing on the GPU it waits for nothing
// else: told at once, it drew a thousand a second, each copied here.
static void pace_rendered(NimbraView *self, WPEBuffer *buffer) {
    g_set_object(&self->held, buffer);
    if (self->due)
        return;
    gint64 due = self->told + NIMBRA_FRAME_TIME;
    if (due <= g_get_monotonic_time()) {
        tell_rendered(self);
        return;
    }
    self->due = g_timeout_source_new(0);
    g_source_set_ready_time(self->due, due);
    g_source_set_callback(self->due, tell_rendered, self, NULL);
    g_source_attach(self->due, g_main_context_get_thread_default());
}

static void drop_held(NimbraView *self) {
    if (self->due)
        g_source_destroy(self->due);
    g_clear_pointer(&self->due, g_source_unref);
    g_clear_object(&self->held);
}

static gboolean view_render_buffer(WPEView *view, WPEBuffer *buffer, const WPERectangle *damage,
                                   guint n_damage, GError **error) {
    NimbraView *self = NIMBRA_VIEW(view);
    // Said once for each, for the log (Settings › Diagnostics): which way frames come.
    static gsize told[2] = {0};
    const int gpu = WPE_IS_BUFFER_DMA_BUF(buffer) ? 1 : 0;
    if (g_once_init_enter(&told[gpu]))
        g_once_init_leave(&told[gpu], (fprintf(stderr, "nimbra: web views' frames come in %s\n",
                                               gpu ? "GPU buffers" : "shared memory"),
                                       1));
    // A GPU buffer is read once the GPU has drawn it (the buffer keeps the fence).
    int fence = wpe_buffer_get_rendering_fence(buffer);
    if (fence >= 0) {
        struct pollfd done = {.fd = fence, .events = POLLIN};
        poll(&done, 1, 1000);
    }
    // Transfer none: the buffer keeps the bytes.
    GError *failure = NULL;
    GBytes *pixels = wpe_buffer_import_to_pixels(buffer, &failure);
    if (failure) {
        // Said once: a view that stays empty says why in the log.
        static gsize said = 0;
        if (g_once_init_enter(&said))
            g_once_init_leave(&said, (fprintf(stderr, "nimbra: an email's frame couldn't be read: %s\n",
                                              failure->message),
                                      1));
        g_error_free(failure);
    }
    int width = wpe_buffer_get_width(buffer), height = wpe_buffer_get_height(buffer);
    if (pixels && self->ctx && host.frame && width > 0 && height > 0) {
        gsize size = 0;
        const guint8 *data = g_bytes_get_data(pixels, &size);
        int stride = (int)(size / (gsize)height);
        // Only a buffer that holds every row it says it has.
        if (data && stride >= width * 4 && (gsize)stride * (gsize)height <= size) {
            int *rects = NULL;
            if (n_damage > 0 && damage) {
                rects = g_new(int, 4 * n_damage);
                for (guint i = 0; i < n_damage; i++) {
                    rects[4 * i] = damage[i].x;
                    rects[4 * i + 1] = damage[i].y;
                    rects[4 * i + 2] = damage[i].width;
                    rects[4 * i + 3] = damage[i].height;
                }
            }
            host.frame(self->ctx, data, size, width, height, stride, rects, rects ? (int)n_damage : 0,
                       self->tag);
            g_free(rects);
        }
    }
    // Copied by the app: WebKit may draw the next one into it.
    if (self->paced)
        pace_rendered(self, buffer);
    else
        wpe_view_buffer_rendered(view, buffer);
    wpe_view_buffer_released(view, buffer);
    return TRUE;
}

static void view_set_cursor_from_name(WPEView *view, const char *name) {
    NimbraView *self = NIMBRA_VIEW(view);
    if (self->ctx && host.cursor && name)
        host.cursor(self->ctx, name);
}

static void accessible_bind(WPEViewAccessible *accessible, const char *plug) {
    NimbraView *view = NIMBRA_ACCESSIBLE(accessible)->view;
    if (view && view->ctx && host.accessible && plug)
        host.accessible(view->ctx, plug);
}
static void nimbra_accessible_iface_init(WPEViewAccessibleInterface *iface) {
    iface->bind = accessible_bind;
}
static void nimbra_accessible_class_init(NimbraAccessibleClass *klass) {}
static void nimbra_accessible_init(NimbraAccessible *accessible) {}

// Asked once a page is made, whether or not a screen reader is on: the object is all it
// costs.
static WPEViewAccessible *view_get_accessible(WPEView *view) {
    NimbraView *self = NIMBRA_VIEW(view);
    if (!self->accessible) {
        NimbraAccessible *accessible = g_object_new(NIMBRA_TYPE_ACCESSIBLE, NULL);
        accessible->view = self;
        self->accessible = WPE_VIEW_ACCESSIBLE(accessible);
    }
    return self->accessible;
}

static void view_dispose(GObject *object) {
    NimbraView *self = NIMBRA_VIEW(object);
    drop_held(self);
    if (self->accessible) {
        NIMBRA_ACCESSIBLE(self->accessible)->view = NULL;
        g_clear_object(&self->accessible);
    }
    G_OBJECT_CLASS(nimbra_view_parent_class)->dispose(object);
}

static void nimbra_view_class_init(NimbraViewClass *klass) {
    G_OBJECT_CLASS(klass)->dispose = view_dispose;
    WPE_VIEW_CLASS(klass)->render_buffer = view_render_buffer;
    WPE_VIEW_CLASS(klass)->set_cursor_from_name = view_set_cursor_from_name;
    WPE_VIEW_CLASS(klass)->get_accessible = view_get_accessible;
}
static void nimbra_view_init(NimbraView *view) {}

static gboolean toplevel_resize(WPEToplevel *toplevel, int width, int height) {
    wpe_toplevel_resized(toplevel, width, height);
    return TRUE;
}
static void nimbra_toplevel_class_init(NimbraToplevelClass *klass) {
    WPE_TOPLEVEL_CLASS(klass)->resize = toplevel_resize;
}
static void nimbra_toplevel_init(NimbraToplevel *toplevel) {}

static gboolean display_connect(WPEDisplay *display, GError **error) { return TRUE; }

static WPEView *display_create_view(WPEDisplay *display) {
    return g_object_new(NIMBRA_TYPE_VIEW, "display", display, NULL);
}

static WPEKeymap *display_get_keymap(WPEDisplay *display) {
    NimbraDisplay *self = NIMBRA_DISPLAY(display);
    if (!self->keymap)
        self->keymap = wpe_keymap_xkb_new();
    return self->keymap;
}

static WPEClipboard *display_get_clipboard(WPEDisplay *display) {
    NimbraDisplay *self = NIMBRA_DISPLAY(display);
    if (!self->clipboard)
        self->clipboard = g_object_new(NIMBRA_TYPE_CLIPBOARD, "display", display, NULL);
    return self->clipboard;
}

static WPEInputMethodContext *display_create_input_method_context(WPEDisplay *display, WPEView *view) {
    return nimbra_input_method_context_new ? nimbra_input_method_context_new(display, view) : NULL;
}

static WPEDRMDevice *display_get_drm_device(WPEDisplay *display) { return NIMBRA_DISPLAY(display)->drm; }

// With a GPU (the app's, or WPE_DRM_DEVICE's), WebKit hands frames over as GPU buffers in a
// format the display gives: one the processor can read as it reads shared memory, which
// `view_render_buffer` copies the same way. Without one, WebKit uses shared memory.
static WPEBufferFormats *display_get_preferred_buffer_formats(WPEDisplay *display) {
    WPEDRMDevice *device = wpe_display_get_drm_device(display);
    if (!device)
        return NULL;
    WPEBufferFormatsBuilder *builder = wpe_buffer_formats_builder_new(device);
    wpe_buffer_formats_builder_append_group(builder, NULL, WPE_BUFFER_FORMAT_USAGE_MAPPING);
    wpe_buffer_formats_builder_append_format(builder, NIMBRA_FORMAT_ARGB8888, NIMBRA_MODIFIER_LINEAR);
    return wpe_buffer_formats_builder_end(builder);
}

static void display_dispose(GObject *object) {
    NimbraDisplay *self = NIMBRA_DISPLAY(object);
    g_clear_object(&self->keymap);
    g_clear_object(&self->clipboard);
    g_clear_pointer(&self->drm, wpe_drm_device_unref);
    G_OBJECT_CLASS(nimbra_display_parent_class)->dispose(object);
}

static void nimbra_display_class_init(NimbraDisplayClass *klass) {
    G_OBJECT_CLASS(klass)->dispose = display_dispose;
    WPEDisplayClass *display = WPE_DISPLAY_CLASS(klass);
    display->connect = display_connect;
    display->create_view = display_create_view;
    display->get_keymap = display_get_keymap;
    display->get_clipboard = display_get_clipboard;
    display->create_input_method_context = display_create_input_method_context;
    display->get_drm_device = display_get_drm_device;
    display->get_preferred_buffer_formats = display_get_preferred_buffer_formats;
}
static void nimbra_display_init(NimbraDisplay *display) {}

// ---- Process-wide state --------------------------------------------------------------

static WPEDisplay *display;
// The emails' network session: ephemeral, so mail keeps nothing (cookies, caches) on disk.
static WebKitNetworkSession *session;
// The emails' views that have a web process, the one made last first: the next one shares it.
static GSList *emails;

static void download_started(WebKitNetworkSession *s, WebKitDownload *download, gpointer data) {
    // Nothing a mail points at is downloaded.
    webkit_download_cancel(download);
}

// Whether the GPU at `render_node` can draw into a buffer of the frames' format
// (`display_get_preferred_buffer_formats`), as WebKit will ask its GBM to make one. NVIDIA's
// driver refuses a linear buffer to draw into: told that GPU, WebKit made no frame at all and
// every email was blank. libgbm is WebKit's own, already loaded; where it can't be asked (an
// old one without these calls), the GPU is taken as able, as before. One that can't make the
// buffer is not.
static gboolean gpu_draws_linear(const char *render_node) {
    typedef struct gbm_device *(*CreateDevice)(int fd);
    typedef void (*DestroyDevice)(struct gbm_device *);
    typedef struct gbm_bo *(*CreateWithModifiers2)(struct gbm_device *, uint32_t width, uint32_t height,
                                                    uint32_t format, const uint64_t *modifiers,
                                                    unsigned count, uint32_t flags);
    typedef void (*DestroyBo)(struct gbm_bo *);
    // gbm.h's GBM_BO_USE_RENDERING.
    const uint32_t rendering = 1u << 2;
    void *gbm = dlopen("libgbm.so.1", RTLD_NOW | RTLD_LOCAL);
    if (!gbm)
        return TRUE;
    CreateDevice create_device = (CreateDevice)dlsym(gbm, "gbm_create_device");
    DestroyDevice destroy_device = (DestroyDevice)dlsym(gbm, "gbm_device_destroy");
    CreateWithModifiers2 create_bo = (CreateWithModifiers2)dlsym(gbm, "gbm_bo_create_with_modifiers2");
    DestroyBo destroy_bo = (DestroyBo)dlsym(gbm, "gbm_bo_destroy");
    gboolean able = !create_device || !destroy_device || !create_bo || !destroy_bo;
    int fd = -1;
    struct gbm_device *device = NULL;
    if (able)
        goto done;
    // One that can't be opened, or isn't a GPU, WebKit couldn't draw on either.
    fd = open(render_node, O_RDWR | O_CLOEXEC);
    if (fd < 0)
        goto done;
    device = create_device(fd);
    if (!device)
        goto done;
    const uint64_t linear = NIMBRA_MODIFIER_LINEAR;
    struct gbm_bo *bo = create_bo(device, 1, 1, NIMBRA_FORMAT_ARGB8888, &linear, 1, rendering);
    if (bo) {
        destroy_bo(bo);
        able = TRUE;
    }
done:
    if (device)
        destroy_device(device);
    if (fd >= 0)
        close(fd);
    dlclose(gbm);
    return able;
}

// Starts WebKit's side: once, on WebKit's thread, before any view. `render_node` (and
// `primary_node`, NULL when unknown) name the GPU WebKit is to draw on; NULL leaves the
// choice to WebKit. Returns 0 when it could not.
int nimbra_wpe_init(const NimbraWpeHost *callbacks, const char *primary_node, const char *render_node) {
    if (display)
        return 1;
    if (!callbacks)
        return 0;
    host = *callbacks;
    display = g_object_new(NIMBRA_TYPE_DISPLAY, NULL);
    // A GPU that can't draw the frames' format is not told: WebKit then draws where it
    // would by itself and hands frames over in shared memory.
    if (render_node && !gpu_draws_linear(render_node)) {
        fprintf(stderr, "nimbra: %s can't draw emails' frames in a readable format; drawn on the "
                        "system's default GPU instead\n",
                render_node);
        render_node = NULL;
    }
    if (render_node)
        NIMBRA_DISPLAY(display)->drm = wpe_drm_device_new(primary_node, render_node);
    if (!wpe_display_connect(display, NULL)) {
        g_clear_object(&display);
        return 0;
    }
    session = webkit_network_session_new_ephemeral();
    g_signal_connect(session, "download-started", G_CALLBACK(download_started), NULL);
    // The views (and printing's) use WebKit's default web context, made here on WebKit's
    // thread. WebKit holds it in a static that the process's main thread releases at exit,
    // off WebKit's thread, and WebKit aborts there: every quit ended in SIGABRT. A reference
    // of our own, never released, keeps it for the life of the process.
    g_object_ref(webkit_web_context_get_default());
    return 1;
}

// The page's colour scheme (`prefers-color-scheme`), for every view.
void nimbra_wpe_set_dark(int dark) {
    if (!display)
        return;
    wpe_settings_set_boolean(wpe_display_get_settings(display), WPE_SETTING_DARK_MODE, dark != 0,
                             WPE_SETTINGS_SOURCE_APPLICATION, NULL);
}

// Puts the system's clipboard in WebKit's, before a paste reaches the page: its text, its
// HTML and a picture (`mime`, `bytes`), each NULL when it has none. All NULL empties it, so
// a paste never brings back something copied before.
void nimbra_wpe_set_clipboard_rich(const char *text, const char *html, const char *mime, const guint8 *bytes,
                                   gsize size) {
    if (!display)
        return;
    NimbraClipboard *clipboard = NIMBRA_CLIPBOARD(wpe_display_get_clipboard(display));
    WPEClipboardContent *content = wpe_clipboard_content_new();
    if (text)
        wpe_clipboard_content_set_text(content, text);
    if (html) {
        GBytes *data = g_bytes_new(html, strlen(html));
        wpe_clipboard_content_set_bytes(content, "text/html", data);
        g_bytes_unref(data);
    }
    if (mime && bytes && size) {
        GBytes *data = g_bytes_new(bytes, size);
        wpe_clipboard_content_set_bytes(content, mime, data);
        g_bytes_unref(data);
    }
    clipboard->setting = TRUE;
    wpe_clipboard_set_content(WPE_CLIPBOARD(clipboard), content);
    clipboard->setting = FALSE;
    wpe_clipboard_content_unref(content);
}

// Puts text in WebKit's clipboard (the system's, before a paste reaches the page).
void nimbra_wpe_set_clipboard_text(const char *text) {
    if (!display || !text)
        return;
    NimbraClipboard *clipboard = NIMBRA_CLIPBOARD(wpe_display_get_clipboard(display));
    WPEClipboardContent *content = wpe_clipboard_content_new();
    wpe_clipboard_content_set_text(content, text);
    clipboard->setting = TRUE;
    wpe_clipboard_set_content(WPE_CLIPBOARD(clipboard), content);
    clipboard->setting = FALSE;
    wpe_clipboard_content_unref(content);
}

unsigned nimbra_wpe_unicode_to_keyval(guint32 c) { return wpe_unicode_to_keyval(c); }

// ---- A view ---------------------------------------------------------------------------

typedef struct {
    WebKitWebView *web;
    WPEView *view;
    WPEToplevel *toplevel;
    void *ctx;
    // The message editor's page (`nimbra_wpe_editor_new`), not an email.
    gboolean editor;
    // The spelling suggestions of the last right-click, kept for `nimbra_wpe_view_menu_guess`:
    // WebKit empties its menu once the signal has returned.
    GPtrArray *guesses;
} NimbraWpeView;

static gboolean decide_policy(WebKitWebView *web, WebKitPolicyDecision *decision,
                              WebKitPolicyDecisionType type, gpointer data) {
    NimbraWpeView *self = data;
    gboolean new_window;
    switch (type) {
    case WEBKIT_POLICY_DECISION_TYPE_NAVIGATION_ACTION:
        new_window = FALSE;
        break;
    case WEBKIT_POLICY_DECISION_TYPE_NEW_WINDOW_ACTION:
        new_window = TRUE;
        break;
    default:
        // Responses: what is loaded is ours, or was refused here.
        return FALSE;
    }
    WebKitNavigationAction *action =
        webkit_navigation_policy_decision_get_navigation_action(WEBKIT_NAVIGATION_POLICY_DECISION(decision));
    WebKitURIRequest *request = action ? webkit_navigation_action_get_request(action) : NULL;
    const char *uri = request ? webkit_uri_request_get_uri(request) : NULL;
    int clicked = action && webkit_navigation_action_get_navigation_type(action) == WEBKIT_NAVIGATION_TYPE_LINK_CLICKED
                  && webkit_navigation_action_is_user_gesture(action) && !webkit_navigation_action_is_redirect(action);
    // Refused unless the app says it is a load of its own.
    if (uri && host.decide && host.decide(self->ctx, uri, new_window, clicked))
        webkit_policy_decision_use(decision);
    else
        webkit_policy_decision_ignore(decision);
    return TRUE;
}

static WebKitWebView *create_web_view(WebKitWebView *web, WebKitNavigationAction *action, gpointer data) {
    // No pop-ups.
    return NULL;
}

static void load_changed(WebKitWebView *web, WebKitLoadEvent event, gpointer data) {
    NimbraWpeView *self = data;
    if (event == WEBKIT_LOAD_FINISHED && host.loaded)
        host.loaded(self->ctx);
}

static void web_process_terminated(WebKitWebView *web, WebKitWebProcessTerminationReason reason, gpointer data) {
    NimbraWpeView *self = data;
    drop_held(NIMBRA_VIEW(self->view));
    emails = g_slist_remove(emails, self);
    if (host.ended)
        host.ended(self->ctx);
}

static void mouse_target_changed(WebKitWebView *web, WebKitHitTestResult *hit, guint modifiers, gpointer data) {
    NimbraWpeView *self = data;
    if (host.hovered)
        host.hovered(self->ctx, webkit_hit_test_result_context_is_link(hit) ? webkit_hit_test_result_get_link_uri(hit) : NULL);
}

static gboolean context_menu(WebKitWebView *web, WebKitContextMenu *menu, WebKitHitTestResult *hit, gpointer data) {
    NimbraWpeView *self = data;
    int flags = 0;
    g_clear_pointer(&self->guesses, g_ptr_array_unref);
    GString *words = NULL;
    // WebKit offers Copy when something is selected, and in an editable field the spelling
    // suggestions for a misspelled word under the pointer.
    for (GList *item = webkit_context_menu_get_items(menu); item; item = item->next) {
        WebKitContextMenuAction action = webkit_context_menu_item_get_stock_action(item->data);
        if (action == WEBKIT_CONTEXT_MENU_ACTION_COPY)
            flags |= NIMBRA_WPE_MENU_SELECTION;
        const char *title = webkit_context_menu_item_get_title(item->data);
        if (action == WEBKIT_CONTEXT_MENU_ACTION_SPELLING_GUESS && self->editor && title && !strchr(title, '\n')) {
            if (!self->guesses) {
                self->guesses = g_ptr_array_new_with_free_func(g_object_unref);
                words = g_string_new(NULL);
            } else {
                g_string_append_c(words, '\n');
            }
            g_ptr_array_add(self->guesses, g_object_ref(item->data));
            g_string_append(words, title);
        }
    }
    if (words) {
        if (host.guesses)
            host.guesses(self->ctx, words->str);
        g_string_free(words, TRUE);
    }
    if (webkit_hit_test_result_context_is_editable(hit))
        flags |= NIMBRA_WPE_MENU_EDITABLE;
    if (webkit_hit_test_result_context_is_image(hit))
        flags |= NIMBRA_WPE_MENU_IMAGE;
    const char *link = webkit_hit_test_result_context_is_link(hit) ? webkit_hit_test_result_get_link_uri(hit) : NULL;
    const char *image = webkit_hit_test_result_context_is_image(hit) ? webkit_hit_test_result_get_image_uri(hit) : NULL;
    if (host.menu)
        host.menu(self->ctx, link, image, flags);
    // The app shows its own menu; WebKit's (Reload, Back, Inspect...) never shows.
    return TRUE;
}

static gboolean permission_request(WebKitWebView *web, WebKitPermissionRequest *request, gpointer data) {
    webkit_permission_request_deny(request);
    return TRUE;
}

static gboolean script_dialog(WebKitWebView *web, WebKitScriptDialog *dialog, gpointer data) {
    // Handled, so none shows.
    return TRUE;
}

// The editor page's messages (`window.ipc.postMessage`, as wry gives the page elsewhere).
static void ipc_message(WebKitUserContentManager *manager, JSCValue *value, gpointer data) {
    NimbraWpeView *self = data;
    if (!host.ipc || !jsc_value_is_string(value))
        return;
    char *text = jsc_value_to_string(value);
    host.ipc(self->ctx, text);
    g_free(text);
}

// Spell checking for the editor, in the user's language (the locale's: "en_US.UTF-8" is
// en_US), else English. For every view, once: only editable text is checked.
static void spell_check(WebKitWebView *web) {
    static gboolean on;
    if (on)
        return;
    on = TRUE;
    WebKitWebContext *context = webkit_web_view_get_context(web);
    const char *const *names = g_get_language_names();
    const char *name = names && names[0] && strcmp(names[0], "C") && strcmp(names[0], "POSIX") ? names[0] : "en_US";
    char *language = g_strndup(name, strcspn(name, ".@"));
    const char *const languages[] = {language, NULL};
    webkit_web_context_set_spell_checking_enabled(context, TRUE);
    webkit_web_context_set_spell_checking_languages(context, languages);
    g_free(language);
}

// WebKit's settings for drawing on the GPU, and for the layers and scrolling thread that need it.
static const char *const gpu_drawing[] = {"HardwareAcceleration", "AcceleratedCompositing", "ForceCompositingMode",
                                          "ThreadedScrolling"};

// Has WebKit draw with the processor, straight into shared memory. The app reads the pixels
// back anyway, and a GPU context with its layers and threads costs each page tens of
// megabytes. False when this WebKit doesn't have every setting.
static gboolean draw_without_gpu(WebKitSettings *settings) {
    WebKitFeatureList *features = webkit_settings_get_all_features();
    guint found = 0;
    for (gsize i = 0; i < webkit_feature_list_get_length(features); i++) {
        WebKitFeature *feature = webkit_feature_list_get(features, i);
        for (guint j = 0; j < G_N_ELEMENTS(gpu_drawing); j++) {
            if (!strcmp(webkit_feature_get_identifier(feature), gpu_drawing[j])) {
                webkit_settings_set_feature_enabled(settings, feature, FALSE);
                found++;
            }
        }
    }
    webkit_feature_list_unref(features);
    return found == G_N_ELEMENTS(gpu_drawing);
}

// Whether this WebKit has every setting `draw_without_gpu` turns off (the tests ask: their
// names are not part of its API).
int nimbra_wpe_draws_without_gpu(void) {
    WebKitSettings *settings = webkit_settings_new();
    gboolean able = draw_without_gpu(settings);
    g_object_unref(settings);
    return able;
}

static NimbraWpeView *view_new(void *ctx, int width, int height, double scale, gboolean editor, gboolean gpu) {
    if (!display)
        return NULL;
    WebKitSettings *settings = webkit_settings_new();
    // The mail's own scripts are dropped as the page is read; the app's run. Nothing that
    // could reach out or keep data is on.
    webkit_settings_set_enable_javascript(settings, TRUE);
    // The editor's page runs its own script, the one its Content-Security-Policy's nonce
    // allows; nothing it is given runs (the page filters it too).
    webkit_settings_set_enable_javascript_markup(settings, editor);
    webkit_settings_set_javascript_can_open_windows_automatically(settings, FALSE);
    webkit_settings_set_enable_webgl(settings, FALSE);
    webkit_settings_set_enable_webaudio(settings, FALSE);
    webkit_settings_set_enable_media(settings, FALSE);
    webkit_settings_set_enable_media_stream(settings, FALSE);
    webkit_settings_set_enable_webrtc(settings, FALSE);
    webkit_settings_set_enable_mediasource(settings, FALSE);
    webkit_settings_set_enable_encrypted_media(settings, FALSE);
    webkit_settings_set_enable_page_cache(settings, FALSE);
    webkit_settings_set_enable_html5_local_storage(settings, FALSE);
    webkit_settings_set_enable_html5_database(settings, FALSE);
    webkit_settings_set_allow_file_access_from_file_urls(settings, FALSE);
    webkit_settings_set_allow_universal_access_from_file_urls(settings, FALSE);
    webkit_settings_set_enable_developer_extras(settings, FALSE);
    webkit_settings_set_enable_fullscreen(settings, FALSE);
    webkit_settings_set_enable_smooth_scrolling(settings, FALSE);
    static gboolean said = FALSE;
    if (!gpu && !draw_without_gpu(settings) && !said) {
        said = TRUE;
        fprintf(stderr, "nimbra: this WebKit names its GPU settings differently; emails may be drawn on the GPU\n");
    }

    WebKitUserContentManager *content = webkit_user_content_manager_new();
    // The editor has a process of its own, apart from the emails'.
    WebKitWebView *other = editor || !emails ? NULL : ((NimbraWpeView *)emails->data)->web;
    NimbraWpeView *self = g_new0(NimbraWpeView, 1);
    self->ctx = ctx;
    self->editor = editor;
    // In the process of a view already open, if any (its session too): one process draws
    // every email. It shares that view's display as well.
    if (other)
        self->web = g_object_new(WEBKIT_TYPE_WEB_VIEW, "settings", settings,
                                 "user-content-manager", content, "related-view", other, NULL);
    else
        self->web = g_object_new(WEBKIT_TYPE_WEB_VIEW, "display", display, "settings", settings,
                                 "user-content-manager", content, "network-session", session, NULL);
    g_object_unref(settings);
    g_object_unref(content);
    if (!editor)
        emails = g_slist_prepend(emails, self);

    self->view = webkit_web_view_get_wpe_view(self->web);
    NIMBRA_VIEW(self->view)->ctx = ctx;
    NIMBRA_VIEW(self->view)->paced = gpu && !editor;
    self->toplevel = g_object_new(NIMBRA_TYPE_TOPLEVEL, "display", display, "max-views", 1, NULL);
    wpe_view_set_toplevel(self->view, self->toplevel);
    wpe_toplevel_scale_changed(self->toplevel, scale > 0 ? scale : 1);
    wpe_toplevel_resized(self->toplevel, width, height);
    // Active, or WebKit draws no frames.
    wpe_toplevel_state_changed(self->toplevel, WPE_TOPLEVEL_STATE_ACTIVE);
    wpe_view_resized(self->view, width, height);
    wpe_view_map(self->view);
    wpe_view_set_visible(self->view, FALSE);

    g_signal_connect(self->web, "decide-policy", G_CALLBACK(decide_policy), self);
    g_signal_connect(self->web, "create", G_CALLBACK(create_web_view), self);
    g_signal_connect(self->web, "load-changed", G_CALLBACK(load_changed), self);
    g_signal_connect(self->web, "web-process-terminated", G_CALLBACK(web_process_terminated), self);
    g_signal_connect(self->web, "mouse-target-changed", G_CALLBACK(mouse_target_changed), self);
    g_signal_connect(self->web, "context-menu", G_CALLBACK(context_menu), self);
    g_signal_connect(self->web, "permission-request", G_CALLBACK(permission_request), self);
    g_signal_connect(self->web, "script-dialog", G_CALLBACK(script_dialog), self);
    if (editor) {
        // `window.ipc.postMessage(text)`, as the page expects. Only its own script runs.
        WebKitUserContentManager *manager = webkit_web_view_get_user_content_manager(self->web);
        g_signal_connect(manager, "script-message-received::ipc", G_CALLBACK(ipc_message), self);
        webkit_user_content_manager_register_script_message_handler(manager, "ipc", NULL);
        WebKitUserScript *script = webkit_user_script_new(
            "Object.defineProperty(window, 'ipc', { value: Object.freeze({ postMessage: (m) => "
            "window.webkit.messageHandlers.ipc.postMessage(String(m)) }) });",
            WEBKIT_USER_CONTENT_INJECT_TOP_FRAME, WEBKIT_USER_SCRIPT_INJECT_AT_DOCUMENT_START, NULL, NULL);
        webkit_user_content_manager_add_script(manager, script);
        webkit_user_script_unref(script);
        spell_check(self->web);
    }
    return self;
}

// A view of `width` by `height` points at `scale` device pixels a point, hidden; `ctx` is
// handed back with every callback. NULL before `nimbra_wpe_init`. Its pages are drawn on the
// GPU with `gpu`, else with the processor: WebKit settles that as it makes the view.
NimbraWpeView *nimbra_wpe_view_new(void *ctx, int width, int height, double scale, int gpu) {
    return view_new(ctx, width, height, scale, FALSE, gpu != 0);
}

// The message editor's view: as an email's, but in a process of its own, running its page's
// own script (`src/editor.html`), whose messages come with `ipc`, and spell checked. Drawn
// on the GPU.
NimbraWpeView *nimbra_wpe_editor_new(void *ctx, int width, int height, double scale) {
    return view_new(ctx, width, height, scale, TRUE, TRUE);
}

// Frees the view. No callback is made for it from here on.
void nimbra_wpe_view_free(NimbraWpeView *self) {
    if (!self)
        return;
    emails = g_slist_remove(emails, self);
    NIMBRA_VIEW(self->view)->ctx = NULL;
    g_signal_handlers_disconnect_by_data(self->web, self);
    g_signal_handlers_disconnect_by_data(webkit_web_view_get_user_content_manager(self->web), self);
    g_clear_pointer(&self->guesses, g_ptr_array_unref);
    wpe_view_set_visible(self->view, FALSE);
    g_object_unref(self->web);
    g_object_unref(self->toplevel);
    g_free(self);
}

// Nimbra's own script, run at the start of every page, before the mail.
void nimbra_wpe_view_add_script(NimbraWpeView *self, const char *source) {
    WebKitUserScript *script = webkit_user_script_new(source, WEBKIT_USER_CONTENT_INJECT_TOP_FRAME,
                                                      WEBKIT_USER_SCRIPT_INJECT_AT_DOCUMENT_START, NULL, NULL);
    webkit_user_content_manager_add_script(webkit_web_view_get_user_content_manager(self->web), script);
    webkit_user_script_unref(script);
}

// Loads a page made by the app. Its address is about:blank: nothing it points at resolves
// to a file or to the app's pages.
void nimbra_wpe_view_load_html(NimbraWpeView *self, const char *html) {
    NIMBRA_VIEW(self->view)->tag = 0;
    webkit_web_view_load_html(self->web, html, NULL);
}

void nimbra_wpe_view_resize(NimbraWpeView *self, int width, int height) {
    wpe_toplevel_resized(self->toplevel, width, height);
    wpe_view_resized(self->view, width, height);
}

void nimbra_wpe_view_set_scale(NimbraWpeView *self, double scale) {
    if (scale > 0)
        wpe_toplevel_scale_changed(self->toplevel, scale);
}

void nimbra_wpe_view_set_zoom(NimbraWpeView *self, double zoom) {
    if (zoom > 0)
        webkit_web_view_set_zoom_level(self->web, zoom);
}

void nimbra_wpe_view_set_visible(NimbraWpeView *self, int visible) {
    wpe_view_set_visible(self->view, visible != 0);
}

void nimbra_wpe_view_set_background(NimbraWpeView *self, double red, double green, double blue) {
    WebKitColor color = {red, green, blue, 1};
    webkit_web_view_set_background_color(self->web, &color);
}

typedef void (*nimbra_wpe_answer)(void *data, const char *result);

typedef struct {
    nimbra_wpe_answer answer;
    void *data;
} Evaluation;

static void evaluated(GObject *web, GAsyncResult *result, gpointer user) {
    Evaluation *evaluation = user;
    JSCValue *value = webkit_web_view_evaluate_javascript_finish(WEBKIT_WEB_VIEW(web), result, NULL);
    char *text = value && !jsc_value_is_undefined(value) && !jsc_value_is_null(value) ? jsc_value_to_string(value) : NULL;
    evaluation->answer(evaluation->data, text);
    g_free(text);
    g_clear_object(&value);
    g_free(evaluation);
}

// Runs the app's `script` in the page; `answer` gets its result as a string (NULL for none
// or an error), exactly once, and owns `data`.
void nimbra_wpe_view_evaluate(NimbraWpeView *self, const char *script, nimbra_wpe_answer answer, void *data) {
    Evaluation *evaluation = g_new0(Evaluation, 1);
    evaluation->answer = answer;
    evaluation->data = data;
    webkit_web_view_evaluate_javascript(self->web, script, -1, NULL, NULL, NULL, evaluated, evaluation);
}

typedef struct {
    WPEView *view;
    double tag;
} Scroll;

static void scrolled(GObject *web, GAsyncResult *result, gpointer user) {
    Scroll *scroll = user;
    JSCValue *value = webkit_web_view_evaluate_javascript_finish(WEBKIT_WEB_VIEW(web), result, NULL);
    // Frames from here on are drawn at the new place: the web process answered before it
    // drew the next.
    NIMBRA_VIEW(scroll->view)->tag = scroll->tag;
    g_clear_object(&value);
    g_object_unref(scroll->view);
    g_free(scroll);
}

// Scrolls the page to `y` CSS pixels down (sideways it stays); frames drawn after carry
// `tag`.
void nimbra_wpe_view_scroll_to(NimbraWpeView *self, double y, double tag) {
    char script[96];
    g_snprintf(script, sizeof script, "window.scrollTo(window.scrollX,%.3f)", y);
    Scroll *scroll = g_new0(Scroll, 1);
    scroll->view = g_object_ref(self->view);
    scroll->tag = tag;
    webkit_web_view_evaluate_javascript(self->web, script, -1, NULL, NULL, NULL, scrolled, scroll);
}

static void send_event(NimbraWpeView *self, WPEEvent *event) {
    wpe_view_event(self->view, event);
    wpe_event_unref(event);
}

// The pointer, at x, y points in the view: `kind` 0 pressed, 1 released, 2 moved, 3 left.
void nimbra_wpe_view_pointer(NimbraWpeView *self, int kind, double x, double y, unsigned button, unsigned count,
                             unsigned modifiers) {
    switch (kind) {
    case 0:
    case 1:
        send_event(self, wpe_event_pointer_button_new(kind == 0 ? WPE_EVENT_POINTER_DOWN : WPE_EVENT_POINTER_UP,
                                                      self->view, WPE_INPUT_SOURCE_MOUSE, 0, modifiers, button, x,
                                                      y, kind == 0 ? count : 0));
        break;
    case 2:
        send_event(self, wpe_event_pointer_move_new(WPE_EVENT_POINTER_MOVE, self->view, WPE_INPUT_SOURCE_MOUSE, 0,
                                                    modifiers, x, y, 0, 0));
        break;
    case 3:
        send_event(self, wpe_event_pointer_move_new(WPE_EVENT_POINTER_LEAVE, self->view, WPE_INPUT_SOURCE_MOUSE, 0,
                                                    modifiers, x, y, 0, 0));
        break;
    }
}

void nimbra_wpe_view_scroll(NimbraWpeView *self, double dx, double dy, int precise, double x, double y,
                            unsigned modifiers) {
    send_event(self, wpe_event_scroll_new(self->view, WPE_INPUT_SOURCE_MOUSE, 0, modifiers, dx, dy, precise != 0,
                                          FALSE, x, y));
}

void nimbra_wpe_view_key(NimbraWpeView *self, int down, unsigned keycode, unsigned keyval, unsigned modifiers) {
    send_event(self, wpe_event_keyboard_new(down ? WPE_EVENT_KEYBOARD_KEY_DOWN : WPE_EVENT_KEYBOARD_KEY_UP, self->view,
                                            WPE_INPUT_SOURCE_KEYBOARD, 0, modifiers, keycode, keyval));
}

void nimbra_wpe_view_focus(NimbraWpeView *self, int focused) {
    if (focused)
        wpe_view_focus_in(self->view);
    else
        wpe_view_focus_out(self->view);
}

// One of WebKit's editing commands ("Copy", "SelectAll").
void nimbra_wpe_view_editing_command(NimbraWpeView *self, const char *command) {
    webkit_web_view_execute_editing_command(self->web, command);
}

// Ends the view's web process (tests of the app's recovery).
void nimbra_wpe_view_terminate(NimbraWpeView *self) { webkit_web_view_terminate_web_process(self->web); }

// Picks spelling suggestion `index` of the last right-click (`guesses`): the word under it
// is replaced, as WebKit's own menu does.
void nimbra_wpe_view_menu_guess(NimbraWpeView *self, int index) {
    if (!self->guesses || index < 0 || (guint)index >= self->guesses->len)
        return;
    WebKitContextMenuItem *item = g_ptr_array_index(self->guesses, index);
    GAction *action = webkit_context_menu_item_get_gaction(item);
    if (action)
        g_action_activate(action, webkit_context_menu_item_get_gaction_target(item));
    g_clear_pointer(&self->guesses, g_ptr_array_unref);
}

// ---- The input method's, for `input_method.c` --------------------------------------------

// The app's ctx of a view WebKit draws through, or NULL once it is freed.
static void *ctx_of(WPEView *view) { return view && NIMBRA_IS_VIEW(view) ? NIMBRA_VIEW(view)->ctx : NULL; }

void nimbra_wpe_tell_caret(WPEView *view, int x, int y, int width, int height) {
    void *ctx = ctx_of(view);
    if (ctx && host.caret)
        host.caret(ctx, x, y, width, height);
}

void nimbra_wpe_tell_editable(WPEView *view, int editable) {
    void *ctx = ctx_of(view);
    if (ctx && host.editable)
        host.editable(ctx, editable);
}

void nimbra_wpe_tell_im_reset(WPEView *view) {
    void *ctx = ctx_of(view);
    if (ctx && host.im_reset)
        host.im_reset(ctx);
}

// The input method (`input_method.c`), for the editor's input handler.
void nimbra_im_preedit(WPEView *view, const char *text, guint cursor);
void nimbra_im_commit(WPEView *view, const char *text);
void nimbra_im_key_text(WPEView *view, const char *text);

// What is being composed, with the cursor in it (characters); "" ends it uncommitted.
void nimbra_wpe_im_preedit(NimbraWpeView *self, const char *text, unsigned cursor) {
    nimbra_im_preedit(self->view, text, cursor);
}

// Text the input method settled on, in place of the composition if there is one.
void nimbra_wpe_im_commit(NimbraWpeView *self, const char *text) { nimbra_im_commit(self->view, text); }

// A key-down that ends a composition with `text` (a dead key's second key): sent with it.
void nimbra_wpe_view_key_ending(NimbraWpeView *self, unsigned keycode, unsigned keyval, unsigned modifiers,
                                const char *text) {
    nimbra_im_key_text(self->view, text);
    send_event(self, wpe_event_keyboard_new(WPE_EVENT_KEYBOARD_KEY_DOWN, self->view, WPE_INPUT_SOURCE_KEYBOARD, 0,
                                            modifiers, keycode, keyval));
    nimbra_im_key_text(self->view, NULL);
}
