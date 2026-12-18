package io.github.dansm5.lockbox

import android.app.Activity
import android.app.KeyguardManager
import android.content.Context
import android.content.Intent
import android.graphics.BitmapFactory
import android.net.Uri
import android.os.Build
import android.print.PrintManager
import android.view.WindowManager
import android.webkit.WebView
import android.provider.DocumentsContract
import android.provider.DocumentsContract.Document
import android.provider.OpenableColumns
import android.webkit.MimeTypeMap
import androidx.activity.result.ActivityResult
import androidx.biometric.BiometricManager.Authenticators.BIOMETRIC_WEAK
import androidx.biometric.BiometricManager.Authenticators.DEVICE_CREDENTIAL
import androidx.biometric.BiometricPrompt
import androidx.core.content.ContextCompat
import androidx.core.view.WindowCompat
import androidx.fragment.app.FragmentActivity
import app.tauri.annotation.ActivityCallback
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSArray
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import java.io.File
import java.io.FileInputStream
import java.io.FileOutputStream
import java.io.IOException
import java.util.concurrent.Executors

@InvokeArg
class PickArgs {
    /** Empty folder in app storage to copy the picks into (made by the Rust side). */
    lateinit var dir: String
    var multiple: Boolean = false
}

@InvokeArg
class SaveArgs {
    /** File in app storage to save. */
    lateinit var path: String
    /** Suggested name in the "Save as" picker. */
    lateinit var name: String
}

@InvokeArg
class ExportArgs {
    /** Folder in app storage whose copy goes into the folder the person picks. */
    lateinit var path: String
}

@InvokeArg
class BarsArgs {
    var dark: Boolean = false
}

@InvokeArg
class PrintArgs {
    var title: String = "Lockbox"
}

@InvokeArg
class ShareTextArgs {
    var text: String = ""
    var title: String = "Lockbox"
}

@InvokeArg
class ScanArgs {
    var hint: String = ""
    var cancel: String = "Cancel"
}

@InvokeArg
class OwnerArgs {
    var title: String = "Lockbox"
    var reason: String = ""
}

@InvokeArg
class QrScreenArgs {
    var on: Boolean = false
    var secure: Boolean = false
}

private class NoSpace : IOException("not enough free space")

/**
 * Lockbox's Android file bridge (D-025). Android hands out content:// URIs rather than paths, so
 * picked files and folders are copied into app storage, where the Rust core works on plain
 * paths, and results are copied out to wherever the person chooses. Copies run off the main
 * thread. Results: `{paths: [...]}` or `{saved: "name"}`; `{cancelled: true}` if the picker was
 * closed; rejections carry code "noSpace" when app storage is too full.
 */
@TauriPlugin
class LockboxPlugin(private val activity: Activity) : Plugin(activity) {
    private val io = Executors.newSingleThreadExecutor()
    private val resolver get() = activity.contentResolver
    private var webView: WebView? = null

    /** Files shared with Lockbox (Share menu or "Open with") that the UI hasn't collected yet. */
    private val inbox = mutableListOf<Uri>()

    override fun load(webView: WebView) {
        this.webView = webView
        receive(activity.intent)
    }

    override fun onNewIntent(intent: Intent) {
        receive(intent)
    }

    private fun receive(intent: Intent?) {
        if (intent == null) return
        val uris = sharedUris(intent)
        if (uris.isEmpty()) return
        synchronized(inbox) { inbox.addAll(uris) }
        // Don't pick the same share up again if the activity is recreated.
        intent.action = null
    }

    @Suppress("DEPRECATION")
    private fun sharedUris(intent: Intent): List<Uri> = when (intent.action) {
        Intent.ACTION_SEND -> listOfNotNull(
            if (Build.VERSION.SDK_INT >= 33) intent.getParcelableExtra(Intent.EXTRA_STREAM, Uri::class.java)
            else intent.getParcelableExtra(Intent.EXTRA_STREAM) as? Uri,
        )
        Intent.ACTION_SEND_MULTIPLE -> (
            if (Build.VERSION.SDK_INT >= 33) intent.getParcelableArrayListExtra(Intent.EXTRA_STREAM, Uri::class.java)
            else intent.getParcelableArrayListExtra(Intent.EXTRA_STREAM)
        ).orEmpty()
        Intent.ACTION_VIEW -> listOfNotNull(intent.data)
        else -> emptyList()
    }

    /** Copies the files shared since the last call into `dir`; returns their paths (maybe none). */
    @Command
    fun takeShared(invoke: Invoke) {
        val args = invoke.parseArgs(PickArgs::class.java)
        val uris = synchronized(inbox) { inbox.toList().also { inbox.clear() } }
        if (uris.isEmpty()) return invoke.resolve(paths(emptyList()))
        background(invoke) { paths(copyIn(uris, File(args.dir))) }
    }

    // ---------- printing ----------

    /** Prints the current page with Android's print service (which also offers "Save as PDF"). */
    @Command
    fun print(invoke: Invoke) {
        val args = invoke.parseArgs(PrintArgs::class.java)
        activity.runOnUiThread {
            val view = webView ?: return@runOnUiThread invoke.reject("no webview", "io")
            val printer = activity.getSystemService(Activity.PRINT_SERVICE) as PrintManager
            printer.print(args.title, view.createPrintDocumentAdapter(args.title), null)
            invoke.resolve()
        }
    }

    // ---------- QR codes (D-034) ----------

    /** Opens the share sheet with text (a public key, for WhatsApp, email…). */
    @Command
    fun shareText(invoke: Invoke) {
        val args = invoke.parseArgs(ShareTextArgs::class.java)
        val send = Intent(Intent.ACTION_SEND).setType("text/plain").putExtra(Intent.EXTRA_TEXT, args.text)
        activity.startActivity(Intent.createChooser(send, args.title))
        invoke.resolve()
    }

    /**
     * While a QR code shows: keep the screen on at full brightness so another camera reads it,
     * and with `secure` (a private key, D-035) block screenshots and screen recording.
     */
    @Command
    fun qrScreen(invoke: Invoke) {
        val args = invoke.parseArgs(QrScreenArgs::class.java)
        activity.runOnUiThread {
            val window = activity.window
            val attrs = window.attributes
            attrs.screenBrightness = if (args.on) 1f else WindowManager.LayoutParams.BRIGHTNESS_OVERRIDE_NONE
            window.attributes = attrs
            if (args.on) window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
            else window.clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
            if (args.on && args.secure) window.addFlags(WindowManager.LayoutParams.FLAG_SECURE)
            else window.clearFlags(WindowManager.LayoutParams.FLAG_SECURE)
            invoke.resolve()
        }
    }

    /** Scans a QR code with the camera: `{text}`, `{cancelled}`, or `{cancelled, denied}` without camera access. */
    @Command
    fun scanCamera(invoke: Invoke) {
        val args = invoke.parseArgs(ScanArgs::class.java)
        val intent = Intent(activity, ScanActivity::class.java)
            .putExtra("hint", args.hint)
            .putExtra("cancel", args.cancel)
        startActivityForResult(invoke, intent, "scanCameraResult")
    }

    @ActivityCallback
    fun scanCameraResult(invoke: Invoke, result: ActivityResult) {
        val data = result.data
        val text = data?.getStringExtra("text")
        if (result.resultCode == Activity.RESULT_OK && text != null) return invoke.resolve(JSObject().put("text", text))
        invoke.resolve(
            JSObject()
                .put("cancelled", true)
                .put("denied", data?.getBooleanExtra("denied", false) ?: false)
                .put("noCamera", data?.getBooleanExtra("noCamera", false) ?: false),
        )
    }

    /** Lets the person pick a picture and reads a QR code in it: `{text}` (null if none) or `{cancelled}`. */
    @Command
    fun scanPicture(invoke: Invoke) {
        val intent = Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType("image/*")
        startActivityForResult(invoke, intent, "scanPictureResult")
    }

    @ActivityCallback
    fun scanPictureResult(invoke: Invoke, result: ActivityResult) {
        val uri = result.data?.data
        if (result.resultCode != Activity.RESULT_OK || uri == null) return cancelled(invoke)
        background(invoke) { JSObject().put("text", readQr(uri)) }
    }

    /** Decodes the picture at most ~2,000 px on its longer side (enough for any QR) and reads it. */
    private fun readQr(uri: Uri): String? {
        val resolver = activity.contentResolver
        val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
        resolver.openInputStream(uri)?.use { BitmapFactory.decodeStream(it, null, bounds) }
        var sample = 1
        while (maxOf(bounds.outWidth, bounds.outHeight) / (sample * 2) >= 2000) sample *= 2
        val opts = BitmapFactory.Options().apply { inSampleSize = sample }
        val bitmap = resolver.openInputStream(uri)?.use { BitmapFactory.decodeStream(it, null, opts) }
            ?: throw IOException("not a picture")
        val pixels = IntArray(bitmap.width * bitmap.height)
        bitmap.getPixels(pixels, 0, bitmap.width, 0, 0, bitmap.width, bitmap.height)
        val (w, h) = bitmap.width to bitmap.height
        bitmap.recycle()
        return QrDecode.fromPixels(w, h, pixels)
    }

    // ---------- confirming it's the owner (D-038) ----------

    /** Fingerprint, face or the screen lock: `{result}` is confirmed, notSetUp or cancelled. */
    @Command
    fun confirmOwner(invoke: Invoke) {
        val args = invoke.parseArgs(OwnerArgs::class.java)
        activity.runOnUiThread {
            val keyguard = activity.getSystemService(Context.KEYGUARD_SERVICE) as KeyguardManager
            val host = activity as? FragmentActivity
            if (!keyguard.isDeviceSecure || host == null) return@runOnUiThread owner(invoke, "notSetUp")
            val callback = object : BiometricPrompt.AuthenticationCallback() {
                override fun onAuthenticationSucceeded(result: BiometricPrompt.AuthenticationResult) =
                    owner(invoke, "confirmed")

                override fun onAuthenticationError(code: Int, message: CharSequence) = owner(
                    invoke,
                    when (code) {
                        BiometricPrompt.ERROR_NO_DEVICE_CREDENTIAL, BiometricPrompt.ERROR_HW_NOT_PRESENT,
                        BiometricPrompt.ERROR_HW_UNAVAILABLE -> "notSetUp"
                        else -> "cancelled"
                    },
                )
                // onAuthenticationFailed: one wrong finger; the prompt stays open for another try.
            }
            val info = BiometricPrompt.PromptInfo.Builder()
                .setTitle(args.title)
                .setSubtitle(args.reason)
                .setAllowedAuthenticators(BIOMETRIC_WEAK or DEVICE_CREDENTIAL)
                .build()
            BiometricPrompt(host, ContextCompat.getMainExecutor(activity), callback).authenticate(info)
        }
    }

    private fun owner(invoke: Invoke, result: String) = invoke.resolve(JSObject().put("result", result))

    // ---------- system bars ----------

    /** Status and navigation bar icons follow the app's theme, not the phone's (the app draws edge to edge). */
    @Command
    fun setSystemBars(invoke: Invoke) {
        val args = invoke.parseArgs(BarsArgs::class.java)
        activity.runOnUiThread {
            val bars = WindowCompat.getInsetsController(activity.window, activity.window.decorView)
            bars.isAppearanceLightStatusBars = !args.dark
            bars.isAppearanceLightNavigationBars = !args.dark
            invoke.resolve()
        }
    }

    // ---------- pick files ----------

    @Command
    fun pickFiles(invoke: Invoke) {
        val args = invoke.parseArgs(PickArgs::class.java)
        val intent = Intent(Intent.ACTION_OPEN_DOCUMENT)
            .addCategory(Intent.CATEGORY_OPENABLE)
            .setType("*/*")
            .putExtra(Intent.EXTRA_ALLOW_MULTIPLE, args.multiple)
        startActivityForResult(invoke, intent, "pickFilesResult")
    }

    @ActivityCallback
    fun pickFilesResult(invoke: Invoke, result: ActivityResult) {
        val data = result.data
        if (result.resultCode != Activity.RESULT_OK || data == null) return cancelled(invoke)
        val uris = mutableListOf<Uri>()
        val clip = data.clipData
        if (clip != null) for (i in 0 until clip.itemCount) uris.add(clip.getItemAt(i).uri) else data.data?.let { uris.add(it) }
        val args = invoke.parseArgs(PickArgs::class.java)
        background(invoke) { paths(copyIn(uris, File(args.dir))) }
    }

    /** Copies shared or picked documents into [dir]; returns the new paths. Also used for Share intents. */
    fun copyIn(uris: List<Uri>, dir: File): List<String> {
        dir.mkdirs()
        val metas = uris.map { it to meta(it) }
        ensureSpace(dir, metas.sumOf { it.second.size })
        val taken = mutableSetOf<String>()
        return metas.map { (uri, m) ->
            val target = File(dir, Names.unique(Names.safe(m.name, "file"), taken))
            copy(uri, target)
            target.path
        }
    }

    // ---------- pick a folder ----------

    @Command
    fun pickFolder(invoke: Invoke) {
        startActivityForResult(invoke, Intent(Intent.ACTION_OPEN_DOCUMENT_TREE), "pickFolderResult")
    }

    @ActivityCallback
    fun pickFolderResult(invoke: Invoke, result: ActivityResult) {
        val tree = result.data?.data
        if (result.resultCode != Activity.RESULT_OK || tree == null) return cancelled(invoke)
        val args = invoke.parseArgs(PickArgs::class.java)
        background(invoke) {
            val rootId = DocumentsContract.getTreeDocumentId(tree)
            val rootName = Names.safe(meta(DocumentsContract.buildDocumentUriUsingTree(tree, rootId)).name, "folder")
            val entries = mutableListOf<TreeEntry>()
            walk(tree, rootId, rootName, entries)
            val dir = File(args.dir)
            dir.mkdirs()
            ensureSpace(dir, entries.sumOf { it.size })
            File(dir, rootName).mkdirs()
            for (e in entries) {
                val target = File(dir, e.relPath)
                if (e.isDir) target.mkdirs() else copy(DocumentsContract.buildDocumentUriUsingTree(tree, e.docId), target)
            }
            paths(listOf(File(dir, rootName).path))
        }
    }

    private class TreeEntry(val relPath: String, val docId: String, val isDir: Boolean, val size: Long)

    /** Lists everything under [docId] (depth first), with paths relative to the copy's parent. */
    private fun walk(tree: Uri, docId: String, relDir: String, out: MutableList<TreeEntry>) {
        val children = DocumentsContract.buildChildDocumentsUriUsingTree(tree, docId)
        val cols = arrayOf(Document.COLUMN_DOCUMENT_ID, Document.COLUMN_DISPLAY_NAME, Document.COLUMN_MIME_TYPE, Document.COLUMN_SIZE)
        val taken = mutableSetOf<String>()
        val found = mutableListOf<TreeEntry>()
        resolver.query(children, cols, null, null, null)?.use { c ->
            while (c.moveToNext()) {
                val id = c.getString(0)
                val name = Names.unique(Names.safe(c.getString(1), "file"), taken)
                val isDir = c.getString(2) == Document.MIME_TYPE_DIR
                val size = if (c.isNull(3)) 0L else c.getLong(3)
                found.add(TreeEntry("$relDir/$name", id, isDir, if (isDir) 0L else size))
            }
        }
        for (e in found) {
            out.add(e)
            if (e.isDir) walk(tree, e.docId, e.relPath, out)
        }
    }

    // ---------- save a file ----------

    @Command
    fun saveFile(invoke: Invoke) {
        val args = invoke.parseArgs(SaveArgs::class.java)
        val intent = Intent(Intent.ACTION_CREATE_DOCUMENT)
            .addCategory(Intent.CATEGORY_OPENABLE)
            .setType("application/octet-stream")
            .putExtra(Intent.EXTRA_TITLE, args.name)
        startActivityForResult(invoke, intent, "saveFileResult")
    }

    @ActivityCallback
    fun saveFileResult(invoke: Invoke, result: ActivityResult) {
        val uri = result.data?.data
        if (result.resultCode != Activity.RESULT_OK || uri == null) return cancelled(invoke)
        val args = invoke.parseArgs(SaveArgs::class.java)
        background(invoke) {
            try {
                copyOut(File(args.path), uri)
            } catch (e: Exception) {
                // Don't leave an empty or partial file behind.
                runCatching { DocumentsContract.deleteDocument(resolver, uri) }
                throw e
            }
            saved(meta(uri).name ?: args.name)
        }
    }

    // ---------- export a folder ----------

    @Command
    fun exportFolder(invoke: Invoke) {
        startActivityForResult(invoke, Intent(Intent.ACTION_OPEN_DOCUMENT_TREE), "exportFolderResult")
    }

    @ActivityCallback
    fun exportFolderResult(invoke: Invoke, result: ActivityResult) {
        val tree = result.data?.data
        if (result.resultCode != Activity.RESULT_OK || tree == null) return cancelled(invoke)
        val args = invoke.parseArgs(ExportArgs::class.java)
        background(invoke) {
            val src = File(args.path)
            val rootId = DocumentsContract.getTreeDocumentId(tree)
            val parent = DocumentsContract.buildDocumentUriUsingTree(tree, rootId)
            // Never overwrite: the copy goes into a new folder with a free name.
            val name = Names.unique(src.name, childNames(tree, rootId))
            val created = DocumentsContract.createDocument(resolver, parent, Document.MIME_TYPE_DIR, name)
                ?: throw IOException("couldn't create folder $name")
            try {
                exportChildren(src, created)
            } catch (e: Exception) {
                runCatching { DocumentsContract.deleteDocument(resolver, created) }
                throw e
            }
            val parentName = meta(parent).name
            saved(if (parentName != null) "$parentName/${meta(created).name ?: name}" else name)
        }
    }

    private fun childNames(tree: Uri, docId: String): MutableSet<String> {
        val names = mutableSetOf<String>()
        val children = DocumentsContract.buildChildDocumentsUriUsingTree(tree, docId)
        resolver.query(children, arrayOf(Document.COLUMN_DISPLAY_NAME), null, null, null)?.use { c ->
            while (c.moveToNext()) c.getString(0)?.let { names.add(it.lowercase()) }
        }
        return names
    }

    private fun exportChildren(dir: File, target: Uri) {
        for (f in dir.listFiles().orEmpty().sortedBy { it.name }) {
            if (f.isDirectory) {
                val sub = DocumentsContract.createDocument(resolver, target, Document.MIME_TYPE_DIR, f.name)
                    ?: throw IOException("couldn't create folder ${f.name}")
                exportChildren(f, sub)
            } else {
                val doc = DocumentsContract.createDocument(resolver, target, mimeFor(f.name), f.name)
                    ?: throw IOException("couldn't create ${f.name}")
                copyOut(f, doc)
            }
        }
    }

    // ---------- helpers ----------

    private class Meta(val name: String?, val size: Long)

    private fun meta(uri: Uri): Meta {
        resolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE), null, null, null)?.use { c ->
            if (c.moveToFirst()) {
                val name = if (c.isNull(0)) null else c.getString(0)
                val size = if (c.isNull(1)) 0L else c.getLong(1)
                return Meta(name, size)
            }
        }
        return Meta(uri.lastPathSegment, 0L)
    }

    private fun copy(from: Uri, to: File) {
        to.parentFile?.mkdirs()
        val input = resolver.openInputStream(from) ?: throw IOException("couldn't read $from")
        input.use { i -> FileOutputStream(to).use { o -> i.copyTo(o, 1 shl 16) } }
    }

    private fun copyOut(from: File, to: Uri) {
        val output = resolver.openOutputStream(to, "w") ?: throw IOException("couldn't write $to")
        output.use { o -> FileInputStream(from).use { i -> i.copyTo(o, 1 shl 16) } }
    }

    private fun ensureSpace(dir: File, needed: Long) {
        if (!Names.fits(needed, dir.usableSpace)) throw NoSpace()
    }

    private fun mimeFor(name: String): String {
        val ext = name.substringAfterLast('.', "").lowercase()
        return MimeTypeMap.getSingleton().getMimeTypeFromExtension(ext) ?: "application/octet-stream"
    }

    private fun background(invoke: Invoke, work: () -> JSObject) {
        io.execute {
            try {
                invoke.resolve(work())
            } catch (e: NoSpace) {
                invoke.reject(e.message, "noSpace")
            } catch (e: Exception) {
                invoke.reject(e.message ?: e.toString(), "io")
            }
        }
    }

    private fun cancelled(invoke: Invoke) = invoke.resolve(JSObject().put("cancelled", true))

    private fun paths(list: List<String>) = JSObject().put("paths", JSArray.from(list.toTypedArray()))

    private fun saved(name: String) = JSObject().put("saved", name)
}
