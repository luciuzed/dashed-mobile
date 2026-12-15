// swift-tools-version:5.9
import PackageDescription

let package = Package(
    name: "tauri-plugin-dashed-device",
    platforms: [.iOS(.v17)],
    products: [
        .library(name: "tauri-plugin-dashed-device", type: .static, targets: ["DashedDevice"])
    ],
    dependencies: [
        .package(name: "Tauri", path: "../.tauri/tauri-api")
    ],
    targets: [
        .target(name: "DashedDevice", dependencies: ["Tauri"], path: "Sources")
    ]
)

