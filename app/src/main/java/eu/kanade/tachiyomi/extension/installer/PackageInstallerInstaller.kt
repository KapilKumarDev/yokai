package eu.kanade.tachiyomi.extension.installer

import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.IntentSender
import android.content.pm.PackageInstaller
import android.content.pm.PackageInstaller.SessionParams
import android.os.Build
import android.widget.Toast
import androidx.core.content.ContextCompat
import co.touchlab.kermit.Logger
import eu.kanade.tachiyomi.util.system.DeviceUtil
import eu.kanade.tachiyomi.util.system.getParcelableCompat
import eu.kanade.tachiyomi.util.system.toast
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.launch
import yokai.i18n.MR

/**
 * Installs extensions with the system [PackageInstaller], one at a time.
 *
 * The system can only show one confirmation prompt at a time, and once it is on screen the app is
 * in the background and can't open another one. So the next session is only committed after the
 * previous one reported its result.
 */
class PackageInstallerInstaller(
    context: Context,
    finishedQueue: (Installer) -> Unit,
) : Installer(context, finishedQueue) {

    private val ioScope = CoroutineScope(SupervisorJob() + Dispatchers.IO)

    private val packageInstaller = context.packageManager.packageInstaller

    override var ready = true

    private val statusReceiver = object : BroadcastReceiver() {
        override fun onReceive(context: Context, intent: Intent) {
            when (val status = intent.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE)) {
                PackageInstaller.STATUS_PENDING_USER_ACTION -> {
                    intent.getParcelableCompat(Intent.EXTRA_INTENT, Intent::class.java)
                        ?.let { context.startActivity(it.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)) }
                        ?: continueQueue(false)
                }
                PackageInstaller.STATUS_SUCCESS -> continueQueue(true)
                else -> {
                    continueQueue(false)
                    if (status != PackageInstaller.STATUS_FAILURE_ABORTED) {
                        if (DeviceUtil.isMiui) {
                            context.toast(MR.strings.extensions_miui_warning, Toast.LENGTH_LONG)
                        } else {
                            context.toast(MR.strings.could_not_install_extension)
                        }
                    }
                }
            }
        }
    }

    init {
        ContextCompat.registerReceiver(
            context,
            statusReceiver,
            IntentFilter(INSTALL_ACTION),
            ContextCompat.RECEIVER_NOT_EXPORTED,
        )
    }

    override fun processEntry(entry: Entry) {
        ioScope.launch {
            var sessionId: Int? = null
            try {
                val params = SessionParams(SessionParams.MODE_FULL_INSTALL)
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
                    params.setRequireUserAction(SessionParams.USER_ACTION_NOT_REQUIRED)
                }
                val id = packageInstaller.createSession(params)
                sessionId = id
                packageInstaller.openSession(id).use { session ->
                    context.contentResolver.openInputStream(entry.uri)!!.use { input ->
                        session.openWrite("package", 0, -1).use { output ->
                            input.copyTo(output)
                            session.fsync(output)
                        }
                    }
                    extensionManager.setInstalling(entry.downloadId, id)
                    session.commit(statusIntentSender())
                }
            } catch (e: Exception) {
                Logger.e(e) { "Failed to install extension ${entry.pkgName}" }
                sessionId?.let { packageInstaller.abandonSession(it) }
                continueQueue(false)
            }
        }
    }

    override fun onDestroy() {
        context.unregisterReceiver(statusReceiver)
        ioScope.cancel()
        super.onDestroy()
    }

    private fun statusIntentSender(): IntentSender {
        val intent = Intent(INSTALL_ACTION).setPackage(context.packageName)
        // Must be mutable, the system fills in the status extras
        val flags = PendingIntent.FLAG_UPDATE_CURRENT or
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) PendingIntent.FLAG_MUTABLE else 0
        return PendingIntent.getBroadcast(context, 0, intent, flags).intentSender
    }

    private companion object {
        const val INSTALL_ACTION = "eu.kanade.tachiyomi.SESSION_API_PACKAGE_INSTALLED"
    }
}
