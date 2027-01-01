// SPDX-License-Identifier: GPL-3.0-or-later
// Additional permission: LICENSES/APP-STORE-EXCEPTION.md
import QtQuick
import app.nexuslink

// Settings, Help and about: report a problem, guides and project links.
SettingsSection {
    required property Item page

    settingsSection: "help"
    iconPath: page.category("help").icon
    title: page.sectionTitle("help")
    subtitle: page.category("help").subtitle
    groupLabel: page.groupLabelFor("help")
    onePage: page.onePage
    shown: page.sectionShown("help")
    isNew: page.newSections.indexOf("help") >= 0
    prefetch: page.buildRest
    onToggled: page.toggleSection("help")

    SettingsBody {
        Card {
            width: parent.width
            Column {
                width: parent.width
                ListRow {
                    width: parent.width
                    iconPath: StrokeIcons.warning
                    title: qsTranslate("SettingsPage", "Report a problem")
                    description: qsTranslate("SettingsPage", "You see the whole report before it's sent.")
                    Button {
                        variant: "fill"
                        size: "sm"
                        text: qsTranslate("SettingsPage", "Start")
                        onClicked: Report.open()
                    }
                }
                Divider { width: parent.width }
                ListRow {
                    width: parent.width
                    iconPath: StrokeIcons.messages
                    title: qsTranslate("SettingsPage", "Your reports")
                    description: qsTranslate("SettingsPage", "Read answers and reply, without a GitHub account.")
                    Button {
                        variant: "tonal"
                        size: "sm"
                        text: qsTranslate("SettingsPage", "Open")
                        onClicked: Report.openConversations("")
                    }
                }
                Divider { width: parent.width }
                ListRow {
                    width: parent.width
                    iconPath: StrokeIcons.compass
                    title: qsTranslate("SettingsPage", "Setup walkthrough")
                    Button {
                        variant: "tonal"
                        size: "sm"
                        text: qsTranslate("SettingsPage", "Open")
                        onClicked: Preferences.restartWalkthrough()
                    }
                }
                Divider { width: parent.width }
                ListRow {
                    width: parent.width
                    iconPath: Icons.book
                    title: qsTranslate("SettingsPage", "Features guide")
                    description: qsTranslate("SettingsPage", "What each feature needs and where to find it.")
                    Button {
                        variant: "tonal"
                        size: "sm"
                        text: qsTranslate("SettingsPage", "Open")
                        onClicked: AppController.currentPage = "guide"
                    }
                }
                Divider { width: parent.width }
                ListRow {
                    width: parent.width
                    iconPath: StrokeIcons.desktop
                    title: qsTranslate("SettingsPage", "NexusLink %1").arg(AppController.version)
                    description: qsTranslate("SettingsPage", "This PC: %1").arg(AppController.deviceName)
                    Button {
                        variant: "outline"
                        size: "sm"
                        iconPath: Icons.folder
                        text: qsTranslate("SettingsPage", "Open logs")
                        onClicked: Qt.openUrlExternally(Diagnostics.logsUrl())
                    }
                }
            }
        }

        Card {
            width: parent.width
            Column {
                width: parent.width
                Txt { text: qsTranslate("SettingsPage", "Project"); role: "label"; muted: true; bottomPadding: 4 }
                ListRow {
                    width: parent.width
                    iconPath: StrokeIcons.brandGitHub
                    iconFilled: true
                    title: qsTranslate("SettingsPage", "GitHub")
                    description: qsTranslate("SettingsPage", "Source code, issues and releases.")
                    Button {
                        variant: "tonal"
                        size: "sm"
                        text: qsTranslate("SettingsPage", "Open")
                        onClicked: Links.open("repo")
                    }
                }
            }
        }
    }
}
