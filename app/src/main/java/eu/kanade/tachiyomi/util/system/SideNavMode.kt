package eu.kanade.tachiyomi.util.system

import dev.icerock.moko.resources.StringResource
import yokai.i18n.MR

enum class SideNavMode(val prefValue: Int, val stringRes: StringResource) {
    DEFAULT(0, MR.strings.default_behavior),
    NEVER(1, MR.strings.never),
    ALWAYS(2, MR.strings.always),
}
