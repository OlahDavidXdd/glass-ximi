**Experimental pre-release.** Not tested on any physical device, including Xiaomi phones.

- Silver-icon pixel processing now has a Rust/JNI implementation with a Java fallback.
- Also includes per-frame allocation reductions in the icon apply path.
- No performance improvement has been measured or is claimed.
- ABIs: arm64-v8a, armeabi-v7a, x86_64, x86. Android 13+, root and LSPosed required.
- Version is still 0.24.0-test (code 25). This is a debug-signed build: see `signing.txt`.
  If Android refuses to install over your current copy, uninstall it first.

Checks run by CI before publishing: Rust tests, Java-only build, native build, JVM unit tests with
Java/Rust output parity, Android lint, Robolectric runtime tests, APK validation and ABI checks.
JNI loading inside the launcher under LSPosed still needs a device test.
