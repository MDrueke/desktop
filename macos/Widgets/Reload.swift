// Lets the app, which is Rust, have its widgets drawn again: WidgetKit is Swift alone.
// Built as Contents/Frameworks/libNimbraWidgets.dylib and called by `src/widgets.rs`.

import WidgetKit

/// Has macOS draw the widgets of this kind again, or calls `gone` with the kind, from any
/// thread, when none is on the desktop.
@_cdecl("nimbra_reload_widgets")
public func reloadWidgets(
    _ kind: UnsafePointer<CChar>, _ gone: @escaping @convention(c) (UnsafePointer<CChar>) -> Void
) {
    let kind = String(cString: kind)
    WidgetCenter.shared.getCurrentConfigurations { placed in
        if case .success(let placed) = placed, !placed.contains(where: { $0.kind == kind }) {
            kind.withCString(gone)
        } else {
            WidgetCenter.shared.reloadTimelines(ofKind: kind)
        }
    }
}
