// SPDX-License-Identifier: GPL-3.0-or-later
// Additional permission: LICENSES/APP-STORE-EXCEPTION.md
package app.nexuslink.android.ui

/** The links that differ between builds ([Link]): the Google Play build's.
 * It links neither the code nor its APKs, so those stay empty, and [Link.open]
 * opens nothing empty. */
internal object StoreLinks {
    const val REPO = ""
    const val RELEASES = ""
    /** Reports still go to the report service; the app doesn't link their issues on GitHub. */
    const val ISSUES = ""
    const val PRIVACY = ""
    /** The hosts these point at. */
    val HOSTS: Set<String> = emptySet()
}
