package io.github.kenm76.pdfcer;

import android.content.ContentResolver;
import android.content.Intent;
import android.database.Cursor;
import android.net.Uri;
import android.os.Bundle;
import android.print.PrintManager;
import android.provider.DocumentsContract;
import android.provider.DocumentsContract.Document;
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
 * report where the system bars cover the window. The Rust side calls {@link #pickDocuments},
 * {@link #pickFolder}, {@link #placeDocument} and {@link #placeInFolder} from
 * threads of its own and blocks until the operator answers; {@link #cancelPick}
 * abandons an open picker.
 */
public class MainActivity extends GameActivity {
    static {
        System.loadLibrary("pdfcer_android");
    }

    private static final int PICK = 1;
    private static final int FOLDER = 3;
    private final SynchronousQueue<String> picked = new SynchronousQueue<>();
    /** Whether a document or folder picker is up and its caller waits. */
    private volatile boolean pickOpen;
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
        pickOpen = true;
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

    /**
     * Shows the folder picker and copies the folder chosen into the app's
     * cache, keeping write access to it for {@link #placeInFolder}.
     *
     * @return the local copy's path and the folder's address, one per line;
     *     empty when cancelled
     */
    public String pickFolder() {
        runOnUiThread(() -> startActivityForResult(new Intent(Intent.ACTION_OPEN_DOCUMENT_TREE), FOLDER));
        pickOpen = true;
        try {
            return picked.take();
        } catch (InterruptedException e) {
            Thread.currentThread().interrupt();
            return "";
        }
    }

    /** Closes an open picker; its caller is answered empty at once. */
    public void cancelPick() {
        if (!pickOpen) return;
        pickOpen = false;
        runOnUiThread(() -> {
            finishActivity(PICK);
            finishActivity(FOLDER);
        });
        picked.offer("");
    }

    /** Answers the waiting pick, unless it was cancelled. */
    private void answerPick(String answer) {
        if (!pickOpen) return;
        pickOpen = false;
        try {
            picked.put(answer);
        } catch (InterruptedException ignored) {
        }
    }

    /**
     * Copies the local file {@code local} to {@code relative} ('/'-separated)
     * inside the folder at address {@code tree}, creating subfolders and
     * replacing a file of that name.
     */
    public boolean placeInFolder(String tree, String relative, String local) {
        try {
            Uri treeUri = Uri.parse(tree);
            Uri parent = DocumentsContract.buildDocumentUriUsingTree(
                    treeUri, DocumentsContract.getTreeDocumentId(treeUri));
            String[] parts = relative.split("/");
            for (int i = 0; i < parts.length; i++) {
                boolean last = i == parts.length - 1;
                Uri child = childNamed(treeUri, parent, parts[i]);
                if (child == null) {
                    child = DocumentsContract.createDocument(getContentResolver(), parent,
                            last ? mimeOf(parts[i]) : Document.MIME_TYPE_DIR, parts[i]);
                }
                if (child == null) return false;
                parent = child;
            }
            return copyOut(local, parent);
        } catch (RuntimeException | java.io.IOException e) {
            return false;
        }
    }

    /** The document named {@code name} directly inside {@code parent}, or null. */
    private Uri childNamed(Uri treeUri, Uri parent, String name) {
        Uri children = DocumentsContract.buildChildDocumentsUriUsingTree(
                treeUri, DocumentsContract.getDocumentId(parent));
        String[] cols = {Document.COLUMN_DOCUMENT_ID, Document.COLUMN_DISPLAY_NAME};
        try (Cursor c = getContentResolver().query(children, cols, null, null, null)) {
            while (c != null && c.moveToNext()) {
                if (name.equals(c.getString(1))) {
                    return DocumentsContract.buildDocumentUriUsingTree(treeUri, c.getString(0));
                }
            }
        }
        return null;
    }

    /** Copies the folder {@code docId} of {@code treeUri} into {@code dir}; stops once the pick is cancelled. */
    private void copyTree(Uri treeUri, String docId, File dir) throws java.io.IOException {
        if (!dir.isDirectory() && !dir.mkdirs()) throw new java.io.IOException("mkdirs");
        Uri children = DocumentsContract.buildChildDocumentsUriUsingTree(treeUri, docId);
        String[] cols = {Document.COLUMN_DOCUMENT_ID, Document.COLUMN_DISPLAY_NAME, Document.COLUMN_MIME_TYPE};
        try (Cursor c = getContentResolver().query(children, cols, null, null, null)) {
            while (c != null && c.moveToNext()) {
                if (!pickOpen) throw new java.io.IOException("cancelled");
                File out = new File(dir, new File(c.getString(1)).getName());
                if (Document.MIME_TYPE_DIR.equals(c.getString(2))) {
                    copyTree(treeUri, c.getString(0), out);
                    continue;
                }
                Uri doc = DocumentsContract.buildDocumentUriUsingTree(treeUri, c.getString(0));
                try (InputStream in = getContentResolver().openInputStream(doc);
                     OutputStream os = new FileOutputStream(out)) {
                    if (in == null) continue;
                    byte[] buf = new byte[1 << 16];
                    for (int n; pickOpen && (n = in.read(buf)) > 0; ) os.write(buf, 0, n);
                }
            }
        }
    }

    /** Deletes {@code f} and everything under it: a folder's earlier copy. */
    private static void remove(File f) {
        File[] inside = f.listFiles();
        if (inside != null) for (File g : inside) remove(g);
        f.delete();
    }

    /** The folder pick's answer: copies the tree off the UI thread. */
    private void folderPicked(int resultCode, Intent data) {
        final Uri tree = resultCode == RESULT_OK && data != null ? data.getData() : null;
        new Thread(() -> {
            if (tree == null) {
                answerPick("");
                return;
            }
            try {
                getContentResolver().takePersistableUriPermission(tree,
                        Intent.FLAG_GRANT_READ_URI_PERMISSION | Intent.FLAG_GRANT_WRITE_URI_PERMISSION);
            } catch (SecurityException ignored) {
            }
            String docId = DocumentsContract.getTreeDocumentId(tree);
            String name = docId.substring(docId.lastIndexOf(':') + 1);
            name = new File(name.isEmpty() ? "folder" : name).getName();
            File dir = new File(new File(getCacheDir(), "folders"), name);
            try {
                remove(dir);
                copyTree(tree, docId, dir);
                if (!pickOpen) throw new java.io.IOException("cancelled");
                answerPick(dir.getAbsolutePath() + "\n" + tree);
            } catch (java.io.IOException | RuntimeException e) {
                remove(dir);
                answerPick("");
            }
        }).start();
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
        if (requestCode == FOLDER) {
            folderPicked(resultCode, data);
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
        new Thread(() -> answerPick(answer)).start();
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
