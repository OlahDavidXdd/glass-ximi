# KashiGlass native pixel engine

This crate contains the CPU-only pixel transformation used by automatic silver
icon generation. Android launcher/Xposed integration and all Canvas,
Drawable, RenderNode and RuntimeShader work remain in Java because those APIs
are owned by the Android framework.

## Build and test

Run the portable Rust tests:

```sh
cargo test --manifest-path native/Cargo.toml --release
```

For Android, install the Android NDK, Rust Android targets and `cargo-ndk`,
then build from `launcher-addon`:

```sh
cargo install cargo-ndk --locked
cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 -t x86 \
  -o app/build/rustJniLibs build --release --manifest-path ../native/Cargo.toml
# The unit tests also load a host build of the library for the JNI parity test.
cargo build --release --manifest-path ../native/Cargo.toml
./gradlew :app:assembleDebug -PbuildRustNative=true
```

The Gradle property `buildRustNative=true` runs the native build before
Android's `preBuild` task. Ordinary Android Studio builds do not require Rust:
`NativeAutoIconPixels` catches a missing native library and uses the equivalent
Java implementation instead.

The JNI method returns a new array and leaves the input untouched, matching the
Java fallback. The transformation runs while generating a glyph, not
inside the per-frame Drawable draw callback.

## Performance status

This is an initial native port, not a proven speedup. JNI array transfer and
native allocation costs may outweigh the Rust computation for 128x128 icons.
Benchmark on the target Xiaomi device before making Rust mandatory or removing
the Java fallback.
