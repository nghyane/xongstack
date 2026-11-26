import SwiftUI
import UIKit

@main
struct TodoApp: App {
    // The real Rust-backed service, saved in Application Support; the view model lives as long
    // as the app (not rebuilt with `body`). Previews/tests use `TodoServiceProxyMock` instead.
    @State private var viewModel = TodoListScreenViewModel(todoService: TodoServiceProxy.persistent())

    init() {
        Self.styleNavigationTitles()
    }

    var body: some Scene {
        WindowGroup {
            NavigationStack {
                TodoListScreen(viewModel: viewModel)
            }
            .tint(DS.Colors.accent)
            .environment(\.locale, Locale(identifier: "vi_VN")) // UI copy is Vietnamese (spec)
            // Light / dark follow the system.
        }
    }

    /// The list title is display text: Be Vietnam Pro in the `display` role (large) and at
    /// headline size when collapsed, both scaled with Dynamic Type. Falls back to SF Pro if
    /// the bundled font is missing.
    private static func styleNavigationTitles() {
        let display = DS.Typescale.display
        let name = DS.Typography.brandFontName(weight: display.weight)
        let large = UIFont(name: name, size: display.size)
            ?? .systemFont(ofSize: display.size, weight: .semibold)
        let inline = UIFont(name: name, size: DS.Typescale.headline.size)
            ?? .systemFont(ofSize: DS.Typescale.headline.size, weight: .semibold)
        let bar = UINavigationBar.appearance()
        bar.largeTitleTextAttributes = [.font: UIFontMetrics(forTextStyle: .largeTitle).scaledFont(for: large)]
        bar.titleTextAttributes = [.font: UIFontMetrics(forTextStyle: .headline).scaledFont(for: inline)]
    }
}
