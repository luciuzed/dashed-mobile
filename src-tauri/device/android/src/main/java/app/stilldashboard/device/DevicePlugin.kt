package app.stilldashboard.device

import android.Manifest
import android.app.Activity
import android.app.ActivityManager
import android.app.NotificationManager
import android.content.ComponentName
import android.content.ContentUris
import android.content.Context
import android.content.Intent
import android.graphics.Bitmap
import android.media.MediaMetadata
import android.media.session.MediaController
import android.media.session.MediaSessionManager
import android.media.session.PlaybackState
import android.os.Build
import android.os.Process
import android.os.SystemClock
import android.provider.CalendarContract
import android.provider.Settings
import android.provider.OpenableColumns
import android.service.notification.NotificationListenerService
import android.util.Base64
import androidx.activity.result.ActivityResult
import app.tauri.PermissionState
import app.tauri.annotation.ActivityCallback
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.Permission
import app.tauri.annotation.PermissionCallback
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import org.json.JSONArray
import java.io.ByteArrayOutputStream
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale
import java.util.TimeZone
import java.util.concurrent.Executors

// Android requires this service declaration to authorize MediaSessionManager.
// It deliberately has no notification callbacks.
class DashedMediaAccess : NotificationListenerService()

@InvokeArg
internal class AgendaArgs {
    var startMs: Long = 0
    var endMs: Long = 0
    var request: Boolean = false
}

@InvokeArg
internal class PlaybackArgs {
    lateinit var session: String
    lateinit var action: String
}

@InvokeArg
internal class DocumentArgs {
    var create: Boolean = false
    var name: String? = null
}

@TauriPlugin(permissions = [Permission(strings = [Manifest.permission.READ_CALENDAR], alias = "calendar")])
class DevicePlugin(private val host: Activity) : Plugin(host) {
    private val calendarWorker = Executors.newSingleThreadExecutor()
    private var cpuSample: Pair<Long, Long>? = null

    @Command
    @Synchronized
    fun systemStats(invoke: Invoke) {
        val manager = host.getSystemService(ActivityManager::class.java) ?: run {
            invoke.reject("Device memory statistics are unavailable.")
            return
        }
        val memory = ActivityManager.MemoryInfo()
        manager.getMemoryInfo(memory)
        val now = SystemClock.uptimeMillis()
        val cpuTime = Process.getElapsedCpuTime()
        val cpu = cpuSample?.let { (previousTime, previousCpu) ->
            val elapsed = now - previousTime
            if (elapsed > 0) {
                val cores = Runtime.getRuntime().availableProcessors().coerceAtLeast(1)
                (100.0 * (cpuTime - previousCpu) / elapsed / cores).coerceIn(0.0, 100.0)
            } else null
        }
        cpuSample = now to cpuTime
        invoke.resolve(JSObject().apply {
            if (cpu != null) put("cpu", cpu)
            put("cpuLabel", "App CPU")
            put("ramUsed", (memory.totalMem - memory.availMem).coerceAtLeast(0))
            put("ramTotal", memory.totalMem)
            put("ramLabel", "RAM")
        })
    }

    @Command
    fun agenda(invoke: Invoke) {
        val args = invoke.parseArgs(AgendaArgs::class.java)
        if (getPermissionState("calendar") == PermissionState.GRANTED) {
            readAgenda(invoke, args)
        } else if (args.request) {
            host.runOnUiThread { requestPermissionForAlias("calendar", invoke, "calendarPermission") }
        } else {
            invoke.resolve(emptyAgenda())
        }
    }

    @PermissionCallback
    fun calendarPermission(invoke: Invoke) {
        if (getPermissionState("calendar") == PermissionState.GRANTED) {
            readAgenda(invoke, invoke.parseArgs(AgendaArgs::class.java))
        } else {
            invoke.resolve(emptyAgenda())
        }
    }

    private fun emptyAgenda() = JSObject().apply {
        put("accessible", false)
        put("sources", JSONArray())
        put("events", JSONArray())
    }

    private fun readAgenda(invoke: Invoke, args: AgendaArgs) {
        calendarWorker.execute {
            try {
                val content = host.contentResolver
                val sources = JSONArray()
                val sourceIds = mutableSetOf<String>()
                val calendarFields = arrayOf("_id", "calendar_displayName", "account_name")
                content.query(CalendarContract.Calendars.CONTENT_URI, calendarFields,
                    "visible = 1", null, "calendar_displayName COLLATE NOCASE")?.use { cursor ->
                    while (cursor.moveToNext()) {
                        val id = cursor.getString(0)
                        sourceIds.add(id)
                        sources.put(JSObject().apply {
                            put("id", id)
                            put("title", cursor.getString(1) ?: "Calendar")
                            put("account", cursor.getString(2) ?: "")
                        })
                    }
                }

                // Android represents all-day bounds in UTC. Include a day on both sides
                // and let Rust match date-only bounds to the actual local date window.
                val uri = CalendarContract.Instances.CONTENT_URI.buildUpon().apply {
                    ContentUris.appendId(this, args.startMs - 86_400_000L)
                    ContentUris.appendId(this, args.endMs + 86_400_000L)
                }.build()
                val date = SimpleDateFormat("yyyy-MM-dd", Locale.ROOT).apply {
                    timeZone = TimeZone.getTimeZone("UTC")
                }
                val fields = arrayOf("event_id", "calendar_id", "title", "begin", "end", "allDay", "eventStatus")
                val events = JSONArray()
                content.query(uri, fields, null, null, "begin ASC")?.use { cursor ->
                    while (cursor.moveToNext()) {
                        val calendar = cursor.getString(1)
                        if (calendar !in sourceIds ||
                            cursor.getInt(6) == CalendarContract.Events.STATUS_CANCELED) continue
                        val start = cursor.getLong(3)
                        val end = cursor.getLong(4)
                        val allDay = cursor.getInt(5) != 0
                        if (!allDay && (maxOf(end, start + 1) <= args.startMs || start >= args.endMs)) continue
                        events.put(JSObject().apply {
                            put("id", "${cursor.getString(0)}:$start")
                            put("calendarId", calendar)
                            put("title", cursor.getString(2) ?: "Untitled event")
                            put("startMs", start)
                            put("endMs", end)
                            if (allDay) {
                                put("allDayStart", date.format(Date(start)))
                                put("allDayEnd", date.format(Date(end)))
                            }
                        })
                    }
                }
                invoke.resolve(JSObject().apply {
                    put("accessible", true)
                    put("sources", sources)
                    put("events", events)
                })
            } catch (_: SecurityException) {
                invoke.resolve(emptyAgenda())
            } catch (_: Exception) {
                invoke.reject("Could not query the Android calendar provider.")
            }
        }
    }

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

    private val mediaService get() = ComponentName(host, DashedMediaAccess::class.java)

    private fun hasMediaAccess(): Boolean {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O_MR1) {
            return host.getSystemService(NotificationManager::class.java)
                .isNotificationListenerAccessGranted(mediaService)
        }
        val enabled = Settings.Secure.getString(host.contentResolver, "enabled_notification_listeners")
        return enabled.orEmpty().split(':').any { ComponentName.unflattenFromString(it) == mediaService }
    }

    private fun currentSession(): MediaController? {
        val manager = host.getSystemService(Context.MEDIA_SESSION_SERVICE) as MediaSessionManager
        val sessions = manager.getActiveSessions(mediaService)
        return sessions.firstOrNull { playing(it) } ?: sessions.firstOrNull()
    }

    private fun playing(controller: MediaController) =
        controller.playbackState?.state == PlaybackState.STATE_PLAYING

    private fun sessionId(controller: MediaController) =
        "${controller.packageName}:${controller.sessionToken.hashCode()}"

    private fun actions(controller: MediaController): List<String> {
        val flags = controller.playbackState?.actions ?: 0L
        val toggle = flags and PlaybackState.ACTION_PLAY_PAUSE != 0L
        return buildList {
            if (flags and PlaybackState.ACTION_SKIP_TO_PREVIOUS != 0L) add("previous")
            if (playing(controller)) {
                if (toggle || flags and PlaybackState.ACTION_PAUSE != 0L) add("pause")
            } else if (toggle || flags and PlaybackState.ACTION_PLAY != 0L) {
                add("play")
            }
            if (flags and PlaybackState.ACTION_SKIP_TO_NEXT != 0L) add("next")
        }
    }

    @Command
    fun playback(invoke: Invoke) {
        val accessible = hasMediaAccess()
        val controller = if (accessible) try { currentSession() } catch (_: SecurityException) { null } else null
        val metadata = controller?.metadata
        invoke.resolve(JSObject().apply {
            put("accessible", accessible)
            put("session", controller?.let(::sessionId))
            put("title", metadata?.description?.title?.toString() ?: "")
            put("artist", metadata?.description?.subtitle?.toString() ?: controller?.packageName.orEmpty())
            put("playing", controller?.let(::playing) ?: false)
            put("actions", JSONArray(controller?.let(::actions) ?: emptyList<String>()))
            artwork(metadata)?.let { put("artwork", it) }
        })
    }

    private fun artwork(metadata: MediaMetadata?): String? {
        val bitmap = metadata?.description?.iconBitmap ?: return null
        return try {
            val scale = 144.0 / maxOf(bitmap.width, bitmap.height)
            val thumbnail = if (scale < 1) Bitmap.createScaledBitmap(bitmap,
                (bitmap.width * scale).toInt().coerceAtLeast(1),
                (bitmap.height * scale).toInt().coerceAtLeast(1), true) else bitmap
            val buffer = ByteArrayOutputStream()
            if (!thumbnail.compress(Bitmap.CompressFormat.JPEG, 78, buffer)) return null
            "data:image/jpeg;base64," + Base64.encodeToString(buffer.toByteArray(), Base64.NO_WRAP)
        } catch (_: Exception) {
            null
        }
    }

    @Command
    fun playbackSettings(invoke: Invoke) {
        host.runOnUiThread {
            try {
                host.startActivity(Intent(Settings.ACTION_NOTIFICATION_LISTENER_SETTINGS))
                invoke.resolve()
            } catch (_: Exception) {
                invoke.reject("Notification access settings are unavailable.")
            }
        }
    }

    @Command
    fun playbackAction(invoke: Invoke) {
        val args = invoke.parseArgs(PlaybackArgs::class.java)
        try {
            val controller = currentSession()
            if (controller == null || sessionId(controller) != args.session || args.action !in actions(controller)) {
                invoke.reject("Active media session changed.")
                return
            }
            with(controller.transportControls) {
                when (args.action) {
                    "previous" -> skipToPrevious()
                    "play" -> play()
                    "pause" -> pause()
                    "next" -> skipToNext()
                }
            }
            invoke.resolve()
        } catch (_: SecurityException) {
            invoke.reject("Notification access was removed.")
        }
    }
}

