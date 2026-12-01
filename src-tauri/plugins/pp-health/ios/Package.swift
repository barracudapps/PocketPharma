// swift-tools-version:5.5
import PackageDescription

let package = Package(
  name: "tauri-plugin-pp-health",
  platforms: [
    .macOS(.v10_13),
    .iOS(.v15),
  ],
  products: [
    .library(
      name: "tauri-plugin-pp-health",
      type: .static,
      targets: ["tauri-plugin-pp-health"])
  ],
  dependencies: [
    .package(name: "Tauri", path: "../.tauri/tauri-api")
  ],
  targets: [
    .target(
      name: "tauri-plugin-pp-health",
      dependencies: [
        .byName(name: "Tauri")
      ],
      path: "Sources")
  ]
)
