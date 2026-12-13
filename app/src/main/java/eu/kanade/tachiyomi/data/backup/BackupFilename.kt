package eu.kanade.tachiyomi.data.backup

import eu.kanade.tachiyomi.BuildConfig
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale
import uniffi.yokai_backup.isBackupFilename

object BackupFilename {
    fun create(): String {
        val date = SimpleDateFormat("yyyy-MM-dd_HH-mm", Locale.getDefault()).format(Date())
        return "${BuildConfig.APPLICATION_ID}_$date.tachibk"
    }

    fun isBackup(fileName: String): Boolean = isBackupFilename(BuildConfig.APPLICATION_ID, fileName)
}
