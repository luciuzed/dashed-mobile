package app.stilldashboard.device

import android.app.Activity
import android.content.Intent
import android.provider.OpenableColumns
import androidx.activity.result.ActivityResult
import app.tauri.annotation.ActivityCallback
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin

@InvokeArg
internal class DocumentArgs {
    var create: Boolean = false
    var name: String? = null
}

@TauriPlugin
class DevicePlugin(private val host: Activity) : Plugin(host) {
    @Command
    fun pickDocument(invoke: Invoke) {
        val args = invoke.parseArgs(DocumentArgs::class.java)
        val action = if (args.create) Intent.ACTION_CREATE_DOCUMENT else Intent.ACTION_OPEN_DOCUMENT
        val intent = Intent(action).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = "*/*"
            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION
                or Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION)
            args.name?.let { putExtra(Intent.EXTRA_TITLE, it) }
        }
        host.runOnUiThread {
            try {
                startActivityForResult(invoke, intent, "documentResult")
            } catch (_: Exception) {
                invoke.reject("No document provider is available.")
            }
        }
    }

    @ActivityCallback
    fun documentResult(invoke: Invoke, result: ActivityResult) {
        val data = result.data
        val uri = data?.data
        if (result.resultCode != Activity.RESULT_OK || data == null || uri == null) {
            invoke.resolve()
            return
        }
        val resolver = host.contentResolver
        val flags = data.flags and (Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION)
        val writable = (flags and Intent.FLAG_GRANT_WRITE_URI_PERMISSION) != 0
        if (flags != 0) {
            try {
                resolver.takePersistableUriPermission(uri, flags)
            } catch (_: SecurityException) {
                // The provider may only allow access for the current activity.
            }
        }
        val name = try {
            resolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { cursor ->
                if (cursor.moveToFirst()) cursor.getString(0) else null
            }
        } catch (_: Exception) { null }
        invoke.resolve(JSObject().apply {
            put("path", uri.toString())
            put("name", name)
            put("writable", writable)
        })
    }
}
