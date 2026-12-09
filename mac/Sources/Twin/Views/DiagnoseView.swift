import SwiftUI

struct DiagnoseView: View {
    @Environment(AppState.self) private var state
    private let columns = [GridItem(.adaptive(minimum: 160), spacing: 10)]

    var body: some View {
        VStack(spacing: 14) {
            HStack {
                VStack(alignment: .leading, spacing: 2) {
                    Text("Both machines").font(.title2.weight(.semibold))
                    let blocking = state.sortedChecks.filter { $0.state == .fail }
                    if !blocking.isEmpty {
                        Text("Blocked by: " + blocking.map { "\($0.name) (\(sideLabel($0.side).lowercased()))" }.joined(separator: ", "))
                            .font(.caption).foregroundStyle(.red)
                    } else if state.diagnosed && !state.busy {
                        Text("All good").font(.caption).foregroundStyle(.green)
                    }
                }
                Spacer()
                BigButton(title: state.diagnosed ? "Check again" : "Check", symbol: "stethoscope", busy: state.busy,
                          prominent: !state.canContinue, size: .regular) {
                    Task { await state.diagnose() }
                }
            }
            if state.checks.isEmpty && state.busy {
                Spacer(); ProgressView("Checking…"); Spacer()
            } else {
                ScrollView {
                    LazyVGrid(columns: columns, spacing: 10) {
                        ForEach(state.sortedChecks) { c in CheckCard(check: c) }
                    }
                }
            }
        }
        .padding(24)
    }
}

struct CheckCard: View {
    @Environment(AppState.self) private var state
    let check: CheckResult
    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            HStack {
                SymbolIcon(name: check.symbol, size: 22, pulse: check.state == .running)
                Spacer()
                StatusGlyph(state: check.state)
            }
            Text(check.name).font(.headline).lineLimit(1)
            Text(sideLabel(check.side)).font(.caption2.weight(.medium)).foregroundStyle(.secondary)
                .padding(.horizontal, 6).padding(.vertical, 2)
                .background(.quaternary, in: Capsule())
            Text(check.msg).font(.caption).foregroundStyle(.secondary).lineLimit(2)
            if check.fixable {
                Button("Fix") { Task { await state.fix(check) } }.controlSize(.small).disabled(state.busy)
                    .accessibilityLabel("Fix \(check.name)")
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .card()
    }
}
