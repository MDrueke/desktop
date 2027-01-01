//! Files dropped on a web view on Windows (the composer's text), handed to the app.
//!
//! wry takes a view's drops (`with_drag_drop_handler`) by putting its own drop target on the
//! view's windows as it makes the view, and turning WebView2's off. But WebView2 makes the
//! window the page is drawn in later, once the page loads, and that window keeps WebView2's
//! target, which refuses files: a file dragged over the text showed the no-entry cursor.
//! `Drops::take` puts this target on every window of the view that lacks it, once the page
//! is there, and again whenever the view is shown (WebView2 can make its windows anew).

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;

use windows::Win32::{
    Foundation::{HWND, LPARAM, POINT, POINTL},
    Graphics::Gdi::ScreenToClient,
    System::{
        Com::{DVASPECT_CONTENT, FORMATETC, IDataObject, TYMED_HGLOBAL},
        Ole::{
            CF_HDROP, DROPEFFECT, DROPEFFECT_COPY, DROPEFFECT_NONE, IDropTarget, IDropTarget_Impl,
            RegisterDragDrop, ReleaseStgMedium, RevokeDragDrop,
        },
        SystemServices::MODIFIERKEYS_FLAGS,
    },
    UI::{
        Shell::{DragQueryFileW, HDROP},
        WindowsAndMessaging::{EnumChildWindows, IsChild},
    },
};
use windows::core::{BOOL, Ref, implement};

/// What a drop gives: the files, and where (pixels in the view's own window).
type Dropped = dyn Fn(Vec<PathBuf>, (f32, f32));
pub type OnDrop = Rc<Dropped>;

/// The drop targets put on one view's windows.
pub struct Drops {
    view: HWND,
    on_drop: OnDrop,
    taken: RefCell<Vec<HWND>>,
}

impl Drops {
    pub fn new(view: HWND, on_drop: OnDrop) -> Self {
        Self {
            view,
            on_drop,
            taken: RefCell::default(),
        }
    }

    /// Puts the target on the view's windows that do not have it yet.
    pub fn take(&self) {
        let mut windows: Vec<HWND> = Vec::new();
        unsafe extern "system" fn each(hwnd: HWND, found: LPARAM) -> BOOL {
            unsafe { (*(found.0 as *mut Vec<HWND>)).push(hwnd) };
            true.into()
        }
        unsafe {
            let _ = EnumChildWindows(
                Some(self.view),
                Some(each),
                LPARAM(&raw mut windows as isize),
            );
        }
        let mut taken = self.taken.borrow_mut();
        // Windows WebView2 has closed since.
        taken.retain(|hwnd| unsafe { IsChild(self.view, *hwnd) }.as_bool());
        for hwnd in windows {
            if taken.contains(&hwnd) {
                continue;
            }
            let target: IDropTarget = Target {
                view: self.view,
                on_drop: Rc::downgrade(&self.on_drop),
                files: Cell::new(false),
            }
            .into();
            unsafe {
                // WebView2's own (or wry's), if it has one.
                let _ = RevokeDragDrop(hwnd);
                match RegisterDragDrop(hwnd, &target) {
                    Ok(()) => taken.push(hwnd),
                    Err(error) => eprintln!("nimbra: the editor takes no file drops: {error}"),
                }
            }
        }
    }
}

impl Drop for Drops {
    /// Takes the targets off the windows still there: OLE would hold them for ever.
    fn drop(&mut self) {
        for hwnd in self.taken.borrow_mut().drain(..) {
            if unsafe { IsChild(self.view, hwnd) }.as_bool() {
                let _ = unsafe { RevokeDragDrop(hwnd) };
            }
        }
    }
}

#[implement(IDropTarget)]
struct Target {
    view: HWND,
    /// Weak: OLE may hold the target past the view.
    on_drop: std::rc::Weak<Dropped>,
    /// Whether what is dragged over has files.
    files: Cell<bool>,
}

/// The files in a dragged `data`, if it has any.
pub fn dragged_files(data: &IDataObject) -> Option<Vec<PathBuf>> {
    use std::os::windows::ffi::OsStringExt;
    let format = FORMATETC {
        cfFormat: CF_HDROP.0,
        ptd: std::ptr::null_mut(),
        dwAspect: DVASPECT_CONTENT.0,
        lindex: -1,
        tymed: TYMED_HGLOBAL.0 as u32,
    };
    unsafe {
        let mut medium = data.GetData(&format).ok()?;
        let hdrop = HDROP(medium.u.hGlobal.0);
        let mut paths = Vec::new();
        for i in 0..DragQueryFileW(hdrop, u32::MAX, None) {
            let len = DragQueryFileW(hdrop, i, None) as usize;
            let mut name = vec![0u16; len + 1];
            DragQueryFileW(hdrop, i, Some(&mut name));
            paths.push(std::ffi::OsString::from_wide(&name[..len]).into());
        }
        ReleaseStgMedium(&mut medium);
        (!paths.is_empty()).then_some(paths)
    }
}

impl Target_Impl {
    fn effect(&self) -> DROPEFFECT {
        if self.files.get() {
            DROPEFFECT_COPY
        } else {
            DROPEFFECT_NONE
        }
    }
}

#[allow(non_snake_case)]
impl IDropTarget_Impl for Target_Impl {
    fn DragEnter(
        &self,
        data: Ref<IDataObject>,
        _: MODIFIERKEYS_FLAGS,
        _: &POINTL,
        effect: *mut DROPEFFECT,
    ) -> windows::core::Result<()> {
        let files = data.as_ref().and_then(dragged_files).is_some();
        self.files.set(files);
        unsafe { *effect = self.effect() };
        Ok(())
    }

    fn DragOver(
        &self,
        _: MODIFIERKEYS_FLAGS,
        _: &POINTL,
        effect: *mut DROPEFFECT,
    ) -> windows::core::Result<()> {
        unsafe { *effect = self.effect() };
        Ok(())
    }

    fn DragLeave(&self) -> windows::core::Result<()> {
        self.files.set(false);
        Ok(())
    }

    fn Drop(
        &self,
        data: Ref<IDataObject>,
        _: MODIFIERKEYS_FLAGS,
        point: &POINTL,
        effect: *mut DROPEFFECT,
    ) -> windows::core::Result<()> {
        let paths = data.as_ref().and_then(dragged_files);
        unsafe {
            *effect = if paths.is_some() {
                DROPEFFECT_COPY
            } else {
                DROPEFFECT_NONE
            }
        };
        self.files.set(false);
        if let (Some(paths), Some(on_drop)) = (paths, self.on_drop.upgrade()) {
            let mut at = POINT {
                x: point.x,
                y: point.y,
            };
            let _ = unsafe { ScreenToClient(self.view, &mut at) };
            on_drop(paths, (at.x as f32, at.y as f32));
        }
        Ok(())
    }
}
