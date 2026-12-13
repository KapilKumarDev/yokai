package eu.kanade.tachiyomi.data.backup

import eu.kanade.tachiyomi.data.database.models.Category
import eu.kanade.tachiyomi.data.database.models.CategoryImpl
import eu.kanade.tachiyomi.data.database.models.ChapterImpl
import eu.kanade.tachiyomi.data.database.models.MangaImpl
import eu.kanade.tachiyomi.data.database.models.Track
import eu.kanade.tachiyomi.data.database.models.TrackImpl
import eu.kanade.tachiyomi.data.database.models.readingModeType
import eu.kanade.tachiyomi.data.library.CustomMangaManager
import eu.kanade.tachiyomi.domain.manga.models.Manga
import eu.kanade.tachiyomi.source.Source
import eu.kanade.tachiyomi.source.model.UpdateStrategy
import eu.kanade.tachiyomi.source.model.decodeMemoBytes
import eu.kanade.tachiyomi.source.model.encodeMemoBytes
import eu.kanade.tachiyomi.source.model.safeMemo
import uniffi.yokai_backup.BackupCategory
import uniffi.yokai_backup.BackupChapter
import uniffi.yokai_backup.BackupManga
import uniffi.yokai_backup.BackupSource
import uniffi.yokai_backup.BackupTracking
import yokai.domain.library.custom.model.CustomMangaInfo

fun BackupManga.toMangaImpl(): MangaImpl {
    return MangaImpl(
        source = this.source,
        url = this.url,
    ).apply {
        title = this@toMangaImpl.title
        artist = this@toMangaImpl.artist
        author = this@toMangaImpl.author
        description = this@toMangaImpl.description
        genre = this@toMangaImpl.genre.joinToString()
        status = this@toMangaImpl.status
        thumbnail_url = this@toMangaImpl.thumbnailUrl
        favorite = this@toMangaImpl.favorite
        date_added = this@toMangaImpl.dateAdded
        viewer_flags = (this@toMangaImpl.viewerFlags ?: this@toMangaImpl.viewer)
            .takeIf { it != 0 }
            ?: -1
        chapter_flags = this@toMangaImpl.chapterFlags
        update_strategy = UpdateStrategy.entries.getOrElse(this@toMangaImpl.updateStrategy) {
            UpdateStrategy.ALWAYS_UPDATE
        }
        memo = this@toMangaImpl.memo.decodeMemoBytes()
    }
}

fun BackupManga.toChapterImpls(): List<ChapterImpl> = chapters.map { it.toChapterImpl() }

fun BackupManga.toTrackImpls(): List<TrackImpl> = tracking.map { it.toTrackImpl() }

fun BackupManga.toCustomMangaInfo(): CustomMangaInfo? {
    if (customTitle == null &&
        customArtist == null &&
        customAuthor == null &&
        customDescription == null &&
        customGenre.isEmpty() &&
        customStatus == 0
    ) {
        return null
    }
    return CustomMangaInfo(
        mangaId = 0L,
        title = customTitle,
        author = customAuthor,
        artist = customArtist,
        description = customDescription,
        genre = customGenre.takeIf { it.isNotEmpty() }?.joinToString(),
        status = customStatus,
    )
}

fun BackupChapter.toChapterImpl(): ChapterImpl {
    return ChapterImpl().apply {
        url = this@toChapterImpl.url
        name = this@toChapterImpl.name
        chapter_number = this@toChapterImpl.chapterNumber
        scanlator = this@toChapterImpl.scanlator
        read = this@toChapterImpl.read
        bookmark = this@toChapterImpl.bookmark
        last_page_read = this@toChapterImpl.lastPageRead
        date_fetch = this@toChapterImpl.dateFetch
        date_upload = this@toChapterImpl.dateUpload
        source_order = this@toChapterImpl.sourceOrder
        pages_left = this@toChapterImpl.pagesLeft
        memo = this@toChapterImpl.memo.decodeMemoBytes()
    }
}

fun BackupTracking.toTrackImpl(): TrackImpl {
    return TrackImpl().apply {
        sync_id = this@toTrackImpl.syncId.toLong()
        media_id = this@toTrackImpl.mediaId
        library_id = this@toTrackImpl.libraryId
        title = this@toTrackImpl.title
        last_chapter_read = this@toTrackImpl.lastChapterRead
        total_chapters = this@toTrackImpl.totalChapters.toLong()
        score = this@toTrackImpl.score
        status = this@toTrackImpl.status
        started_reading_date = this@toTrackImpl.startedReadingDate
        finished_reading_date = this@toTrackImpl.finishedReadingDate
        tracking_url = this@toTrackImpl.trackingUrl
    }
}

fun BackupCategory.toCategoryImpl(): CategoryImpl {
    return CategoryImpl().apply {
        name = this@toCategoryImpl.name
        flags = this@toCategoryImpl.flags
        order = this@toCategoryImpl.order
        mangaSort = this@toCategoryImpl.mangaSort?.toChar()
    }
}

fun Manga.toBackupManga(
    excludedScanlators: Set<String>,
    customMangaManager: CustomMangaManager?,
): BackupManga {
    val custom = customMangaManager?.getManga(this)
    return BackupManga(
        source = source,
        url = url,
        title = originalTitle,
        artist = originalArtist,
        author = originalAuthor,
        description = originalDescription,
        genre = getOriginalGenres() ?: emptyList(),
        status = originalStatus,
        thumbnailUrl = thumbnail_url,
        dateAdded = date_added,
        viewer = readingModeType,
        chapters = emptyList(),
        categories = emptyList(),
        tracking = emptyList(),
        favorite = favorite,
        chapterFlags = chapter_flags,
        viewerFlags = viewer_flags.takeIf { it != -1 } ?: 0,
        history = emptyList(),
        updateStrategy = update_strategy.ordinal,
        excludedScanlators = excludedScanlators.toList(),
        memo = safeMemo().encodeMemoBytes(),
        customStatus = custom?.status ?: 0,
        customTitle = custom?.title,
        customArtist = custom?.artist,
        customAuthor = custom?.author,
        customDescription = custom?.description,
        customGenre = custom?.getGenres().orEmpty(),
    )
}

fun Track.toBackupTracking(): BackupTracking {
    return BackupTracking(
        syncId = sync_id.toInt(),
        mediaId = media_id,
        // forced not null so its compatible with 1.x backup system
        libraryId = library_id ?: 0L,
        trackingUrl = tracking_url,
        title = title,
        lastChapterRead = last_chapter_read,
        totalChapters = total_chapters.toInt(),
        score = score,
        status = status,
        startedReadingDate = started_reading_date,
        finishedReadingDate = finished_reading_date,
    )
}

fun Category.toBackupCategory(): BackupCategory {
    return BackupCategory(
        name = name,
        order = order,
        flags = flags,
        mangaSort = mangaSort?.code,
    )
}

fun Source.toBackupSource(): BackupSource = BackupSource(name = name, sourceId = id)

/**
 * Maps a row of the chapters table, see `chaptersQueries.getChaptersByMangaId`.
 */
@Suppress("LongParameterList", "UNUSED_PARAMETER")
fun mapBackupChapter(
    id: Long,
    mangaId: Long,
    url: String,
    name: String,
    scanlator: String?,
    read: Boolean,
    bookmark: Boolean,
    lastPageRead: Long,
    pagesLeft: Long,
    chapterNumber: Double,
    sourceOrder: Long,
    dateFetch: Long,
    dateUpload: Long,
    memo: String,
) = BackupChapter(
    url = url,
    name = name,
    scanlator = scanlator,
    read = read,
    bookmark = bookmark,
    lastPageRead = lastPageRead.toInt(),
    dateFetch = dateFetch,
    dateUpload = dateUpload,
    chapterNumber = chapterNumber.toFloat(),
    sourceOrder = sourceOrder.toInt(),
    memo = memo.encodeToByteArray(),
    pagesLeft = pagesLeft.toInt(),
)
