// SPDX-License-Identifier: GPL-3.0-or-later
// Additional permission: LICENSES/APP-STORE-EXCEPTION.md
package app.nexuslink.android.ui

/** The links that differ between builds ([Link]): the F-Droid build's, the same as the GitHub build's. */
internal object StoreLinks {
    const val REPO = "https://github.com/u102l9/nexuslink"
    const val RELEASES = "https://github.com/u102l9/nexuslink/releases"
    /** A filed report's issue: this, then its number. */
    const val ISSUES = "https://github.com/u102l9/nexuslink/issues/"
    /** Settings links the repository's privacy page from the guide instead. */
    const val PRIVACY = ""
    /** The hosts these point at. */
    val HOSTS: Set<String> = setOf("github.com")
}
