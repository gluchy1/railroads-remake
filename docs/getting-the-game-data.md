# Installation guide

1. Install the original game. Patch 1.1 is optional.
2. Download railroads-re and unpack it to any folder.
3. Run it. If the original game is not found, select the folder that contains `Assets` and `Resource`.

Saves and options are stored in `Documents/railroads-re` (Classic) and `Documents/railroads-re-experimental` (Extended).

## First start

The builds are not signed, so the system blocks them the first time.

- Windows: click *More info*, then *Run anyway*.
- macOS: open *System Settings* > *Privacy & Security* and click *Open Anyway*.

## macOS

railroads-re needs the files of the Windows version. Copy the game folder from a PC or download it on the Mac.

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
