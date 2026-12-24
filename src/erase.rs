//! An eraser: paints nothing, and leaves what was painted under its shape see-through, down
//! to the window's blurred background. The floating sidebar needs one, with round corners:
//! GPUI clips to rectangles only, and the content under the panel has to follow its curve.
//!
//! GPUI has no such blend mode. On Linux, Nimbra's patch gives it one (`Window::erase_path`).
//! On macOS, neither it nor Nimbra draws paths, so the Metal pipeline
//! that draws paths to the window (labelled "path_tiles") is built with an erasing blend.
//! **A path therefore erases: do not draw anything else with `paint_path`.** Where the
//! pipeline is not the one expected (another GPUI, not macOS) a path is painted as usual,
//! and the shape is simply opaque, in the colour given.
//!
//! What is laid back over an erased stretch (`fade`'s material, `glass`'s tint) composites
//! its alpha over what is left, as every GPUI pipeline does.

use gpui::{
    Bounds, Hsla, IntoElement, PathBuilder, Pixels, Point, ScrollHandle, Styled, UnderlineStyle,
    canvas, fill, point, prelude::FluentBuilder as _, px, size,
};

/// Has to run before the first window opens, as each builds its pipelines then.
pub fn install() {
    platform::install();
}

/// Erases `path` by its colour's opacity, or paints it where nothing erases.
fn erase(window: &mut gpui::Window, path: gpui::Path, color: Hsla) {
    #[cfg(target_os = "linux")]
    window.erase_path(path, color.a);
    #[cfg(not(target_os = "linux"))]
    window.paint_path(path, color);
}

/// Erases what is under the sidebar, a rounded rectangle the size of the element it is in. It
/// is the one part of the main window that is see-through, so the desktop is told to blur
/// what is behind it and nothing more (Wayland).
pub fn sidebar(radius: f32, fallback: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            window.set_background_blur_bounds(bounds);
            if let Some(path) = shape(bounds, radius) {
                erase(window, path, fallback);
            }
        },
    )
    .absolute()
    .inset_0()
}

/// Which edge of a scrolled element a fade is on.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    /// What scrolled up, out of view above.
    Top,
    /// What is still to come, below.
    Bottom,
    /// What scrolled left, out of view (a row that scrolls sideways).
    Left,
    /// What is still to come, to the right.
    Right,
}

impl Edge {
    /// Whether it runs along the top or the bottom (else down a side).
    fn across(self) -> bool {
        matches!(self, Edge::Top | Edge::Bottom)
    }
}

/// Fades what scrolls up to the top edge of the element it is in into `material`, which is
/// see-through. Painting the material over it would be a darker band on the blurred desktop,
/// so each line of pixels is erased part-way and gets that much material back. Nothing shows
/// at rest. `clear` is the room above the first thing scrolled: by then it is all there.
pub fn fade(height: f32, clear: f32, material: Hsla, scroll: ScrollHandle) -> impl IntoElement {
    fade_at(Edge::Top, height, clear, material, scroll)
}

/// How far what a scrolled element hides runs past its `edge`, scrolled to `offset` of at
/// most `max`: nothing there fades when none does.
pub fn past(edge: Edge, offset: Point<Pixels>, max: Point<Pixels>) -> Pixels {
    let past = match edge {
        Edge::Top => -offset.y,
        Edge::Bottom => max.y + offset.y,
        Edge::Left => -offset.x,
        Edge::Right => max.x + offset.x,
    };
    past.max(px(0.))
}

/// How strongly the fade at `edge` of an element scrolled to `offset` of at most `max` shows
/// (0 to 1): growing with what runs past the edge (`past`), whole once that is `clear`
/// (design points) or more. With no `clear` it is whole as soon as anything is past.
pub fn strength(edge: Edge, offset: Point<Pixels>, max: Point<Pixels>, clear: f32) -> f32 {
    let past = crate::ui::from_screen(past(edge, offset, max));
    if past <= 0. {
        0.
    } else if clear <= 0. {
        1.
    } else {
        (past / clear).min(1.)
    }
}

/// `fade` at any edge: at the bottom, what is still below fades out there, until the end
/// is within `clear` of it; at the sides, the same for a row that scrolls sideways
/// (`height` is then its width). On an opaque material it is a plain, eased gradient.
pub fn fade_at(
    edge: Edge,
    height: f32,
    clear: f32,
    material: Hsla,
    scroll: ScrollHandle,
) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let strength = strength(edge, scroll.offset(), scroll.max_offset(), clear);
            if strength == 0. {
                return;
            }
            // Whole device pixels, or the lines' soft edges add up to stripes.
            let scale = window.scale_factor();
            let pixel = |at: Pixels| (f32::from(at) * scale).round();
            let (left, top, right, bottom) = (
                pixel(bounds.left()),
                pixel(bounds.top()),
                pixel(bounds.right()),
                pixel(bounds.bottom()),
            );
            let lines = (height * scale).round() as usize;
            // A line of pixels along the edge: a row, or a column at the sides.
            let line = |row: usize| {
                let row = row as f32;
                if edge.across() {
                    Bounds::new(
                        point(px(left / scale), px((top + row) / scale)),
                        size(px((right - left) / scale), px(1. / scale)),
                    )
                } else {
                    Bounds::new(
                        point(px((left + row) / scale), px(top / scale)),
                        size(px(1. / scale), px((bottom - top) / scale)),
                    )
                }
            };
            // Covered most at the edge itself.
            let covered = |row: usize| {
                let from_edge = match edge {
                    Edge::Top | Edge::Left => row,
                    Edge::Bottom | Edge::Right => lines.saturating_sub(row + 1),
                };
                strength * covered(from_edge as f32 / lines as f32)
            };
            // A layer each, so that all of it is erased before any is laid back.
            window.paint_layer(|window| {
                for row in 0..lines {
                    if let Some(path) = shape(line(row), 0.) {
                        let erased = erased(covered(row), material.a);
                        erase(
                            window,
                            path,
                            Hsla {
                                a: erased,
                                ..material
                            },
                        );
                    }
                }
            });
            window.paint_layer(|window| {
                for row in 0..lines {
                    let laid = material.a * covered(row);
                    let line = line(row);
                    // An underline: a plain rectangle, with no soft edges to add up.
                    let style = UnderlineStyle {
                        thickness: line.size.height,
                        color: Some(Hsla {
                            a: laid,
                            ..material
                        }),
                        wavy: false,
                    };
                    window.paint_underline(line.origin, line.size.width, &style);
                }
            });
        },
    )
    .absolute()
    .map(|d| match edge {
        Edge::Top => d.top_0().left_0().right_0().h(px(height)),
        Edge::Bottom => d.bottom_0().left_0().right_0().h(px(height)),
        Edge::Left => d.left_0().top_0().bottom_0().w(px(height)),
        Edge::Right => d.right_0().top_0().bottom_0().w(px(height)),
    })
}

/// A rounded pane on `material` that is more see-through than it, in the colour `tint`:
/// `opacity` is what it comes out at. A tinted quad alone comes out more opaque than the
/// material around it (its alpha composites over the material's), and less blur shows.
pub fn glass(radius: f32, material: Hsla, tint: Hsla, opacity: f32) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            window.paint_layer(|window| {
                if let Some(path) = shape(bounds, radius) {
                    let a = thinned(material.a, tint.a, opacity);
                    erase(window, path, Hsla { a, ..material });
                }
            });
            window.paint_layer(|window| {
                window.paint_quad(fill(bounds, tint).corner_radii(px(radius)));
            });
        },
    )
    .absolute()
    .inset_0()
}

/// How much of `material` to erase so that `added`, laid over what is left, brings it to
/// `opacity`.
fn thinned(material: f32, added: f32, opacity: f32) -> f32 {
    if material <= f32::EPSILON || added >= 1. {
        return 0.;
    }
    let left = (opacity - added) / (1. - added);
    (1. - left / material).clamp(0., 1.)
}

/// How much of what is under the fade is hidden, `at` of the way down it: eased at both ends.
pub fn covered(at: f32) -> f32 {
    let at = at.clamp(0., 1.);
    1. - at * at * (3. - 2. * at)
}

/// How much to erase so that laying `covered` of a material of this opacity over it leaves
/// exactly that material, with `1 - covered` of what was scrolled there showing.
fn erased(covered: f32, opacity: f32) -> f32 {
    let left = 1. - opacity * covered;
    if left <= f32::EPSILON {
        return 1.;
    }
    (1. - (1. - covered) / left).clamp(0., 1.)
}

fn shape(bounds: Bounds<Pixels>, radius: f32) -> Option<gpui::Path> {
    let (left, top) = (f32::from(bounds.left()), f32::from(bounds.top()));
    let (right, bottom) = (f32::from(bounds.right()), f32::from(bounds.bottom()));
    let r = radius
        .min((right - left) / 2.)
        .min((bottom - top) / 2.)
        .max(0.);
    // How far a cubic's controls reach along a quarter circle.
    let k = r * (1. - 0.552_284_8);
    let p = |x: f32, y: f32| point(px(x), px(y));
    let mut path = PathBuilder::fill();
    path.move_to(p(left + r, top));
    path.line_to(p(right - r, top));
    if r > 0. {
        path.cubic_bezier_to(p(right, top + r), p(right - k, top), p(right, top + k));
    }
    path.line_to(p(right, bottom - r));
    if r > 0. {
        path.cubic_bezier_to(
            p(right - r, bottom),
            p(right, bottom - k),
            p(right - k, bottom),
        );
    }
    path.line_to(p(left + r, bottom));
    if r > 0. {
        path.cubic_bezier_to(
            p(left, bottom - r),
            p(left + k, bottom),
            p(left, bottom - k),
        );
    }
    path.line_to(p(left, top + r));
    if r > 0. {
        path.cubic_bezier_to(p(left + r, top), p(left, top + k), p(left + k, top));
    }
    path.close();
    path.build().ok()
}

#[cfg(target_os = "macos")]
mod platform {
    use std::ffi::CStr;
    use std::sync::OnceLock;

    use objc2::ffi::class_replaceMethod;
    use objc2::runtime::{AnyClass, AnyObject, Imp, Sel};
    use objc2::{msg_send, sel};

    /// What GPUI's Metal renderer calls the pipeline that draws paths.
    const LABEL: &CStr = c"path_tiles";
    const ZERO: usize = 0;
    const ONE_MINUS_SOURCE_ALPHA: usize = 5;

    #[link(name = "Metal", kind = "framework")]
    unsafe extern "C" {
        fn MTLCopyAllDevices() -> *mut AnyObject;
    }

    type Build = unsafe extern "C" fn(
        &AnyObject,
        Sel,
        *mut AnyObject,
        *mut *mut AnyObject,
    ) -> *mut AnyObject;

    /// Each kind of GPU's class, and its own way to build a pipeline.
    static BUILDERS: OnceLock<Vec<(usize, Build)>> = OnceLock::new();

    extern "C" fn build(
        this: &AnyObject,
        sel: Sel,
        descriptor: *mut AnyObject,
        error: *mut *mut AnyObject,
    ) -> *mut AnyObject {
        let class = this.class() as *const AnyClass as usize;
        let original = BUILDERS
            .get()
            .and_then(|all| all.iter().find(|(kind, _)| *kind == class));
        let Some((_, original)) = original else {
            return std::ptr::null_mut();
        };
        // SAFETY: Metal's own arguments, passed on to the method this stands in for. Only
        // GPUI's path pipeline is changed, and only its blend.
        unsafe {
            if !descriptor.is_null() {
                let label: *mut AnyObject = msg_send![descriptor, label];
                if !label.is_null() {
                    let text: *const std::os::raw::c_char = msg_send![label, UTF8String];
                    if !text.is_null() && CStr::from_ptr(text) == LABEL {
                        let all: *mut AnyObject = msg_send![descriptor, colorAttachments];
                        let target: *mut AnyObject =
                            msg_send![all, objectAtIndexedSubscript: 0usize];
                        // Nothing of the path, and what is there less the path's coverage.
                        let _: () = msg_send![target, setSourceRGBBlendFactor: ZERO];
                        let _: () = msg_send![target, setSourceAlphaBlendFactor: ZERO];
                        let _: () =
                            msg_send![target, setDestinationRGBBlendFactor: ONE_MINUS_SOURCE_ALPHA];
                        let _: () = msg_send![target,
                            setDestinationAlphaBlendFactor: ONE_MINUS_SOURCE_ALPHA];
                    }
                }
            }
            original(this, sel, descriptor, error)
        }
    }

    pub fn install() {
        if BUILDERS.get().is_some() {
            return;
        }
        // SAFETY: on the main thread before any window. The replacement has the method's
        // signature, and every original is taken before any is replaced.
        unsafe {
            let sel = sel!(newRenderPipelineStateWithDescriptor:error:);
            let devices = MTLCopyAllDevices();
            if devices.is_null() {
                return;
            }
            let count: usize = msg_send![devices, count];
            let mut found: Vec<(usize, Build)> = Vec::new();
            for i in 0..count {
                let device: *mut AnyObject = msg_send![devices, objectAtIndex: i];
                let class = (*device).class();
                let kind = class as *const AnyClass as usize;
                if !found.iter().any(|(seen, _)| *seen == kind)
                    && let Some(original) = class.instance_method(sel)
                {
                    found.push((
                        kind,
                        std::mem::transmute::<Imp, Build>(original.implementation()),
                    ));
                }
            }
            let _: () = msg_send![devices, release];
            if BUILDERS.set(found).is_err() {
                return;
            }
            let replacement = std::mem::transmute::<
                extern "C" fn(
                    &AnyObject,
                    Sel,
                    *mut AnyObject,
                    *mut *mut AnyObject,
                ) -> *mut AnyObject,
                Imp,
            >(build);
            for (class, _) in BUILDERS.get().into_iter().flatten() {
                // Only used where the class inherits the method: id (id, SEL, id, id *).
                class_replaceMethod(
                    *class as *mut AnyClass,
                    sel,
                    replacement,
                    c"@@:@^@".as_ptr(),
                );
            }
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod platform {
    pub fn install() {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_open_mailbox_tint_keeps_the_sidebar_see_through() {
        // The sidebar's open row: the accent's tint, as see-through as the sidebar around it.
        for theme in [
            crate::theme::Theme::of(true),
            crate::theme::Theme::of(false),
        ] {
            let (material, tint) = (theme.sidebar.a, theme.selected.a);
            let erased = thinned(material, tint, material);
            let left = material * (1. - erased);
            assert!((tint + left * (1. - tint) - material).abs() < 1e-4);
            // Where the sidebar is opaque (off a Mac) there is nothing to erase.
            if material < 1. {
                assert!(erased > 0. && erased < 1.);
            } else {
                assert_eq!(erased, 0.);
            }
        }
    }

    #[test]
    fn the_fade_never_changes_the_material() {
        let material = 0.88;
        for step in 0..=20 {
            let hidden = covered(step as f32 / 20.);
            // Over a bare stretch of the sidebar: the material, exactly.
            let left = material * (1. - erased(hidden, material));
            let laid = material * hidden;
            assert!((laid + left * (1. - laid) - material).abs() < 1e-4);
        }
        assert_eq!((covered(0.), covered(1.)), (1., 0.));
    }
}
