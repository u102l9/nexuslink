// SPDX-License-Identifier: GPL-3.0-or-later
// Additional permission: LICENSES/APP-STORE-EXCEPTION.md
package app.nexuslink.android.ui.home

import android.content.Context
import android.text.format.DateUtils
import androidx.annotation.DrawableRes
import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import app.nexuslink.android.R
import app.nexuslink.android.clipboard.looksSecret
import app.nexuslink.android.ui.chat.AttachmentLook
import app.nexuslink.android.ui.chat.NoteState
import app.nexuslink.android.ui.chat.lookOfFile
import app.nexuslink.android.ui.chat.noteState
import app.nexuslink.android.ui.icons.NexusIcons
import app.nexuslink.core.TimelineEntry
import app.nexuslink.core.TimelineKind

// How a clip or a timeline entry is written, the same on Home's cards and on their pages.

/** "From Desk PC", or "Sent to Desk PC". */
@Composable
internal fun clipDirection(incoming: Boolean, deviceName: String): String =
    stringResource(if (incoming) R.string.clipboard_history_from else R.string.clipboard_history_sent_to, deviceName)

/** [clipDirection] of an entry; a note written here says how far it got, in the chat's own words. */
@Composable
internal fun timelineDirection(entry: TimelineEntry): String =
    when (if (entry.kind == TimelineKind.MESSAGE && !entry.incoming) noteState(entry.target) else NoteState.Sent) {
        NoteState.Waiting -> stringResource(R.string.chat_state_waiting)
        NoteState.Failed -> stringResource(R.string.chat_state_failed)
        NoteState.Sent -> clipDirection(entry.incoming, entry.deviceName)
    }

/** The time for something from today, else its date, with the year when it's another one. */
internal fun shortWhen(context: Context, timestampSecs: Long): String {
    val ms = timestampSecs * 1000L
    val flags = if (DateUtils.isToday(ms)) {
        DateUtils.FORMAT_SHOW_TIME
    } else {
        DateUtils.FORMAT_SHOW_DATE or DateUtils.FORMAT_ABBREV_MONTH
    }
    return DateUtils.formatDateTime(context, ms, flags)
}

/** What an entry is, never which way it went: its second line says that. */
@DrawableRes
internal fun timelineIcon(entry: TimelineEntry): Int = when (entry.kind) {
    TimelineKind.CLIP -> NexusIcons.Clipboard
    TimelineKind.LINK -> NexusIcons.Link
    TimelineKind.MESSAGE -> NexusIcons.Chat
    TimelineKind.PHOTO -> NexusIcons.Camera
    TimelineKind.RECORDING -> NexusIcons.Mic
    TimelineKind.SESSION -> NexusIcons.Desktop
    TimelineKind.FILE -> when (lookOfFile(entry.title)) {
        AttachmentLook.Image -> NexusIcons.Camera
        AttachmentLook.Video -> NexusIcons.Videocam
        AttachmentLook.Audio -> NexusIcons.Music
        AttachmentLook.File -> NexusIcons.File
    }
}

/** Whether an entry is copied text that looks secret, so only a tap shows it ([looksSecret]). */
internal fun isSecretEntry(entry: TimelineEntry): Boolean =
    entry.kind == TimelineKind.CLIP && !isPictureClip(entry) &&
        // The core may title a clip in its own words and keep the text itself in `target`.
        (looksSecret(entry.title) || looksSecret(entry.target))
