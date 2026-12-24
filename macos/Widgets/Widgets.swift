// Nimbra's desktop widgets: Unread, Accounts and Inbox.
//
// macOS starts this program when a widget has to be drawn, and ends it after. It opens none
// of Nimbra's files: it asks the running app what to show (`Nimbra.ask`, answered by
// `src/widgets.rs`) and draws that. macOS keeps the picture until the app has it drawn again.

import SwiftUI
import WidgetKit

@main
struct NimbraWidgets: WidgetBundle {
    var body: some Widget {
        UnreadWidget()
        AccountsWidget()
        InboxWidget()
    }
}

struct UnreadWidget: Widget {
    var body: some WidgetConfiguration {
        StaticConfiguration(kind: "unread", provider: Provider(kind: "unread")) { entry in
            Frame(entry: entry) { UnreadView(content: $0) }
        }
        .configurationDisplayName("widgets-gallery-unread")
        .description("widgets-gallery-unread-about")
        .supportedFamilies([.systemSmall])
    }
}

struct AccountsWidget: Widget {
    var body: some WidgetConfiguration {
        StaticConfiguration(kind: "accounts", provider: Provider(kind: "accounts")) { entry in
            Frame(entry: entry) { AccountsView(content: $0) }
        }
        .configurationDisplayName("widgets-gallery-accounts")
        .description("widgets-gallery-accounts-about")
        .supportedFamilies([.systemSmall, .systemMedium])
    }
}

struct InboxWidget: Widget {
    var body: some WidgetConfiguration {
        StaticConfiguration(kind: "inbox", provider: Provider(kind: "inbox")) { entry in
            Frame(entry: entry) { InboxView(content: $0) }
        }
        .configurationDisplayName("widgets-gallery-inbox")
        .description("widgets-gallery-inbox-about")
        .supportedFamilies([.systemMedium, .systemLarge])
    }
}

// MARK: What they show

/// What the app answers (`Content` in `src/widgets.rs`), in its own language.
struct Content: Decodable {
    struct Account: Decodable {
        var name: String
        var count: String
        var unread: Bool
        var color: String?
        var link: String
    }

    struct Conversation: Decodable {
        var sender: String
        var subject: String
        var time: String
        var unread: Bool
        var color: String?
        var link: String
    }

    var title: String
    var count: String
    var caption: String
    var accounts: [Account]
    var conversations: [Conversation]
    var empty: String
    var unread: String

    /// Made-up mail, for the gallery and for the grey shapes macOS draws first. Looking at the
    /// gallery never has the user's mail drawn, and so kept by macOS.
    private static let madeUp = Content(
        title: "",
        count: "12",
        caption: String(localized: "widgets-gallery-unread"),
        accounts: [
            Account(name: "mira@example.com", count: "8", unread: true, color: "#8b7cff", link: ""),
            Account(name: "studio@example.com", count: "4", unread: true, color: "#e8590c", link: ""),
            Account(name: "home@example.com", count: "0", unread: false, color: "#2f9e44", link: ""),
        ],
        conversations: [
            conversation("Jonas Weber", String(localized: "widgets-gallery-sample-lunch"), "9:41", true),
            conversation("Aiko Tanaka", String(localized: "widgets-gallery-sample-photos"), "9:12", true),
            conversation("Lena Novak", String(localized: "widgets-gallery-sample-notes"), "8:30", false),
        ],
        empty: "",
        unread: "")

    private static func conversation(
        _ sender: String, _ subject: String, _ time: String, _ unread: Bool
    ) -> Conversation {
        Conversation(sender: sender, subject: subject, time: time, unread: unread, link: "")
    }

    /// The sample as the widget of this kind has it.
    static func sample(of kind: String) -> Content {
        var content = madeUp
        switch kind {
        case "accounts": content.title = String(localized: "widgets-gallery-accounts")
        case "inbox":
            content.title = String(localized: "widgets-gallery-inbox")
            content.caption = ""
        default: content.accounts.removeAll { !$0.unread }
        }
        return content
    }
}

struct Entry: TimelineEntry {
    let date: Date
    /// Nothing while Nimbra is closed.
    let content: Content?
}

struct Provider: TimelineProvider {
    let kind: String

    func placeholder(in context: Context) -> Entry {
        Entry(date: .now, content: .sample(of: kind))
    }

    func getSnapshot(in context: Context, completion: @escaping (Entry) -> Void) {
        if context.isPreview {
            return completion(Entry(date: .now, content: .sample(of: kind)))
        }
        DispatchQueue.global(qos: .userInitiated).async {
            completion(Entry(date: .now, content: Nimbra.ask(kind)))
        }
    }

    /// Drawn again when the app asks (`Reload.swift`), and past midnight, when "9:41" becomes
    /// "Yesterday". With Nimbra closed it is asked again now and then: opening it has them
    /// drawn at once.
    func getTimeline(in context: Context, completion: @escaping (Timeline<Entry>) -> Void) {
        DispatchQueue.global(qos: .userInitiated).async {
            let content = Nimbra.ask(kind)
            let midnight = Calendar.current.nextDate(
                after: .now, matching: DateComponents(hour: 0, minute: 1),
                matchingPolicy: .nextTime)
            let next = content == nil ? nil : midnight
            completion(
                Timeline(
                    entries: [Entry(date: .now, content: content)],
                    policy: .after(next ?? .now.addingTimeInterval(30 * 60))))
        }
    }
}

enum Nimbra {
    /// Its socket (`SOCKET` in `src/widgets.rs`), under the user's own home folder: this
    /// program's is its sandbox's. The one thing outside it that `widgets.entitlements` lets
    /// it reach.
    private static let socketPath = getpwuid(getuid())?.pointee.pw_dir.map {
        String(cString: $0) + "/Library/Application Support/Nimbra/widget.sock"
    }

    /// Asks the running app what the widget of this kind shows. Nothing when it is closed or
    /// says nothing in time. Blocking.
    static func ask(_ kind: String) -> Content? {
        guard let socketPath else { return nil }
        let connection = socket(AF_UNIX, SOCK_STREAM, 0)
        guard connection >= 0 else { return nil }
        defer { close(connection) }
        var patience = timeval(tv_sec: 5, tv_usec: 0)
        let size = socklen_t(MemoryLayout<timeval>.size)
        setsockopt(connection, SOL_SOCKET, SO_RCVTIMEO, &patience, size)
        setsockopt(connection, SOL_SOCKET, SO_SNDTIMEO, &patience, size)
        var one: Int32 = 1
        setsockopt(
            connection, SOL_SOCKET, SO_NOSIGPIPE, &one, socklen_t(MemoryLayout<Int32>.size))

        var address = sockaddr_un()
        address.sun_family = sa_family_t(AF_UNIX)
        let path = Array(socketPath.utf8CString)
        guard path.count <= MemoryLayout.size(ofValue: address.sun_path) else { return nil }
        withUnsafeMutableBytes(of: &address.sun_path) { room in
            path.withUnsafeBytes { room.copyMemory(from: $0) }
        }
        let connected = withUnsafePointer(to: &address) {
            $0.withMemoryRebound(to: sockaddr.self, capacity: 1) {
                connect(connection, $0, socklen_t(MemoryLayout<sockaddr_un>.size))
            }
        }
        guard connected == 0 else { return nil }

        let line = Array((kind + "\n").utf8)
        guard write(connection, line, line.count) == line.count else { return nil }
        var answer = Data()
        var chunk = [UInt8](repeating: 0, count: 16 * 1024)
        while true {
            let count = read(connection, &chunk, chunk.count)
            if count < 0 { return nil }
            if count == 0 { break }
            answer.append(contentsOf: chunk[..<count])
        }
        return try? JSONDecoder().decode(Content.self, from: answer)
    }
}

// MARK: How they look

/// What every widget has: its background, and what it says while Nimbra is closed.
struct Frame<Inside: View>: View {
    let entry: Entry
    @ViewBuilder let inside: (Content) -> Inside

    var body: some View {
        Group {
            if let content = entry.content {
                inside(content)
            } else {
                VStack(alignment: .leading, spacing: 0) {
                    Mark()
                    Spacer()
                    Text("widgets-closed")
                        .font(.system(size: 13))
                        .foregroundStyle(Ink.second)
                }
                .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .leading)
            }
        }
        .widgetURL(URL(string: "nimbra://inbox"))
        .containerBackground(Ink.surface, for: .widget)
    }
}

struct UnreadView: View {
    let content: Content

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            Mark()
            Spacer()
            Text(content.count)
                .font(.system(size: 46, weight: .semibold))
                .monospacedDigit()
                .minimumScaleFactor(0.5)
                .foregroundStyle(Ink.first)
                .contentTransition(.numericText())
            Text(content.caption)
                .font(.system(size: 13))
                .foregroundStyle(Ink.second)
            HStack(spacing: 5) {
                ForEach(Array(content.accounts.prefix(8).enumerated()), id: \.offset) {
                    Dot(color: $1.color)
                }
            }
            .frame(height: 8)
            .padding(.top, 8)
            .accessibilityElement(children: .ignore)
            .accessibilityLabel(
                content.accounts.map { "\($0.name), \($0.count)" }.joined(separator: "; "))
            .accessibilityHidden(content.accounts.isEmpty)
        }
        .lineLimit(1)
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .leading)
    }
}

struct AccountsView: View {
    let content: Content
    @Environment(\.widgetFamily) private var family

    private static let rows = 4

    /// The accounts of each column: one in a small widget, and in a medium one too until
    /// they need two, as long as each other. What has no room is counted in the last place.
    private var columns: [[Content.Account]] {
        let small = family == .systemSmall
        let room = small || content.accounts.count <= Self.rows ? Self.rows : 2 * Self.rows
        var shown = content.accounts
        if shown.count > room {
            let left = shown.count - (room - 1)
            shown = shown.prefix(room - 1) + [
                Content.Account(name: "+\(left)", count: "", unread: false, link: "nimbra://inbox")
            ]
        }
        let length = shown.count <= Self.rows ? Self.rows : (shown.count + 1) / 2
        return stride(from: 0, to: shown.count, by: length).map {
            Array(shown[$0..<min($0 + length, shown.count)])
        }
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            Heading(content.title)
            HStack(alignment: .top, spacing: 24) {
                ForEach(Array(columns.enumerated()), id: \.offset) { _, accounts in
                    VStack(alignment: .leading, spacing: 9) {
                        ForEach(Array(accounts.enumerated()), id: \.offset) { _, account in
                            Opens(account.link) { row(account) }
                        }
                    }
                    .frame(maxWidth: .infinity, alignment: .leading)
                }
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
    }

    private func row(_ account: Content.Account) -> some View {
        HStack(spacing: 7) {
            if !account.count.isEmpty {
                Dot(color: account.color)
            }
            Text(account.name)
                .foregroundStyle(account.count.isEmpty ? Ink.second : Ink.first)
            Spacer(minLength: 4)
            Text(account.count)
                .fontWeight(account.unread ? .semibold : .regular)
                .monospacedDigit()
                .foregroundStyle(account.unread ? Ink.first : Ink.third)
                .contentTransition(.numericText())
        }
        .font(.system(size: 13))
        .lineLimit(1)
        .accessibilityElement(children: .combine)
    }
}

struct InboxView: View {
    let content: Content
    @Environment(\.widgetFamily) private var family
    @Environment(\.widgetRenderingMode) private var mode

    private var room: Int { family == .systemLarge ? 7 : 3 }

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            HStack(alignment: .firstTextBaseline) {
                Heading(content.title)
                Spacer()
                Text(content.caption)
                    .font(.system(size: 12))
                    .foregroundStyle(Ink.second)
                    .contentTransition(.numericText())
            }
            .padding(.bottom, 8)
            if content.conversations.isEmpty {
                Text(content.empty)
                    .font(.system(size: 13))
                    .foregroundStyle(Ink.second)
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
            }
            let shown = content.conversations.prefix(room)
            ForEach(Array(shown.enumerated()), id: \.offset) { place, conversation in
                if place > 0 {
                    // A full widget shares out what height is left; the few rows of another
                    // stay together at the top.
                    Spacer(minLength: shown.count < room ? 10 : 0)
                }
                Opens(conversation.link) { row(conversation) }
            }
            if !shown.isEmpty, shown.count < room {
                Spacer(minLength: 0)
                    .layoutPriority(1)
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
    }

    private func row(_ conversation: Content.Conversation) -> some View {
        HStack(alignment: .top, spacing: 8) {
            Dot(color: nil)
                .padding(.top, 4)
                .opacity(conversation.unread ? 1 : 0)
                .accessibilityLabel(content.unread)
                .accessibilityHidden(!conversation.unread)
            VStack(alignment: .leading, spacing: 1) {
                HStack(alignment: .firstTextBaseline) {
                    Text(conversation.sender)
                        .font(.system(size: 13, weight: conversation.unread ? .semibold : .regular))
                        .foregroundStyle(Ink.first)
                    Spacer(minLength: 8)
                    Text(conversation.time)
                        .font(.system(size: 11))
                        .monospacedDigit()
                        .foregroundStyle(Ink.second)
                        .layoutPriority(1)
                }
                Text(conversation.subject)
                    .font(.system(size: 12))
                    .foregroundStyle(Ink.second)
            }
            // Tells the account by its colour alone, so not where macOS paints all in one.
            if let color = conversation.color, mode != .accented {
                Capsule()
                    .fill(Color(hex: color) ?? Ink.accent)
                    .frame(width: 3, height: 30)
            }
        }
        .lineLimit(1)
        .privacySensitive()
        .accessibilityElement(children: .combine)
    }
}

/// Opens a link in Nimbra where macOS lets part of a widget be clicked: a small one is
/// clicked whole (`widgetURL`).
struct Opens<Label: View>: View {
    let link: String
    let label: Label
    @Environment(\.widgetFamily) private var family

    init(_ link: String, @ViewBuilder label: () -> Label) {
        self.link = link
        self.label = label()
    }

    var body: some View {
        if family != .systemSmall, let url = URL(string: link) {
            Link(destination: url) { label.contentShape(Rectangle()) }
        } else {
            label
        }
    }
}

struct Heading: View {
    let title: String

    init(_ title: String) {
        self.title = title
    }

    var body: some View {
        Text(title)
            .font(.system(size: 14, weight: .semibold))
            .foregroundStyle(Ink.accent)
            .widgetAccentable()
            .lineLimit(1)
    }
}

/// An account's colour, or the accent.
struct Dot: View {
    let color: String?

    var body: some View {
        Circle()
            .fill(color.flatMap { Color(hex: $0) } ?? Ink.accent)
            .widgetAccentable()
            .frame(width: 8, height: 8)
    }
}

/// Nimbra's mark, as in the menu bar.
struct Mark: View {
    var body: some View {
        if let path = Bundle.main.url(forResource: "mark", withExtension: "png"),
            let image = NSImage(contentsOf: path)
        {
            Image(nsImage: image)
                .renderingMode(.template)
                .resizable()
                .scaledToFit()
                .foregroundStyle(Ink.accent)
                .widgetAccentable()
                .frame(height: 18)
                .accessibilityHidden(true)
        }
    }
}

/// Nimbra's own colours (`src/theme.rs`), light and dark.
enum Ink {
    static let surface = pair(0xFFFFFF, 0x0E0E14)
    static let first = Shade(color: pair(0x17161C, 0xF5F3EF), strength: 1)
    static let second = Shade(color: pair(0x6A6872, 0x918F9A), strength: 0.7)
    static let third = Shade(color: pair(0x6F6D7A, 0x898895), strength: 0.7)
    static let accent = pair(0x6E5CF6, 0x8B7CFF)

    private static func pair(_ light: UInt32, _ dark: UInt32) -> Color {
        Color(
            nsColor: NSColor(name: nil) { appearance in
                let isDark = appearance.bestMatch(from: [.aqua, .darkAqua]) == .darkAqua
                return NSColor(rgb: isDark ? dark : light)
            })
    }
}

/// A colour of text. Behind a window, and in the clear and tinted styles, macOS paints a widget
/// in one colour and keeps only how opaque each part is: there, what matters less is fainter.
struct Shade: ShapeStyle {
    let color: Color
    let strength: Double

    func resolve(in environment: EnvironmentValues) -> Color {
        environment.widgetRenderingMode == .accented ? .white.opacity(strength) : color
    }
}

extension Color {
    /// `#rrggbb`, or nothing.
    init?(hex: String) {
        guard hex.hasPrefix("#"), hex.count == 7, let rgb = UInt32(hex.dropFirst(), radix: 16)
        else { return nil }
        self.init(nsColor: NSColor(rgb: rgb))
    }
}

extension NSColor {
    convenience init(rgb: UInt32) {
        self.init(
            srgbRed: CGFloat(rgb >> 16 & 0xFF) / 255, green: CGFloat(rgb >> 8 & 0xFF) / 255,
            blue: CGFloat(rgb & 0xFF) / 255, alpha: 1)
    }
}
