package io.github.devarix.kashiglass;

/** Optional JNI bridge for the Rust pixel engine. Java remains the safe fallback. */
final class NativeAutoIconPixels {
    private static final boolean AVAILABLE;
    static {
        boolean loaded;
        try {
            System.loadLibrary("kashiglass_native");
            loaded = true;
        } catch (LinkageError | SecurityException error) {
            loaded = false;
        }
        AVAILABLE = loaded;
    }

    private NativeAutoIconPixels() {}

    static boolean isAvailable() {
        return AVAILABLE;
    }

    static int[] silver(int[] pixels, int size) {
        if (!AVAILABLE) return null;
        try {
            int[] result = nativeSilver(pixels, size);
            return result != null && result.length == pixels.length ? result : null;
        } catch (LinkageError | RuntimeException error) {
            return null;
        }
    }

    private static native int[] nativeSilver(int[] pixels, int size);
}
