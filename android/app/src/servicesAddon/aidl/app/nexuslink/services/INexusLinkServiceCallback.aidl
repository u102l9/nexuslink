// SPDX-License-Identifier: GPL-3.0-or-later
// Additional permission: LICENSES/APP-STORE-EXCEPTION.md
package app.nexuslink.services;

import app.nexuslink.services.ServiceStatus;

oneway interface INexusLinkServiceCallback {
    void onClipboardChanged(String text, String html, boolean isSensitive);
    void onInputBlocked();
    void onStatusChanged(in ServiceStatus status);
}
