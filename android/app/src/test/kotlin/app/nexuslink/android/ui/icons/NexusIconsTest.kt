// SPDX-License-Identifier: GPL-3.0-or-later
// Additional permission: LICENSES/APP-STORE-EXCEPTION.md
package app.nexuslink.android.ui.icons

import androidx.annotation.DrawableRes
import app.nexuslink.android.R
import app.nexuslink.android.ui.home.HomeCardIds
import app.nexuslink.android.ui.home.homeCardIcon
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.w3c.dom.Element
import java.io.File
import javax.xml.parsers.DocumentBuilderFactory

/**
 * Verifies Android's unified Material Symbols Rounded icon set:
 * filled state mappings, RTL auto-mirroring rules, QS tile manifest wiring,
 * Settings light weight, and knockout-C monochrome launcher & notification marks.
 */
class NexusIconsTest {

    /** Metadata for one Material Symbols Rounded vector drawable in the Android set. */
    private data class NexusIconSpec(
        @DrawableRes val resId: Int,
        val drawableName: String,
        val materialName: String,
        val opsz: Int = 20,
        val weight: Int = 400,
        val filled: Boolean = false,
        val autoMirrored: Boolean = false,
    )

    /** Every Material Symbols Rounded drawable shipped on Android, with mirroring & weight metadata. */
    private val allSpecs: List<NexusIconSpec> = listOf(
        NexusIconSpec(NexusIcons.Back, "ic_back", "arrow_back", opsz = 24, autoMirrored = true),
        NexusIconSpec(NexusIcons.QrScanner, "ic_qr", "qr_code_scanner", opsz = 24),
        NexusIconSpec(NexusIcons.Refresh, "ic_refresh", "refresh", opsz = 24),
        // The app's own rounder megaphone, as on the PC, not Material's campaign (#1273).
        NexusIconSpec(NexusIcons.WhatsNew, "ic_whats_new", "campaign", opsz = 24, autoMirrored = true),
        NexusIconSpec(NexusIcons.Gamepad, "ic_gamepad", "sports_esports", opsz = 24),
        NexusIconSpec(NexusIcons.MoreVertical, "ic_more_vertical", "more_vert", opsz = 24, weight = 300),
        NexusIconSpec(NexusIcons.Add, "ic_add", "add", opsz = 24),
        NexusIconSpec(NexusIcons.Share, "ic_share", "share", opsz = 24),
        NexusIconSpec(NexusIcons.File, "ic_description", "description", opsz = 24),
        NexusIconSpec(NexusIcons.Music, "ic_music", "music_note", opsz = 24),
        NexusIconSpec(NexusIcons.PriorityHigh, "ic_priority_high", "priority_high", opsz = 24),
        NexusIconSpec(NexusIcons.Home, "ic_home", "home"),
        NexusIconSpec(NexusIcons.HomeFilled, "ic_home_filled", "home", filled = true),
        NexusIconSpec(NexusIcons.Settings, "ic_settings", "settings"),
        NexusIconSpec(NexusIcons.SettingsFilled, "ic_settings_filled", "settings", filled = true),
        NexusIconSpec(NexusIcons.Play, "ic_play", "play_arrow", opsz = 24, filled = true),
        NexusIconSpec(NexusIcons.Pause, "ic_pause", "pause", opsz = 24, filled = true),
        NexusIconSpec(NexusIcons.SkipNext, "ic_skip_next", "skip_next", opsz = 24, filled = true),
        NexusIconSpec(NexusIcons.SkipPrevious, "ic_skip_previous", "skip_previous", opsz = 24, filled = true),
        NexusIconSpec(NexusIcons.FastForward, "ic_fast_forward", "fast_forward", opsz = 24, filled = true),
        NexusIconSpec(NexusIcons.FastRewind, "ic_fast_rewind", "fast_rewind", opsz = 24, filled = true),
        NexusIconSpec(NexusIcons.QsClipboard, "ic_qs_clipboard", "content_paste", opsz = 24),
        NexusIconSpec(NexusIcons.QsUsb, "ic_qs_usb", "usb", opsz = 24),
        NexusIconSpec(NexusIcons.Chat, "ic_chat", "chat", autoMirrored = true),
        NexusIconSpec(NexusIcons.Clipboard, "ic_clipboard", "content_paste"),
        NexusIconSpec(NexusIcons.Close, "ic_close", "close"),
        NexusIconSpec(NexusIcons.OpenExternal, "ic_open_external", "open_in_new", autoMirrored = true),
        NexusIconSpec(NexusIcons.Send, "ic_send", "send", autoMirrored = true),
        NexusIconSpec(NexusIcons.Desktop, "ic_desktop", "desktop_windows"),
        NexusIconSpec(NexusIcons.Dashboard, "ic_dashboard", "dashboard"),
        NexusIconSpec(NexusIcons.Schedule, "ic_schedule", "schedule"),
        NexusIconSpec(NexusIcons.Videocam, "ic_videocam", "videocam"),
        NexusIconSpec(NexusIcons.Folder, "ic_folder", "folder"),
        NexusIconSpec(NexusIcons.FolderOpen, "ic_folder_open", "folder_open"),
        NexusIconSpec(NexusIcons.Mic, "ic_mic", "mic"),
        NexusIconSpec(NexusIcons.MicFilled, "ic_mic_filled", "mic", filled = true),
        NexusIconSpec(NexusIcons.MicOff, "ic_mic_off", "mic_off"),
        NexusIconSpec(NexusIcons.MicOffFilled, "ic_mic_off_filled", "mic_off", filled = true),
        NexusIconSpec(NexusIcons.Notifications, "ic_notifications", "notifications"),
        NexusIconSpec(NexusIcons.NotificationsActive, "ic_notifications_active", "notifications_active", filled = true),
        NexusIconSpec(NexusIcons.Speaker, "ic_speaker", "volume_up", autoMirrored = true),
        NexusIconSpec(NexusIcons.SpeakerFilled, "ic_speaker_filled", "volume_up", filled = true, autoMirrored = true),
        NexusIconSpec(NexusIcons.VolumeDown, "ic_volume_down", "volume_down", autoMirrored = true),
        NexusIconSpec(NexusIcons.SoundOff, "ic_sound_off", "volume_off", autoMirrored = true),
        NexusIconSpec(NexusIcons.SoundOffFilled, "ic_sound_off_filled", "volume_off", filled = true, autoMirrored = true),
        NexusIconSpec(NexusIcons.Link, "ic_link", "link"),
        NexusIconSpec(NexusIcons.ExpandMore, "ic_expand_more", "expand_more"),
        NexusIconSpec(NexusIcons.ChevronRight, "ic_chevron_right", "chevron_right", autoMirrored = true),
        NexusIconSpec(NexusIcons.Check, "ic_check", "check"),
        NexusIconSpec(NexusIcons.CheckLight, "ic_check_light", "check", weight = 300),
        NexusIconSpec(NexusIcons.Lock, "ic_lock", "lock"),
        NexusIconSpec(NexusIcons.Window, "ic_web_asset", "web_asset"),
        NexusIconSpec(NexusIcons.Camera, "ic_photo_camera", "photo_camera"),
        NexusIconSpec(NexusIcons.CameraSwitch, "ic_cameraswitch", "cameraswitch"),
        NexusIconSpec(NexusIcons.Flashlight, "ic_flashlight", "flashlight_on"),
        NexusIconSpec(NexusIcons.FlashlightFilled, "ic_flashlight_filled", "flashlight_on", filled = true),
        NexusIconSpec(NexusIcons.Keyboard, "ic_keyboard", "keyboard"),
        NexusIconSpec(NexusIcons.KeyboardFilled, "ic_keyboard_filled", "keyboard", filled = true),
        NexusIconSpec(NexusIcons.Language, "ic_language", "language"),
        NexusIconSpec(NexusIcons.TextFields, "ic_text_fields", "text_fields"),
        NexusIconSpec(NexusIcons.Apps, "ic_apps", "category"),
        NexusIconSpec(NexusIcons.Deck, "ic_deck", "apps"),
        NexusIconSpec(NexusIcons.Terminal, "ic_terminal", "terminal"),
        NexusIconSpec(NexusIcons.ToggleOff, "ic_toggle_off", "toggle_off"),
        NexusIconSpec(NexusIcons.ToggleOn, "ic_toggle_on", "toggle_on", filled = true),
        NexusIconSpec(NexusIcons.Bolt, "ic_bolt", "bolt"),
        NexusIconSpec(NexusIcons.BatteryFull, "ic_battery_full", "battery_full"),
        NexusIconSpec(NexusIcons.Star, "ic_star", "star"),
        NexusIconSpec(NexusIcons.Power, "ic_power", "power_settings_new"),
        NexusIconSpec(NexusIcons.ZoomIn, "ic_zoom_in", "zoom_in"),
        NexusIconSpec(NexusIcons.ZoomOut, "ic_zoom_out", "zoom_out"),
        NexusIconSpec(NexusIcons.MagnifierOff, "ic_search_off", "search_off"),
        NexusIconSpec(NexusIcons.Touchpad, "ic_trackpad_input", "trackpad_input"),
        NexusIconSpec(NexusIcons.TouchApp, "ic_touch_app", "touch_app"),
        NexusIconSpec(NexusIcons.MouseCursorFilled, "ic_mouse_cursor_filled", "arrow_selector_tool", filled = true),
        NexusIconSpec(NexusIcons.LeftClick, "ic_left_click", "left_click"),
        NexusIconSpec(NexusIcons.RightClick, "ic_right_click", "right_click"),
        NexusIconSpec(NexusIcons.Copy, "ic_copy", "content_copy"),
        NexusIconSpec(NexusIcons.TaskView, "ic_task_view", "view_quilt"),
        NexusIconSpec(NexusIcons.Undo, "ic_undo", "undo", autoMirrored = true),
        NexusIconSpec(NexusIcons.KeyboardReturn, "ic_keyboard_return", "keyboard_return", autoMirrored = true),
        NexusIconSpec(NexusIcons.Backspace, "ic_backspace", "backspace", autoMirrored = true),
        NexusIconSpec(NexusIcons.Fullscreen, "ic_fullscreen", "fullscreen"),
        NexusIconSpec(NexusIcons.FullscreenExit, "ic_fullscreen_exit", "fullscreen_exit"),
        NexusIconSpec(NexusIcons.ScreenRotation, "ic_screen_rotation", "screen_rotation"),
        NexusIconSpec(NexusIcons.ArrowLeft, "ic_arrow_left", "arrow_back"),
        NexusIconSpec(NexusIcons.ArrowUp, "ic_arrow_up", "arrow_upward"),
        NexusIconSpec(NexusIcons.ArrowDown, "ic_arrow_down", "arrow_downward"),
        NexusIconSpec(NexusIcons.ArrowRight, "ic_arrow_right", "arrow_forward"),
        NexusIconSpec(NexusIcons.Movie, "ic_movie", "movie"),
        NexusIconSpec(NexusIcons.Tv, "ic_tv", "tv"),
        NexusIconSpec(NexusIcons.Brush, "ic_brush", "brush"),
        NexusIconSpec(NexusIcons.Save, "ic_save", "save"),
        NexusIconSpec(NexusIcons.Search, "ic_search", "search"),
        NexusIconSpec(NexusIcons.Delete, "ic_delete", "delete"),
        NexusIconSpec(NexusIcons.Visibility, "ic_visibility", "visibility"),
        NexusIconSpec(NexusIcons.Edit, "ic_edit", "edit"),
        NexusIconSpec(NexusIcons.Redo, "ic_redo", "redo", autoMirrored = true),
        NexusIconSpec(NexusIcons.Checklist, "ic_checklist", "checklist"),
        NexusIconSpec(NexusIcons.DragIndicator, "ic_drag_indicator", "drag_indicator"),
        NexusIconSpec(NexusIcons.VisibilityOff, "ic_visibility_off", "visibility_off"),
        NexusIconSpec(NexusIcons.Tune, "ic_tune", "tune"),
        NexusIconSpec(NexusIcons.LockOpen, "ic_lock_open", "lock_open_right"),
        NexusIconSpec(NexusIcons.DarkMode, "ic_dark_mode", "dark_mode"),
        NexusIconSpec(NexusIcons.Restart, "ic_restart", "restart_alt"),
        NexusIconSpec(NexusIcons.History, "ic_history", "history"),
        NexusIconSpec(NexusIcons.Wifi, "ic_wifi", "wifi"),
        NexusIconSpec(NexusIcons.WidgetBell, "ic_widget_bell", "notifications"),
        NexusIconSpec(NexusIcons.WidgetChevron, "ic_widget_chevron", "expand_more"),
        NexusIconSpec(NexusIcons.WidgetClip, "ic_widget_clip", "content_paste"),
        NexusIconSpec(NexusIcons.WidgetFile, "ic_widget_file", "description"),
        NexusIconSpec(NexusIcons.WidgetPc, "ic_widget_pc", "desktop_windows"),
        NexusIconSpec(NexusIcons.WidgetPower, "ic_widget_power", "power_settings_new"),
        NexusIconSpec(NexusIcons.WidgetSend, "ic_widget_send", "send", autoMirrored = true),
        NexusIconSpec(NexusIcons.Pref.Power, "ic_settings_power", "bolt", opsz = 24, weight = 300),
        NexusIconSpec(NexusIcons.Pref.Notifications, "ic_settings_notifications", "notifications", opsz = 24, weight = 300),
        NexusIconSpec(NexusIcons.Pref.Calls, "ic_settings_calls", "call", opsz = 24, weight = 300),
        NexusIconSpec(NexusIcons.Pref.Clipboard, "ic_settings_clipboard", "content_paste", opsz = 24, weight = 300),
        NexusIconSpec(NexusIcons.Pref.Files, "ic_settings_files", "folder", opsz = 24, weight = 300),
        NexusIconSpec(NexusIcons.Pref.Screen, "ic_settings_screen", "desktop_windows", opsz = 24, weight = 300),
        NexusIconSpec(NexusIcons.Pref.Sound, "ic_settings_sound", "volume_up", opsz = 24, weight = 300, autoMirrored = true),
        NexusIconSpec(NexusIcons.Pref.Connection, "ic_settings_connection", "wifi", opsz = 24, weight = 300),
        NexusIconSpec(NexusIcons.Pref.Battery, "ic_settings_battery", "battery_full", opsz = 24, weight = 300),
        NexusIconSpec(NexusIcons.Pref.Appearance, "ic_settings_appearance", "palette", opsz = 24, weight = 300),
        NexusIconSpec(NexusIcons.Pref.Privacy, "ic_settings_privacy", "shield", opsz = 24, weight = 300),
        NexusIconSpec(NexusIcons.Pref.Help, "ic_settings_help", "help", opsz = 24, weight = 300),
        NexusIconSpec(NexusIcons.Pref.Pc, "ic_settings_pc", "computer", opsz = 24, weight = 300),
        NexusIconSpec(NexusIcons.Pref.Phone, "ic_settings_phone", "smartphone", opsz = 24, weight = 300),
        NexusIconSpec(NexusIcons.Pref.Add, "ic_settings_add", "add", opsz = 24, weight = 300),
        NexusIconSpec(NexusIcons.Pref.Name, "ic_settings_name", "label", opsz = 24, weight = 300),
        NexusIconSpec(NexusIcons.Pref.Search, "ic_settings_search", "search", opsz = 24, weight = 300),
        NexusIconSpec(NexusIcons.Pref.Chevron, "ic_settings_chevron", "chevron_right", opsz = 24, weight = 300, autoMirrored = true),
        NexusIconSpec(NexusIcons.Pref.Warning, "ic_settings_warning", "warning", opsz = 24, weight = 300),
        NexusIconSpec(NexusIcons.Pref.CheckCircle, "ic_settings_check_circle", "check_circle", opsz = 24, weight = 300),
        NexusIconSpec(NexusIcons.Pref.Report, "ic_settings_report", "flag", opsz = 24, weight = 300),
        NexusIconSpec(NexusIcons.Pref.Reports, "ic_settings_reports", "forum", opsz = 24, weight = 300),
        NexusIconSpec(NexusIcons.Pref.Guide, "ic_settings_guide", "menu_book", opsz = 24, weight = 300),
        NexusIconSpec(NexusIcons.Pref.Walkthrough, "ic_settings_walkthrough", "play_circle", opsz = 24, weight = 300),
        NexusIconSpec(NexusIcons.Pref.Language, "ic_settings_language", "language", opsz = 24, weight = 300),
        NexusIconSpec(NexusIcons.Pref.Apps, "ic_settings_apps", "category", opsz = 24, weight = 300),
        NexusIconSpec(NexusIcons.Pref.Tiles, "ic_settings_tiles", "apps", opsz = 24, weight = 300),
        NexusIconSpec(NexusIcons.Pref.Mic, "ic_settings_mic", "mic", opsz = 24, weight = 300),
        NexusIconSpec(NexusIcons.Pref.Camera, "ic_settings_camera", "videocam", opsz = 24, weight = 300),
        NexusIconSpec(NexusIcons.Pref.Link, "ic_settings_link", "link", opsz = 24, weight = 300),
        NexusIconSpec(NexusIcons.Pref.Fingerprint, "ic_settings_fingerprint", "fingerprint", opsz = 24, weight = 300),
        NexusIconSpec(NexusIcons.Pref.Away, "ic_settings_away", "location_on", opsz = 24, weight = 300),
        NexusIconSpec(NexusIcons.Pref.Open, "ic_settings_open", "open_in_new", opsz = 24, weight = 300, autoMirrored = true),
        NexusIconSpec(NexusIcons.Pref.Expand, "ic_settings_expand", "expand_more", opsz = 24, weight = 300),
        NexusIconSpec(NexusIcons.Pref.Close, "ic_settings_close", "close", opsz = 24, weight = 300),
        NexusIconSpec(NexusIcons.Pref.Back, "ic_settings_back", "arrow_back", opsz = 24, weight = 300, autoMirrored = true),
    )

    private val mainDir: File = listOf(File("src/main"), File("app/src/main"), File("android/app/src/main"))
        .firstOrNull { it.isDirectory }
        ?: error("Could not locate src/main from ${File(".").absolutePath}")

    private fun parseXml(relativePath: String): Element {
        val file = File(mainDir, relativePath)
        assertTrue("Expected $relativePath to exist", file.isFile)
        return DocumentBuilderFactory.newInstance().newDocumentBuilder().parse(file).documentElement
    }

    @Test
    fun `dock tabs use filled icons when selected and outlined when unselected`() {
        assertEquals(R.drawable.ic_home_filled, NexusIcons.forTab(NavTabIcon.Home, selected = true))
        assertEquals(R.drawable.ic_home, NexusIcons.forTab(NavTabIcon.Home, selected = false))
        assertEquals(R.drawable.ic_settings_filled, NexusIcons.forTab(NavTabIcon.Settings, selected = true))
        assertEquals(R.drawable.ic_settings, NexusIcons.forTab(NavTabIcon.Settings, selected = false))
        assertNotEquals(
            NexusIcons.forTab(NavTabIcon.Home, selected = true),
            NexusIcons.forTab(NavTabIcon.Home, selected = false),
        )
        assertNotEquals(
            NexusIcons.forTab(NavTabIcon.Settings, selected = true),
            NexusIcons.forTab(NavTabIcon.Settings, selected = false),
        )
    }

    @Test
    fun `toggles switch both glyph and filled state`() {
        assertEquals(R.drawable.ic_pause, NexusIcons.forPlayback(playing = true))
        assertEquals(R.drawable.ic_play, NexusIcons.forPlayback(playing = false))

        assertEquals(R.drawable.ic_sound_off_filled, NexusIcons.forMute(muted = true))
        assertEquals(R.drawable.ic_sound_off, NexusIcons.forMute(muted = true, filledWhenMuted = false))
        assertEquals(R.drawable.ic_speaker, NexusIcons.forMute(muted = false))

        assertEquals(R.drawable.ic_speaker_filled, NexusIcons.forSpeakerActive(active = true))
        assertEquals(R.drawable.ic_speaker, NexusIcons.forSpeakerActive(active = false))

        assertEquals(R.drawable.ic_mic, NexusIcons.forMic(muted = false, active = false))
        assertEquals(R.drawable.ic_mic_filled, NexusIcons.forMic(muted = false, active = true))
        assertEquals(R.drawable.ic_mic_off, NexusIcons.forMic(muted = true, active = false))
        assertEquals(R.drawable.ic_mic_off_filled, NexusIcons.forMic(muted = true, active = true))

        assertEquals(R.drawable.ic_notifications_active, NexusIcons.forRing(ringing = true))
        assertEquals(R.drawable.ic_notifications, NexusIcons.forRing(ringing = false))

        assertEquals(R.drawable.ic_mouse_cursor_filled, NexusIcons.forMirrorMode(mouseMode = true))
        assertEquals(R.drawable.ic_touch_app, NexusIcons.forMirrorMode(mouseMode = false))

        assertEquals(R.drawable.ic_keyboard_filled, NexusIcons.forKeyboard(open = true))
        assertEquals(R.drawable.ic_keyboard, NexusIcons.forKeyboard(open = false))

        assertEquals(R.drawable.ic_fullscreen_exit, NexusIcons.forFullScreen(isFullScreen = true))
        assertEquals(R.drawable.ic_fullscreen, NexusIcons.forFullScreen(isFullScreen = false))
    }

    @Test
    fun `deck icon mapping matches desktop metaphors and highlighted filled states`() {
        assertEquals(R.drawable.ic_play, NexusIcons.forDeckIcon("play"))
        assertEquals(R.drawable.ic_play, NexusIcons.forDeckIcon("play_pause"))
        assertEquals(R.drawable.ic_pause, NexusIcons.forDeckIcon("pause"))
        assertEquals(R.drawable.ic_skip_next, NexusIcons.forDeckIcon("skip_next"))
        assertEquals(R.drawable.ic_skip_next, NexusIcons.forDeckIcon("next"))
        assertEquals(R.drawable.ic_skip_previous, NexusIcons.forDeckIcon("skip_previous"))
        assertEquals(R.drawable.ic_skip_previous, NexusIcons.forDeckIcon("prev"))
        assertEquals(R.drawable.ic_speaker, NexusIcons.forDeckIcon("volume_up"))
        assertEquals(R.drawable.ic_volume_down, NexusIcons.forDeckIcon("volume_down"))
        assertEquals(R.drawable.ic_sound_off, NexusIcons.forDeckIcon("volume_off", highlighted = false))
        assertEquals(R.drawable.ic_sound_off_filled, NexusIcons.forDeckIcon("volume_off", highlighted = true))
        assertEquals(R.drawable.ic_sound_off_filled, NexusIcons.forDeckIcon("volume_mute", highlighted = true))
        assertEquals(R.drawable.ic_mic, NexusIcons.forDeckIcon("mic", highlighted = false))
        assertEquals(R.drawable.ic_mic_filled, NexusIcons.forDeckIcon("mic", highlighted = true))
        assertEquals(R.drawable.ic_mic_off, NexusIcons.forDeckIcon("mic_off", highlighted = false))
        assertEquals(R.drawable.ic_mic_off_filled, NexusIcons.forDeckIcon("mic_off", highlighted = true))
        assertEquals(R.drawable.ic_web_asset, NexusIcons.forDeckIcon("switch_window"))
        assertEquals(R.drawable.ic_web_asset, NexusIcons.forDeckIcon("window"))
        assertEquals(R.drawable.ic_web_asset, NexusIcons.forDeckIcon("windows"))
        assertEquals(R.drawable.ic_photo_camera, NexusIcons.forDeckIcon("screenshot"))
        assertEquals(R.drawable.ic_photo_camera, NexusIcons.forDeckIcon("camera"))
        assertEquals(R.drawable.ic_keyboard, NexusIcons.forDeckIcon("shortcut"))
        assertEquals(R.drawable.ic_apps, NexusIcons.forDeckIcon("app"))
        assertEquals(R.drawable.ic_apps, NexusIcons.forDeckIcon("rocket"))
        assertEquals(R.drawable.ic_toggle_off, NexusIcons.forDeckIcon("toggle"))
        assertEquals(R.drawable.ic_toggle_on, NexusIcons.forDeckIcon("toggle_on"))
        assertEquals(R.drawable.ic_bolt, NexusIcons.forDeckIcon("spark"))
        assertEquals(R.drawable.ic_bolt, NexusIcons.forDeckIcon("sparkle"))
        assertEquals(R.drawable.ic_bolt, NexusIcons.forDeckIcon("bolt"))
        assertEquals(R.drawable.ic_trackpad_input, NexusIcons.forDeckIcon("touchpad"))
        assertEquals(R.drawable.ic_power, NexusIcons.forDeckIcon("power"))
        assertEquals(R.drawable.ic_power, NexusIcons.forDeckIcon("unknown_key"))
    }

    @Test
    fun `every registered drawable xml matches its spec mirroring and filled outline rules`() {
        assertEquals(
            "Duplicate resource IDs in allSpecs",
            allSpecs.size,
            allSpecs.map { it.resId }.toSet().size,
        )
        for (spec in allSpecs) {
            val root = parseXml("res/drawable/${spec.drawableName}.xml")
            assertEquals("vector", root.tagName)
            assertEquals("960", root.getAttribute("android:viewportWidth"))
            assertEquals("960", root.getAttribute("android:viewportHeight"))
            assertEquals(
                "autoMirrored mismatch on ${spec.drawableName}",
                spec.autoMirrored,
                root.getAttribute("android:autoMirrored") == "true",
            )
            val paths = root.getElementsByTagName("path")
            assertTrue("${spec.drawableName} must contain at least one path", paths.length > 0)
            for (i in 0 until paths.length) {
                val p = paths.item(i) as Element
                assertEquals(
                    "${spec.drawableName} must use filled Material outline, not strokeColor",
                    "",
                    p.getAttribute("android:strokeColor"),
                )
                assertTrue(
                    "${spec.drawableName} must define android:fillColor",
                    p.getAttribute("android:fillColor").isNotEmpty(),
                )
            }
        }
    }

    @Test
    fun `home card previews use registered icons from the shared set`() {
        val registered = allSpecs.map { it.resId }.toSet()
        val cards = listOf(
            HomeCardIds.PC,
            HomeCardIds.PEER,
            HomeCardIds.NOW_PLAYING,
            HomeCardIds.CONTROL,
            HomeCardIds.SEND,
            HomeCardIds.SOUND,
            HomeCardIds.SYSTEM_POWER,
            HomeCardIds.LOCAL_SEND,
            HomeCardIds.CLIPBOARD,
            HomeCardIds.TIMELINE,
        )
        for (card in cards) {
            assertTrue("Home card $card must use a NexusIcons drawable", homeCardIcon(card) in registered)
        }
        assertEquals(NexusIcons.Dashboard, homeCardIcon(HomeCardIds.CONTROL))
        assertEquals(NexusIcons.Send, homeCardIcon(HomeCardIds.SEND))
    }

    @Test
    fun `qs tile icons are white and wired into the manifest`() {
        for (name in listOf("ic_qs_clipboard", "ic_qs_usb")) {
            val root = parseXml("res/drawable/$name.xml")
            val path = root.getElementsByTagName("path").item(0) as Element
            assertEquals("#FFFFFFFF", path.getAttribute("android:fillColor"))
        }

        val manifest = parseXml("AndroidManifest.xml")
        val services = manifest.getElementsByTagName("service")
        val iconsByService = mutableMapOf<String, String>()
        for (i in 0 until services.length) {
            val el = services.item(i) as Element
            iconsByService[el.getAttribute("android:name")] = el.getAttribute("android:icon")
        }
        assertEquals("@drawable/ic_qs_clipboard", iconsByService[".clipboard.ClipboardTileService"])
        assertEquals("@drawable/ic_qs_usb", iconsByService[".service.UsbOnlyTileService"])
    }

    @Test
    fun `launcher monochrome and notification icons use knockout c filled paths and approved scales`() {
        val mono = parseXml("res/drawable/ic_launcher_monochrome.xml")
        val monoGroup = mono.getElementsByTagName("group").item(0) as Element
        assertEquals("0.68", monoGroup.getAttribute("android:scaleX"))
        assertEquals("0.68", monoGroup.getAttribute("android:scaleY"))
        val monoPaths = mono.getElementsByTagName("path")
        assertEquals(3, monoPaths.length)
        for (i in 0 until monoPaths.length) {
            val p = monoPaths.item(i) as Element
            assertEquals("#FFFFFFFF", p.getAttribute("android:fillColor"))
            assertEquals("", p.getAttribute("android:strokeColor"))
        }

        val notif = parseXml("res/drawable/ic_notification.xml")
        val notifGroup = notif.getElementsByTagName("group").item(0) as Element
        assertEquals("0.96", notifGroup.getAttribute("android:scaleX"))
        assertEquals("0.96", notifGroup.getAttribute("android:scaleY"))
        val notifPaths = notif.getElementsByTagName("path")
        assertEquals(3, notifPaths.length)
        for (i in 0 until notifPaths.length) {
            val p = notifPaths.item(i) as Element
            assertEquals("#FFFFFFFF", p.getAttribute("android:fillColor"))
            assertEquals("", p.getAttribute("android:strokeColor"))
        }
    }
}
