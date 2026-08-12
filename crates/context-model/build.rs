//! Declare the Android AICore bridge seam.
//!
//! The Android application build is responsible for compiling and linking the
//! JNI bridge. Cargo alone exercises the honest unavailable fallback.

fn main() {
    println!("cargo::rustc-check-cfg=cfg(aicore_bridge)");
}
