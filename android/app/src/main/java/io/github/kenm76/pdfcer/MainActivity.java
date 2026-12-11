package io.github.kenm76.pdfcer;

import android.content.ContentResolver;
import android.content.Intent;
import android.database.Cursor;
import android.net.Uri;
import android.os.Bundle;
import android.print.PrintManager;
import android.provider.OpenableColumns;
import android.webkit.MimeTypeMap;

import androidx.core.graphics.Insets;
import androidx.core.view.WindowInsetsCompat;

import com.google.androidgamesdk.GameActivity;

import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.io.OutputStream;
import java.util.concurrent.SynchronousQueue;

/**
 * Hosts the Rust program, which lives in libpdfcer_android.so. The only Java
 * behaviour is what Android allows only an Activity to do: run the system
 * document picker, place a saved file where the operator chooses, show the
 * system print dialog, receive a document another app opens in pdfcer, and
 * report where the system bars cover the window. The Rust side calls {@link #pickDocuments} and
 * {@link #placeDocument} from threads of its own and blocks until the operator
 * answers.
 */
public class MainActivity extends GameActivity {
    static {
        System.loadLibrary("pdfcer_android");
    }

    private static final int PICK = 1;
    private final SynchronousQueue<String> picked = new SynchronousQueue<>();
    private static final int PLACE = 2;
    private final SynchronousQueue<Boolean> placed = new SynchronousQueue<>();
    /** The file the open create-document picker is placing. */
    private volatile String placing;

    /**
     * Shows the create-document picker suggesting {@code name} and copies the
     * local file {@code path} to the document chosen.
     *
     * @return true once copied; false when cancelled or the copy failed
     */
    public boolean placeDocument(String path, String name) {
        runOnUiThread(() -> {
            placing = path;
            Intent intent = new Intent(Intent.ACTION_CREATE_DOCUMENT);
            intent.addCategory(Intent.CATEGORY_OPENABLE);
            intent.setType(mimeOf(name));
            intent.putExtra(Intent.EXTRA_TITLE, name);
            startActivityForResult(intent, PLACE);
        });
        try {
            return placed.take();
        } catch (InterruptedException e) {
            Thread.currentThread().interrupt();
            return false;
        }
    }

    /**
     * Shows the system print dialog for the local PDF {@code path}, titled
     * {@code name}, and returns once it is up. The dialog owns the file from
     * then on and deletes it when it closes; on false the caller still owns it.
     *
     * @return true when the dialog opened; false when Android refused it, as it
     *     does while this activity is not in front
     */
    public boolean printDocument(String path, String name) {
        SynchronousQueue<Boolean> shown = new SynchronousQueue<>();
        runOnUiThread(() -> {
            boolean ok = false;
            try {
                PrintManager printing = getSystemService(PrintManager.class);
                printing.print(name, new FilePrintAdapter(this, new File(path), name), null);
                ok = true;
            } catch (RuntimeException e) {
                android.util.Log.w("pdfcer", "the print service refused", e);
            }
            try {
                shown.put(ok);
            } catch (InterruptedException e) {
                Thread.currentThread().interrupt();
            }
        });
        try {
            return shown.take();
        } catch (InterruptedException e) {
            Thread.currentThread().interrupt();
            return false;
        }
    }

    /**
     * Opens a web, mail or telephone address in whichever app handles it.
     *
     * @return false for any other address, or when no app takes it
     */
    public boolean openAddress(String address) {
        Uri uri = Uri.parse(address);
        String scheme = uri.getScheme() == null ? "" : uri.getScheme().toLowerCase(java.util.Locale.ROOT);
        if (!java.util.Arrays.asList("http", "https", "mailto", "tel").contains(scheme)) return false;
        try {
            startActivity(new Intent(Intent.ACTION_VIEW, uri.normalizeScheme()));
            return true;
        } catch (RuntimeException e) {
            return false;
        }
    }

    /** The MIME type Android knows for the name's extension, else a generic one. */
    private static String mimeOf(String name) {
        int dot = name.lastIndexOf('.');
        String ext = dot < 0 ? "" : name.substring(dot + 1).toLowerCase(java.util.Locale.ROOT);
        String mime = MimeTypeMap.getSingleton().getMimeTypeFromExtension(ext);
        return mime != null ? mime : "application/octet-stream";
    }

    /** Copies {@code path} into the content URI; false on any failure. */
    private boolean copyOut(String path, Uri uri) {
        try (InputStream in = new FileInputStream(path);
             OutputStream os = getContentResolver().openOutputStream(uri, "wt")) {
            if (os == null) return false;
            byte[] buf = new byte[1 << 16];
            for (int n; (n = in.read(buf)) > 0; ) os.write(buf, 0, n);
            return true;
        } catch (java.io.IOException | RuntimeException e) {
            return false;
        }
    }

    /**
     * Shows the document picker and copies each chosen document into the
     * app's cache, because the engine reads files by path and a picked
     * document is a content URI.
     *
     * @param multiple whether several documents may be chosen
     * @param mimeTypes the accepted MIME types, one per line
     * @return the local paths, one per line; empty when cancelled
     */
    public String pickDocuments(boolean multiple, String mimeTypes) {
        runOnUiThread(() -> {
            Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT);
            intent.addCategory(Intent.CATEGORY_OPENABLE);
            String[] types = mimeTypes.split("\n");
            intent.setType(types.length == 1 ? types[0] : "*/*");
            if (types.length > 1) intent.putExtra(Intent.EXTRA_MIME_TYPES, types);
            intent.putExtra(Intent.EXTRA_ALLOW_MULTIPLE, multiple);
            startActivityForResult(intent, PICK);
        });
        try {
            return picked.take();
        } catch (InterruptedException e) {
            Thread.currentThread().interrupt();
            return "";
        }
    }

    /** Queues a document copied from a VIEW intent; see crate pdfcer-android, module viewed. */
    private static native void nativeViewed(String path);

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        if (savedInstanceState == null) receive(getIntent());
    }

    /**
     * Back at the top of the app leaves it running behind the launcher, as
     * Home does, instead of finishing the activity: finishing ends the native
     * program and the next launch would start with nothing open.
     */
    @Override
    public void onBackPressed() {
        moveTaskToBack(true);
    }

    @Override
    protected void onNewIntent(Intent intent) {
        super.onNewIntent(intent);
        receive(intent);
    }

    /** Copies a VIEW intent's document into the cache, off the UI thread, and hands it over. */
    private void receive(Intent intent) {
        if (intent == null || !Intent.ACTION_VIEW.equals(intent.getAction())) return;
        final Uri uri = intent.getData();
        if (uri == null) return;
        new Thread(() -> {
            String path = copyToCache(uri);
            if (path != null) nativeViewed(path);
        }).start();
    }

    /**
     * The window edges the status bar, navigation bar and display cutout cover,
     * in physical pixels, as "left top right bottom".
     */
    public String systemBarInsets() {
        Insets i = getWindowInsets(WindowInsetsCompat.Type.systemBars() | WindowInsetsCompat.Type.displayCutout());
        return i.left + " " + i.top + " " + i.right + " " + i.bottom;
    }

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        super.onActivityResult(requestCode, resultCode, data);
        if (requestCode == PLACE) {
            final Uri target = resultCode == RESULT_OK && data != null ? data.getData() : null;
            final String source = placing;
            new Thread(() -> {
                boolean ok = target != null && source != null && copyOut(source, target);
                try {
                    placed.put(ok);
                } catch (InterruptedException ignored) {
                }
            }).start();
            return;
        }
        if (requestCode != PICK) return;
        StringBuilder paths = new StringBuilder();
        if (resultCode == RESULT_OK && data != null) {
            if (data.getClipData() != null) {
                for (int i = 0; i < data.getClipData().getItemCount(); i++) {
                    append(paths, copyToCache(data.getClipData().getItemAt(i).getUri()));
                }
            } else if (data.getData() != null) {
                append(paths, copyToCache(data.getData()));
            }
        }
        final String answer = paths.toString();
        new Thread(() -> {
            try {
                picked.put(answer);
            } catch (InterruptedException ignored) {
            }
        }).start();
    }

    private static void append(StringBuilder out, String path) {
        if (path == null) return;
        if (out.length() > 0) out.append('\n');
        out.append(path);
    }

    /** Copies a picked document to cache/open/<its name>; null on failure. */
    private String copyToCache(Uri uri) {
        ContentResolver resolver = getContentResolver();
        String name = "document.pdf";
        try (Cursor c = resolver.query(uri, new String[] {OpenableColumns.DISPLAY_NAME}, null, null, null)) {
            if (c != null && c.moveToFirst() && !c.isNull(0)) name = new File(c.getString(0)).getName();
        } catch (RuntimeException ignored) {
        }
        File dir = new File(getCacheDir(), "open");
        if (!dir.isDirectory() && !dir.mkdirs()) return null;
        File out = new File(dir, name);
        try (InputStream in = resolver.openInputStream(uri);
             OutputStream os = new FileOutputStream(out)) {
            if (in == null) return null;
            byte[] buf = new byte[1 << 16];
            for (int n; (n = in.read(buf)) > 0; ) os.write(buf, 0, n);
            return out.getAbsolutePath();
        } catch (java.io.IOException e) {
            return null;
        }
    }
}
