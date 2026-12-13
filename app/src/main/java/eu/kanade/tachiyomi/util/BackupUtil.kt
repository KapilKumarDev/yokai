package eu.kanade.tachiyomi.util

import android.content.Context
import android.net.Uri
import uniffi.yokai_backup.Backup
import uniffi.yokai_backup.decodeBackup as decodeBackupBytes

object BackupUtil {
    /**
     * Decode a potentially-gzipped backup.
     */
    fun decodeBackup(context: Context, uri: Uri): Backup {
        val bytes = context.contentResolver.openInputStream(uri)!!.use { it.readBytes() }
        return decodeBackupBytes(bytes)
    }
}
