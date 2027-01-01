// SPDX-License-Identifier: GPL-3.0-or-later
// Additional permission: LICENSES/APP-STORE-EXCEPTION.md
package app.nexuslink.android.ui.pairing

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.nexuslink.android.R
import app.nexuslink.android.core.LocalNetwork
import app.nexuslink.android.ui.PermissionPrompts
import app.nexuslink.android.ui.kit.FilledTonalButton

/**
 * In place of "Looking for PCs…" while Android keeps NexusLink off the network ([LocalNetwork]):
 * no PC would ever turn up. Allow asks again, or opens the app's settings once Android won't.
 */
@Composable
internal fun LocalNetworkHint(modifier: Modifier = Modifier) {
    Column(modifier = modifier, verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Text(
            stringResource(R.string.local_network_text),
            style = MaterialTheme.typography.bodyMedium,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
        FilledTonalButton(
            onClick = { PermissionPrompts.ask(arrayOf(LocalNetwork.PERMISSION)) },
            modifier = Modifier.fillMaxWidth(),
        ) {
            Text(stringResource(R.string.action_allow))
        }
    }
}
