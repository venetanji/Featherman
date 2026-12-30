"""Prepare iOS resources for the same Rust entry point used by the simulator."""
from pathlib import Path
import json
import plistlib
import struct
import sys

out = Path(sys.argv[1])
for notice in ("OFL.txt", "Vanilla.txt"):
    (out / notice).write_bytes((Path("../fonts") / notice).read_bytes())
icons = out / "Assets.xcassets/AppIcon.appiconset"
icons.mkdir(parents=True, exist_ok=True)
(icons.parent / "Contents.json").write_text('{"info":{"author":"xcode","version":1}}')
(icons / "Contents.json").write_text(json.dumps({
    "images": [{"filename": "Icon.png", "idiom": "universal", "platform": "ios", "size": "1024x1024"}],
    "info": {"author": "xcode", "version": 1}
}))
# The shared icon is already the opaque App Store master. Do not re-encode it.
icon = Path("steam/icon.png").read_bytes()
if (not icon.startswith(b"\x89PNG\r\n\x1a\n") or
        struct.unpack_from(">IIBB", icon, 16) != (1024, 1024, 8, 2)):
    raise ValueError("Expected a 1024x1024 RGB PNG at steam/icon.png")
(icons / "Icon.png").write_bytes(icon)
info = dict(CFBundleExecutable="$(EXECUTABLE_NAME)", CFBundleIdentifier="$(PRODUCT_BUNDLE_IDENTIFIER)",
            CFBundleName="Featherman", CFBundlePackageType="APPL", CFBundleInfoDictionaryVersion="6.0",
            CFBundleShortVersionString="$(MARKETING_VERSION)", CFBundleVersion="$(CURRENT_PROJECT_VERSION)",
            LSRequiresIPhoneOS=True, UILaunchScreen={}, UIRequiresFullScreen=True,
            # Offline game. Reassess if the app or its dependencies add encryption.
            ITSAppUsesNonExemptEncryption=False,
            UIApplicationSceneManifest={
                "UIApplicationSupportsMultipleScenes": False,
                "UISceneConfigurations": {"UIWindowSceneSessionRoleApplication": [{
                    "UISceneConfigurationName": "Featherman",
                    "UISceneDelegateClassName": "FeathermanSceneDelegate",
                }]},
            },
            UIStatusBarHidden=True, UISupportedInterfaceOrientations=[
                "UIInterfaceOrientationLandscapeLeft", "UIInterfaceOrientationLandscapeRight"])
(out / "Info.plist").write_bytes(plistlib.dumps(info))
privacy = dict(NSPrivacyTracking=False, NSPrivacyCollectedDataTypes=[], NSPrivacyAccessedAPITypes=[
    dict(NSPrivacyAccessedAPIType="NSPrivacyAccessedAPICategory"+category,
         NSPrivacyAccessedAPITypeReasons=[reason])
    for category, reason in (("SystemBootTime", "35F9.1"), ("FileTimestamp", "C617.1"))])
(out / "PrivacyInfo.xcprivacy").write_bytes(plistlib.dumps(privacy))
