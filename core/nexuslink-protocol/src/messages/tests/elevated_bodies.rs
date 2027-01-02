// SPDX-License-Identifier: MPL-2.0

#[cfg(test)]
mod tests {
    use crate::messages::*;

    #[test]
    fn elevated_usb_only_runs_the_apps_own_helper_and_grants() {
        let apk = "/data/app/~~kG3x_Q==/app.nexuslink-Ab1-cD2==/base.apk";
        let start = ElevatedUsbStart {
            apk: apk.into(),
            token: "0123456789abcdef0123456789abcdef0123456789abcdef".into(),
            grants: vec![
                "pm grant app.nexuslink android.permission.WRITE_SECURE_SETTINGS".into(),
                "appops set app.nexuslink RECEIVE_SENSITIVE_NOTIFICATIONS allow".into(),
                "cmd notification allow_dnd app.nexuslink".into(),
                "cmd notification allow_listener app.nexuslink/app.nexuslink.android.notifications.NotificationListener"
                    .into(),
            ],
        };
        assert!(start.is_valid());

        // Before Android 11 the package's folder sits right under /data/app.
        assert!(
            ElevatedUsbStart { apk: "/data/app/app.nexuslink-1/base.apk".into(), ..start.clone() }
                .is_valid()
        );
        for apk in [
            "/data/app/other.app-1/base.apk",
            "/sdcard/app.nexuslink/base.apk",
            // Other apps whose package merely contains NexusLink's.
            "/data/app/~~kG3x_Q==/com.x.app.nexuslink.y-Ab1==/base.apk",
            "/data/app/~~kG3x_Q==/app.nexuslink.evil-Ab1==/base.apk",
            "/data/app/~~kG3x_Q==/app.nexuslinkx-Ab1==/base.apk",
            "/data/app/app.nexuslink.evil-1/base.apk",
            "/data/app/~~kG3x_Q==/other-1/app.nexuslink-1/base.apk",
            "/data/app/~~kG3x_Q==/app.nexuslink/base.apk",
            "/data/app/~~kG3x_Q==/app.nexuslink-/base.apk",
            "/data/app/~~/app.nexuslink-1/base.apk",
            "/data/app/x/app.nexuslink-1/base.apk",
            "/data/app/app.nexuslink-1/../../evil/base.apk",
            "/data/app/app.nexuslink-1/base.apk; reboot",
            "/data/app/app.nexuslink-1/base.apk$(id)",
            // `CLASSPATH` takes a list split on `:`.
            "/data/app/app.nexuslink-x:sdcard/base.apk",
            "/data/app/~~kG3x_Q==/app.nexuslink-1:sdcard/base.apk",
        ] {
            assert!(!ElevatedUsbStart { apk: apk.into(), ..start.clone() }.is_valid(), "{apk}");
        }
        for grant in [
            "pm grant com.other android.permission.WRITE_SECURE_SETTINGS",
            "pm grant app.nexuslink android.permission.X; rm -rf /sdcard",
            "pm grant app.nexuslink android.permission.X && reboot",
            "appops set app.nexuslink.evil SYSTEM_ALERT_WINDOW allow",
            "cmd notification allow_listener com.other/x.Listener",
            "cmd notification allow_dnd com.other",
            "settings put global adb_enabled 1",
            "reboot",
        ] {
            assert!(!ElevatedUsbStart { grants: vec![grant.into()], ..start.clone() }.is_valid(), "{grant}");
        }
        assert!(
            !ElevatedUsbStart { token: "not-hex-token-not-hex-token-not-hex".into(), ..start.clone() }
                .is_valid()
        );
        assert!(!ElevatedUsbStart { grants: vec![start.grants[0].clone(); 9], ..start.clone() }.is_valid());
        // The side-by-side test build grants itself, in debug builds only.
        let dev = ElevatedUsbStart {
            apk: "/data/app/~~kG3x_Q==/app.nexuslink.dev-Ab1-cD2==/base.apk".into(),
            grants: vec![
                "pm grant app.nexuslink.dev android.permission.WRITE_SECURE_SETTINGS".into(),
                "cmd notification allow_listener app.nexuslink.dev/app.nexuslink.android.notifications.NotificationListener".into(),
            ],
            ..start
        };
        assert_eq!(dev.is_valid(), cfg!(debug_assertions));
    }

    #[test]
    fn an_adb_code_is_hex_and_never_printed() {
        let nonce = "0123456789abcdef0123456789abcdef";
        let ask = AdbProve { nonce: nonce.into() };
        assert!(ask.is_valid());
        assert!(!format!("{ask:?}").contains(nonce));
        for bad in [
            "",
            "0123456789abcdef",
            "0123456789ABCDEF0123456789ABCDEF",
            "0123456789abcdef0123456789abcde ",
            "0123456789abcdef0123456789;reboot",
            "0123456789abcdef0123456789abcdef0",
        ] {
            assert!(!AdbProve { nonce: bad.into() }.is_valid(), "{bad}");
        }
    }
}
