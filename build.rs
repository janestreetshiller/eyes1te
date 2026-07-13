fn main() {
    println!("cargo:rerun-if-changed=build.rs");

    // Apple's standalone Command Line Tools keep Swift compatibility archives
    // here, while full Xcode keeps them under its selected developer directory.
    // ScreenCaptureKit's Swift bridge needs this search path at final link time.
    let candidates = [
        "/Library/Developer/CommandLineTools/usr/lib/swift/macosx",
        "/Applications/Xcode.app/Contents/Developer/Toolchains/XcodeDefault.xctoolchain/usr/lib/swift/macosx",
    ];
    for candidate in candidates {
        if std::path::Path::new(candidate).is_dir() {
            println!("cargo:rustc-link-search=native={candidate}");
        }
    }
}
