# Rust calls this method over JNI (app/src/platform.rs). R8 cannot see that call.
-keep class androidx.core.content.FileProvider {
    public static android.net.Uri getUriForFile(android.content.Context, java.lang.String, java.io.File);
}
