"""Validate the transferred App Store identity before running Xcode."""
import os
from pathlib import Path
import plistlib
import re
import sys


def export_options(profile, bundle):
    if not re.fullmatch(r"[a-zA-Z0-9-]+(?:\.[a-zA-Z0-9-]+)+", bundle):
        sys.exit("Set IOS_BUNDLE_ID from the transferred App Store Connect record.")
    team, = profile["TeamIdentifier"]
    ent = profile["Entitlements"]
    # A transferred App ID can retain its previous owner's prefix.
    prefix, = profile["ApplicationIdentifierPrefix"]
    if (ent["application-identifier"] != f"{prefix}.{bundle}"
            or ent["com.apple.developer.team-identifier"] != team):
        sys.exit("The profile does not match the app or signing team.")
    if (ent.get("get-task-allow") or "ProvisionedDevices" in profile
            or profile.get("ProvisionsAllDevices") or "iOS" not in profile["Platform"]
            or not ent.get("beta-reports-active")):
        sys.exit("An iOS App Store distribution profile is required.")
    return dict(method="app-store-connect", destination="export", teamID=team,
                signingStyle="manual", provisioningProfiles={bundle: profile["UUID"]},
                uploadSymbols=False, manageAppVersionAndBuildNumber=False)


if __name__ == "__main__":
    profile = plistlib.loads(Path("profile.plist").read_bytes())
    options = export_options(profile, os.environ["IOS_BUNDLE_ID"])
    Path("export.plist").write_bytes(plistlib.dumps(options))
