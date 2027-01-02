// SPDX-License-Identifier: GPL-3.0-or-later
// Additional permission: LICENSES/APP-STORE-EXCEPTION.md
//
// main.swift — Entry point for NexusLinkCamera.systemextension.

import CoreMediaIO
import Foundation

@main
enum NexusLinkCameraMain {
    static func main() {
        autoreleasepool {
            let providerSource = NexusLinkProviderSource(clientQueue: nil)
            CMIOExtensionProvider.startService(provider: providerSource.provider)
            CFRunLoopRun()
        }
    }
}
