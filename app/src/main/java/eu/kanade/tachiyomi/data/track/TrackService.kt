package eu.kanade.tachiyomi.data.track

import androidx.annotation.CallSuper
import androidx.annotation.DrawableRes
import dev.icerock.moko.resources.StringResource
import eu.kanade.tachiyomi.data.database.models.Track
import eu.kanade.tachiyomi.data.database.models.isOneShotOrCompleted
import eu.kanade.tachiyomi.data.track.model.TrackSearch
import eu.kanade.tachiyomi.network.NetworkHelper
import kotlinx.collections.immutable.ImmutableList
import kotlinx.collections.immutable.toImmutableList
import okhttp3.OkHttpClient
import uniffi.yokai_track.ChapterState
import uniffi.yokai_track.TrackState
import uniffi.yokai_track.Tracker
import uniffi.yokai_track.completedStatus as completedStatusOf
import uniffi.yokai_track.displayScore as displayScoreOf
import uniffi.yokai_track.indexToScore as indexToScoreOf
import uniffi.yokai_track.isCompletedStatus as isCompletedStatusOf
import uniffi.yokai_track.newTrackState
import uniffi.yokai_track.nextStatus
import uniffi.yokai_track.planningStatus as planningStatusOf
import uniffi.yokai_track.readingStatus as readingStatusOf
import uniffi.yokai_track.scoreList as scoreListOf
import uniffi.yokai_track.statusList as statusListOf
import uniffi.yokai_track.supportsReadingDates as supportsReadingDatesOf
import uniffi.yokai_track.tenPointScore as tenPointScoreOf
import uy.kohesive.injekt.injectLazy
import yokai.domain.chapter.interactor.GetChapter
import yokai.domain.history.interactor.GetHistory
import yokai.domain.manga.interactor.GetManga

abstract class TrackService(val id: Long) {

    val trackPreferences: TrackPreferences by injectLazy()
    val networkService: NetworkHelper by injectLazy()
    val getChapter: GetChapter by injectLazy()
    val getManga: GetManga by injectLazy()
    val getHistory: GetHistory by injectLazy()

    open fun canRemoveFromService() = false
    open val client: OkHttpClient
        get() = networkService.client

    // Name of the manga sync service to display
    abstract fun nameRes(): StringResource

    abstract val tracker: Tracker

    /**
     * Value of the AniList score type preference. Only AniList scores depend on it.
     */
    protected open val scoreType: String? get() = null

    // Application and remote support for reading dates
    val supportsReadingDates: Boolean get() = supportsReadingDatesOf(tracker)

    @DrawableRes
    abstract fun getLogo(): Int

    abstract fun getTrackerColor(): Int

    abstract fun getLogoColor(): Int

    fun getStatusList(): List<Int> = statusListOf(tracker)

    fun isCompletedStatus(index: Int): Boolean = isCompletedStatusOf(tracker, index)

    fun completedStatus(): Int = completedStatusOf(tracker)
    fun readingStatus(): Int = readingStatusOf(tracker)
    fun planningStatus(): Int = planningStatusOf(tracker)

    abstract fun getStatus(status: Int): String

    abstract fun getGlobalStatus(status: Int): String

    fun getScoreList(): ImmutableList<String> = scoreListOf(tracker, scoreType).toImmutableList()

    fun indexToScore(index: Int): Float = indexToScoreOf(tracker, index, scoreType)

    fun get10PointScore(score: Float): Float = tenPointScoreOf(tracker, score)

    fun displayScore(track: Track): String = displayScoreOf(tracker, track.score, scoreType)

    abstract suspend fun add(track: Track): Track

    abstract suspend fun update(track: Track, setToRead: Boolean = false): Track

    abstract suspend fun bind(track: Track): Track

    abstract suspend fun search(query: String): List<TrackSearch>

    abstract suspend fun refresh(track: Track): Track

    abstract suspend fun login(username: String, password: String): Boolean

    open suspend fun removeFromService(track: Track): Boolean = false

    fun updateTrackStatus(
        track: Track,
        setToReadStatus: Boolean,
        setToComplete: Boolean = false,
        mustReadToComplete: Boolean = false,
    ) {
        track.status = nextStatus(tracker, track.toState(), setToReadStatus, setToComplete, mustReadToComplete)
    }

    @CallSuper
    open fun logout() {
        trackPreferences.setCredentials(this, "", "")
    }

    open val isLogged: Boolean
        get() = getUsername().isNotEmpty() &&
            getPassword().isNotEmpty()

    fun getUsername() = trackPreferences.trackUsername(this).get()

    fun getPassword() = trackPreferences.trackPassword(this).get()

    fun saveCredentials(username: String, password: String) {
        trackPreferences.setCredentials(this, username, password)
    }
}

suspend fun TrackService.updateNewTrackInfo(track: Track) {
    val manga = getManga.awaitById(track.manga_id)
    val chapters = getChapter.awaitAll(track.manga_id, false)
    val history = if (supportsReadingDates) getHistory.awaitAllByMangaId(track.manga_id) else emptyList()
    val state = newTrackState(
        tracker,
        track.toState(),
        chapters.map { ChapterState(it.read, it.source_order, it.chapter_number) },
        history.map { it.last_read },
        manga?.isOneShotOrCompleted() == true,
    )
    track.status = state.status
    track.last_chapter_read = state.lastChapterRead
    track.started_reading_date = state.startedReadingDate
    track.finished_reading_date = state.finishedReadingDate
}

private fun Track.toState() = TrackState(
    status = status,
    lastChapterRead = last_chapter_read,
    totalChapters = total_chapters,
    startedReadingDate = started_reading_date,
    finishedReadingDate = finished_reading_date,
)
