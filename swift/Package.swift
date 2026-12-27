// swift-tools-version:6.0
import PackageDescription

let package = Package(
    name: "RiceMathCheb",
    products: [
        .library(name: "RiceMathCheb", targets: ["RiceMathCheb"]),
        .executable(name: "RiceMathChebExample", targets: ["RiceMathChebExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathCheb", path: "Sources/CRiceMathCheb"),
        .target(name: "RiceMathCheb", dependencies: ["CRiceMathCheb"]),
        .executableTarget(name: "RiceMathChebExample", dependencies: ["RiceMathCheb"]),
        .testTarget(
            name: "RiceMathChebTests",
            dependencies: ["RiceMathCheb"],
            path: "tests/RiceMathChebTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
