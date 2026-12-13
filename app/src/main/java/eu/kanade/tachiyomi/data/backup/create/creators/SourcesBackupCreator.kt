package eu.kanade.tachiyomi.data.backup.create.creators

import eu.kanade.tachiyomi.data.backup.toBackupSource
import eu.kanade.tachiyomi.source.SourceManager
import uniffi.yokai_backup.BackupManga
import uniffi.yokai_backup.BackupSource
import uy.kohesive.injekt.Injekt
import uy.kohesive.injekt.api.get

class SourcesBackupCreator(
    private val sourceManager: SourceManager = Injekt.get(),
) {
    operator fun invoke(mangas: List<BackupManga>): List<BackupSource> {
        return mangas
            .asSequence()
            .map { it.source }
            .distinct()
            .map { sourceManager.getOrStub(it) }
            .map { it.toBackupSource() }
            .toList()
    }
}
