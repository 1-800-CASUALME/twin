// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "Twin",
    platforms: [.macOS(.v15)],
    products: [
        .executable(name: "Twin", targets: ["Twin"]),
    ],
    dependencies: [
        // ProKit, vendored with git subtree so the Homebrew formula (which builds offline from
        // the release tarball) and a plain checkout both have it. No network at build time.
        .package(path: "../vendor/pro-kit"),
    ],
    targets: [
        .executableTarget(
            name: "Twin",
            dependencies: ["TwinPro"],
            path: "Sources/Twin",
            swiftSettings: [.unsafeFlags(["-parse-as-library"])]
        ),
        // Twin Pro: the Polar licence settings and the names of what Pro unlocks.
        .target(
            name: "TwinPro",
            dependencies: [.product(name: "ProKit", package: "pro-kit")],
            path: "Sources/TwinPro"
        ),
        .testTarget(name: "TwinProTests", dependencies: ["TwinPro"], path: "Tests/TwinProTests"),
    ]
)
