// swift-tools-version:5.5

import PackageDescription

let package = Package(
  name: "tauri-plugin-browzy-mobile",
  platforms: [
    .iOS(.v15)
  ],
  products: [
    .library(
      name: "tauri-plugin-browzy-mobile",
      type: .static,
      targets: ["tauri-plugin-browzy-mobile"])
  ],
  dependencies: [
    .package(name: "Tauri", path: "../.tauri/tauri-api")
  ],
  targets: [
    .target(
      name: "tauri-plugin-browzy-mobile",
      dependencies: [
        .byName(name: "Tauri")
      ],
      path: "Sources")
  ]
)
