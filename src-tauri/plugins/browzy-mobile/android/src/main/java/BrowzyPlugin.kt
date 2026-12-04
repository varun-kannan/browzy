package com.varun.browzy.mobile

import android.app.Activity
import android.app.role.RoleManager
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.drawable.Drawable
import android.net.Uri
import android.os.Build
import android.provider.Settings
import android.util.Base64
import android.webkit.WebView
import androidx.activity.result.ActivityResult
import app.tauri.annotation.ActivityCallback
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Channel
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSArray
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import java.io.ByteArrayOutputStream

@InvokeArg
class OpenArgs {
    lateinit var url: String
    lateinit var id: String
    var privateWindow: Boolean = false
}

@InvokeArg
class LinkHandlerArgs {
    lateinit var handler: Channel
}

@TauriPlugin
class BrowzyPlugin(private val activity: Activity) : Plugin(activity) {
    private var linkHandler: Channel? = null
    // A link that arrived before Rust asked for links.
    private var waiting: String? = null

    private fun linkIn(intent: Intent?): String? {
        if (intent?.action != Intent.ACTION_VIEW) return null
        val url = intent.data?.toString() ?: return null
        return if (url.startsWith("http://") || url.startsWith("https://")) url else null
    }

    private fun deliver(url: String) {
        val handler = linkHandler
        if (handler == null) {
            waiting = url
            return
        }
        val event = JSObject()
        event.put("url", url)
        handler.send(event)
    }

    override fun load(webView: WebView) {
        super.load(webView)
        linkIn(activity.intent)?.let { deliver(it) }
    }

    override fun onNewIntent(intent: Intent) {
        linkIn(intent)?.let { deliver(it) }
    }

    @Command
    fun setLinkHandler(invoke: Invoke) {
        linkHandler = invoke.parseArgs(LinkHandlerArgs::class.java).handler
        waiting?.let {
            waiting = null
            deliver(it)
        }
        invoke.resolve()
    }

    // Any app that opens a link with no particular site is a browser.
    private fun browserProbe() =
        Intent(Intent.ACTION_VIEW, Uri.parse("https://example.com")).addCategory(Intent.CATEGORY_BROWSABLE)

    private fun iconPng(drawable: Drawable): String {
        val size = 96
        val bitmap = Bitmap.createBitmap(size, size, Bitmap.Config.ARGB_8888)
        val canvas = Canvas(bitmap)
        drawable.setBounds(0, 0, size, size)
        drawable.draw(canvas)
        val out = ByteArrayOutputStream()
        bitmap.compress(Bitmap.CompressFormat.PNG, 100, out)
        return Base64.encodeToString(out.toByteArray(), Base64.NO_WRAP)
    }

    @Command
    fun listBrowsers(invoke: Invoke) {
        val pm = activity.packageManager
        val flags = if (Build.VERSION.SDK_INT >= 23) PackageManager.MATCH_ALL else 0
        val seen = mutableSetOf<String>()
        val browsers = JSArray()
        for (info in pm.queryIntentActivities(browserProbe(), flags)) {
            val pkg = info.activityInfo.packageName
            if (pkg == activity.packageName || !seen.add(pkg)) continue
            val browser = JSObject()
            browser.put("id", pkg)
            browser.put("name", info.loadLabel(pm).toString())
            // Firefox-based browsers honour a private window request from
            // other apps; Chrome-based ones ignore it.
            browser.put("supportsPrivate", pkg.startsWith("org.mozilla."))
            browser.put("icon", iconPng(info.loadIcon(pm)))
            browsers.put(browser)
        }
        val result = JSObject()
        result.put("browsers", browsers)
        invoke.resolve(result)
    }

    @Command
    fun open(invoke: Invoke) {
        try {
            val args = invoke.parseArgs(OpenArgs::class.java)
            // Naming the package keeps the link from coming back to Browzy.
            val intent = Intent(Intent.ACTION_VIEW, Uri.parse(args.url))
                .setPackage(args.id)
                .addCategory(Intent.CATEGORY_BROWSABLE)
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            if (args.privateWindow) intent.putExtra("private_browsing_mode", true)
            activity.startActivity(intent)
            invoke.resolve()
        } catch (ex: Exception) {
            invoke.reject(ex.message)
        }
    }

    private fun holdsBrowserRole(): Boolean {
        if (Build.VERSION.SDK_INT >= 29) {
            val roles = activity.getSystemService(RoleManager::class.java)
            return roles.isRoleAvailable(RoleManager.ROLE_BROWSER) && roles.isRoleHeld(RoleManager.ROLE_BROWSER)
        }
        val current = activity.packageManager.resolveActivity(browserProbe(), PackageManager.MATCH_DEFAULT_ONLY)
        return current?.activityInfo?.packageName == activity.packageName
    }

    @Command
    fun isDefault(invoke: Invoke) {
        val result = JSObject()
        result.put("value", holdsBrowserRole())
        invoke.resolve(result)
    }

    @Command
    fun requestDefault(invoke: Invoke) {
        if (Build.VERSION.SDK_INT >= 29) {
            val roles = activity.getSystemService(RoleManager::class.java)
            if (roles.isRoleAvailable(RoleManager.ROLE_BROWSER) && !roles.isRoleHeld(RoleManager.ROLE_BROWSER)) {
                startActivityForResult(invoke, roles.createRequestRoleIntent(RoleManager.ROLE_BROWSER), "roleAnswered")
                return
            }
        }
        activity.startActivity(Intent(Settings.ACTION_MANAGE_DEFAULT_APPS_SETTINGS))
        invoke.resolve()
    }

    @ActivityCallback
    fun roleAnswered(invoke: Invoke, result: ActivityResult) {
        invoke.resolve()
    }

    @Command
    fun browse(invoke: Invoke) {
        invoke.reject("Android opens links in the browser you choose")
    }
}
