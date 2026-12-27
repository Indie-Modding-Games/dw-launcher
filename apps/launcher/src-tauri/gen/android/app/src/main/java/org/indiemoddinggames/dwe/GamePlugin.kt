package org.indiemoddinggames.dwe

import android.app.Activity
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.provider.OpenableColumns
import android.util.Log
import app.tauri.annotation.Command
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin

private const val HINGE_SENSOR_FEATURE = "android.hardware.sensor.hinge_angle"
private const val DEFAULT_REFRESH_HZ = 60.0
private const val READ_MODE = "r"

@TauriPlugin
class GamePlugin(private val activity: Activity) : Plugin(activity) {
    @Command
    fun gameInfo(invoke: Invoke) {
        val answer = JSObject()
        try {
            val info = activity.packageManager.getPackageInfo(activity.packageName, 0)
            answer.put("installed", true)
            answer.put("versionName", info.versionName ?: "")
            answer.put("versionCode", info.longVersionCode)
        } catch (_: PackageManager.NameNotFoundException) {
            answer.put("installed", false)
        }
        invoke.resolve(answer)
    }

    @Command
    fun launchGame(invoke: Invoke) {
        try {
            val args = invoke.parseArgs(LaunchArgs::class.java).args
            activity.startActivity(playIntent(activity).putExtra(Contract.EXTRA_ARGS, args))
            invoke.resolve()
        } catch (error: Exception) {
            invoke.reject("cannot open the game: ${error.message}")
        }
    }

    @Command
    fun environment(invoke: Invoke) {
        val json = JSObject()
        try {
            val text = activity.assets.open(Contract.EXTRACTOR_VERSION_ASSET).bufferedReader().use { it.readText() }.trim()
            json.put("extractorVersion", text.toInt())
        } catch (_: Exception) {
        }
        try {
            json.put("uiAddons", activity.assets.open(Contract.UI_ADDONS_ASSET).bufferedReader().use { it.readText() })
        } catch (_: Exception) {
        }
        invoke.resolve(json)
    }

    @Command
    fun pickedOpen(invoke: Invoke) {
        try {
            val args = invoke.parseArgs(PickedArgs::class.java)
            val uri = Uri.parse(args.uri)
            val json = JSObject()
            activity.contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE), null, null, null)?.use { cursor ->
                if (cursor.moveToFirst()) {
                    val name = cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME)
                    val size = cursor.getColumnIndex(OpenableColumns.SIZE)
                    if (name >= 0 && !cursor.isNull(name)) json.put("name", cursor.getString(name))
                    if (size >= 0 && !cursor.isNull(size)) json.put("size", cursor.getLong(size))
                }
            }
            val descriptor = activity.contentResolver.openFileDescriptor(uri, READ_MODE)
                ?: return invoke.reject("cannot open the picked file")
            json.put("fd", descriptor.detachFd())
            invoke.resolve(json)
        } catch (error: Exception) {
            invoke.reject("${error.javaClass.simpleName}: ${error.message}")
        }
    }

    @Command
    fun shareFile(invoke: Invoke) {
        try {
            val args = invoke.parseArgs(ShareArgs::class.java)
            val file = ShareSheet.shareable(activity, args.path) ?: return invoke.reject("not a file of the share folder")
            ShareSheet.open(activity, file, args.mime, args.title)
            invoke.resolve()
        } catch (error: Exception) {
            invoke.reject("${error.javaClass.simpleName}: ${error.message}")
        }
    }

    @Command
    fun vulkan(invoke: Invoke) {
        val json = JSObject()
        val declared = activity.packageManager.systemAvailableFeatures?.firstOrNull { it.name == PackageManager.FEATURE_VULKAN_HARDWARE_VERSION }
        json.put("version", declared?.version ?: 0)
        invoke.resolve(json)
    }

    @Command
    fun gpuInfo(invoke: Invoke) {
        val json = JSObject()
        val gl = GpuProbe.glStrings()
        json.put("renderer", gl.renderer)
        json.put("vendor", gl.vendor)
        json.put("glVersion", gl.version)
        json.put("hardware", Build.HARDWARE)
        json.put("model", Build.MODEL)
        json.put("screen", screen())
        invoke.resolve(json)
    }

    @Command
    fun openedByGame(invoke: Invoke) {
        val flags = activity.intent?.flags ?: 0
        Log.i(Contract.LOG_TAG, "launcher intent flags 0x" + Integer.toHexString(flags))
        val json = JSObject()
        json.put("fromGame", (flags and Intent.FLAG_ACTIVITY_REORDER_TO_FRONT) != 0)
        invoke.resolve(json)
    }

    private fun screen(): JSObject {
        val bounds = activity.windowManager.currentWindowMetrics.bounds
        val configuration = activity.resources.configuration
        val screen = JSObject()
        screen.put("widthPx", bounds.width())
        screen.put("heightPx", bounds.height())
        screen.put("densityDpi", configuration.densityDpi)
        screen.put("smallestWidthDp", configuration.smallestScreenWidthDp)
        screen.put("refreshHz", activity.display?.refreshRate?.toDouble() ?: DEFAULT_REFRESH_HZ)
        screen.put("foldable", activity.packageManager.hasSystemFeature(HINGE_SENSOR_FEATURE))
        return screen
    }
}
