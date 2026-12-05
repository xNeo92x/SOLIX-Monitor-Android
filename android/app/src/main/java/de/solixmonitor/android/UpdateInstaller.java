package de.solixmonitor.android;

import android.content.Context;
import android.content.Intent;
import android.net.Uri;
import android.os.Build;
import android.provider.Settings;

import androidx.core.content.FileProvider;

import java.io.File;

/**
 * Übergibt eine geladene Update-APK an den Paketinstaller von Android.
 * Wird aus Rust über JNI aufgerufen (siehe src/installer.rs).
 */
public final class UpdateInstaller {
    /** Installationsdialog geöffnet. */
    public static final int STARTED = 0;
    /** Erst "Unbekannte Apps installieren" erlauben – Einstellungen geöffnet. */
    public static final int PERMISSION_NEEDED = 1;
    /** APK nicht gefunden. */
    public static final int MISSING = 2;

    private UpdateInstaller() {}

    /** Ordner für geladene APKs (Cache, wird von FileProvider freigegeben). */
    public static String updateDir(Context context) {
        File dir = new File(context.getCacheDir(), "updates");
        //noinspection ResultOfMethodCallIgnored
        dir.mkdirs();
        return dir.getAbsolutePath();
    }

    public static int install(Context context, String path) {
        File apk = new File(path);
        if (!apk.isFile()) {
            return MISSING;
        }
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O
                && !context.getPackageManager().canRequestPackageInstalls()) {
            Intent settings = new Intent(
                    Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES,
                    Uri.parse("package:" + context.getPackageName()));
            settings.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
            context.startActivity(settings);
            return PERMISSION_NEEDED;
        }
        Uri uri = FileProvider.getUriForFile(context, context.getPackageName() + ".updates", apk);
        Intent intent = new Intent(Intent.ACTION_VIEW);
        intent.setDataAndType(uri, "application/vnd.android.package-archive");
        intent.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION | Intent.FLAG_ACTIVITY_NEW_TASK);
        context.startActivity(intent);
        return STARTED;
    }
}
