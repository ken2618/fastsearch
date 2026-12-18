// swift-tools-version: 6.2
import PackageDescription

let package = Package(
    name: "FastSearch",
    platforms: [.macOS(.v13), .iOS(.v16)],
    products: [
        .library(name: "FastSearch", targets: ["FastSearch"])
    ],
    targets: [
        .binaryTarget(name: "FastSearchFFI", path: "apple/FastSearchFFI.xcframework"),
        .target(name: "FastSearch", dependencies: ["FastSearchFFI"], path: "apple/Sources/FastSearch"),
        .testTarget(name: "FastSearchTests", dependencies: ["FastSearch"], path: "apple/Tests/FastSearchTests")
    ]
)
