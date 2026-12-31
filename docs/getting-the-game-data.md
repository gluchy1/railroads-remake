# Installation guide

1. Install the original game. On Windows, use the Steam, GOG or disc version. Patch 1.1 is optional. On a Mac, install the Mac
   version from Steam. On Linux, see [below](#linux).
2. Download railroads-re and unpack it to any folder.
3. Run it. It finds the original game by itself. If it does not, select the folder of the original game. On Windows and Linux this
   folder contains `Assets` and `Resource`, on a Mac it contains `SMRailroadsData`.

railroads-re needs one of these:

- Windows 10 or later (64-bit)
- macOS 11 or later
- 64-bit Linux (x86-64 or ARM64) with glibc 2.35 or later, for example Ubuntu 22.04, and X11 or Xwayland

Saves and options are stored in `Documents/railroads-re` (Classic) and `Documents/railroads-re-experimental` (Extended). You can
have both versions at the same time.

## First start

The downloads are not signed, so Windows and macOS block them the first time.

### Windows

Click *More info*, then *Run anyway*.

Smart App Control in Windows 11 can block the game without this option. It has no exceptions for single apps.

### macOS

1. Open the app. macOS says that it was not opened. Click *Done*, not *Move to Trash*.
2. Open *System Settings* > *Privacy & Security*, scroll down and click *Open Anyway*. The button is there for about an hour.
3. Confirm with your password.

You may need to do this again after an update.

### Linux

1. In Steam, open the properties of Sid Meier's Railroads! and turn on Steam Play under *Compatibility*. Then install the game. You
   don't have to start it.
2. Unpack railroads-re and run it:

```sh
tar -xzf Railroads-RE-linux.tar.gz
./Railroads-RE
```

On an ARM computer the file is `Railroads-RE-linux-arm64.tar.gz`. For Extended, use `Railroads-RE-Extended` in both names.

If you have the GOG version, unpack its installer with [innoextract](https://constexpr.org/innoextract/) and select that folder.

## Windows version on a Mac

The Mac version includes the holiday scenario and films. You can also use the Windows files on a Mac.
Copy the game folder from a PC or download it on the Mac.

GOG:

```sh
brew install innoextract
innoextract --gog --output-dir ~/Games/Railroads setup_sid_meiers_railroads*.exe
```

Steam:

```sh
brew install --cask steamcmd
steamcmd +@sSteamCmdForcePlatformType windows +force_install_dir ~/Games/Railroads \
         +login YOUR_STEAM_NAME +app_update 7600 validate +quit
```

## Troubleshooting

If railroads-re reports that the folder is not complete, verify the game files in Steam or GOG Galaxy, or reinstall the game from
the disc.
