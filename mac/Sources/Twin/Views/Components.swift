import SwiftUI

func humanBytes(_ b: Int64) -> String {
    let f = ByteCountFormatter(); f.countStyle = .file; f.allowsNonnumericFormatting = false
    return f.string(fromByteCount: b)
}

/// The one set of words for a check's side, the same in the Mac app and the terminal app
/// (`twin_core::diagnose::side_label`). The side ids come from the core.
func sideLabel(_ side: String) -> String {
    switch side {
    case "local": "This machine"
    case "peer": "Other machine"
    default: "Link"
    }
}

/// What "Mac" or "Linux" a discovered machine runs, for its subtitle.
func osName(_ os: String) -> String {
    switch os {
    case "macos": "Mac"
    case "linux": "Linux"
    default: os.capitalized
    }
}

/// Status of a row once something has happened to it. Pending draws nothing: an empty pip on
/// every row before anything has run says nothing.
struct StatusGlyph: View {
    let state: StepState
    var body: some View {
        Group {
            switch state {
            case .pending: Color.clear
            case .running: ProgressView().controlSize(.mini)
            case .ok: Image(systemName: "checkmark.circle.fill").foregroundStyle(.green)
            case .warn: Image(systemName: "exclamationmark.triangle.fill").foregroundStyle(.orange)
            case .fail: Image(systemName: "xmark.circle.fill").foregroundStyle(.red)
            case .skipped: Image(systemName: "minus.circle").foregroundStyle(.tertiary)
            }
        }
        .frame(width: 16, height: 16)
        .accessibilityElement()
        .accessibilityLabel(label)
        .accessibilityHidden(state == .pending)
    }
    private var label: String {
        switch state {
        case .pending: ""
        case .running: "Running"
        case .ok: "Done"
        case .warn: "Warning"
        case .fail: "Failed"
        case .skipped: "Skipped"
        }
    }
}

/// The step's own action (Find, Check, Sync). It is the screen's one prominent button until it
/// has done its job; then Continue in the bottom bar takes over.
struct BigButton: View {
    let title: String
    let symbol: String
    let busy: Bool
    var prominent = true
    var size: ControlSize = .large
    let action: () -> Void
    var body: some View {
        let button = Button(action: action) {
            HStack(spacing: 10) {
                if busy { ProgressView().controlSize(.small) } else { Image(systemName: symbol) }
                Text(title)
            }
            .font(.title3.weight(.medium))
            .frame(minWidth: 240)
            .padding(.vertical, 6)
        }
        .controlSize(size)
        .disabled(busy)
        if prominent { button.buttonStyle(.borderedProminent) } else { button.buttonStyle(.bordered) }
    }
}

struct SymbolIcon: View {
    let name: String
    var size: CGFloat = 28
    var pulse = false
    var tint: Color = .accentColor
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    var body: some View {
        Image(systemName: name)
            .font(.system(size: size, weight: .regular))
            .symbolRenderingMode(.hierarchical)
            .foregroundStyle(tint)
            .symbolEffect(.pulse, isActive: pulse && !reduceMotion)
            .frame(width: size + 12, height: size + 12)
            .accessibilityHidden(true)
    }
}

/// Cards keep the same neutral hairline in every state. Selection is a fill, never a coloured
/// edge.
struct CardBackground: ViewModifier {
    var selected = false
    var disabled = false
    func body(content: Content) -> some View {
        let shape = RoundedRectangle(cornerRadius: 12, style: .continuous)
        content
            .padding(12)
            // The first background sits closest to the content, so the wash lies over the fill.
            .background(selected ? Color.accentColor.opacity(0.10) : .clear, in: shape)
            .background(.background.secondary, in: shape)
            .overlay(shape.strokeBorder(Color.primary.opacity(0.08), lineWidth: 1))
            .opacity(disabled ? 0.45 : 1)
    }
}
extension View { func card(selected: Bool = false, disabled: Bool = false) -> some View { modifier(CardBackground(selected: selected, disabled: disabled)) } }

/// A message in the bottom bar. Errors are red, like a failed step; notices (what to do next)
/// are orange, like a warning.
struct MessageBanner: View {
    enum Tone { case error, notice }
    let text: String
    var tone: Tone = .error
    let dismiss: () -> Void
    var body: some View {
        let color: Color = tone == .error ? .red : .orange
        HStack(spacing: 8) {
            Image(systemName: tone == .error ? "xmark.circle.fill" : "exclamationmark.triangle.fill")
                .foregroundStyle(color)
                .accessibilityLabel(tone == .error ? "Error" : "Note")
            Text(text).font(.callout).lineLimit(3)
            Spacer()
            Button("Dismiss", systemImage: "xmark", action: dismiss).buttonStyle(.plain).labelStyle(.iconOnly)
        }
        .padding(10)
        .background(color.opacity(0.12), in: RoundedRectangle(cornerRadius: 8))
    }
}
