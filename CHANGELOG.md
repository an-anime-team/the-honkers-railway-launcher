# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- Retargeted the launcher from Honkai: Star Rail to Petit Planet (星布谷地)
- Added `src/game_info.rs` as the single source of truth for the target game's executable, data folder, install folders, process name and background API business id
- Renamed the application to `Petit Planet Launcher` (`moe.launcher.petit-planet-launcher`), including desktop entry, AppStream metadata, glib resources and launcher data folder
- Updated UI copy (window title, welcome page, about dialog, locales) for the new game
- Removed the HSR-only "open wishes" menu entry

## [1.15.3] - 2026-09-11

### Added

- Added NTSync as a wine sync method (cosmetic/no-op, NTSync is used automatically on supported wine versions)
- Added command-line arguments help text
- Added GPU selector for hybrid GPU systems

### Fixed

- Fixed %temp% and %game% command keywords being mixed up

### Changed

- Improved readability of progress bar text
- Updated French locale

## [1.15.2] - 2026-06-30

### Added

- Added option to skip telemetry disabling

### Fixed

- Fixed mfc140 installation

## [1.15.1] - 2026-06-02

### Fixed

- Fixed repair progress reporting
- Fixed several minor inefficiencies in download/repair

### Changed

- Improved repair progress bar by changing the total amount to the amount of files that didn't pass the check

## [1.15.0] - 2026-05-16

### Added

- Added "Import game" button
- Added setting to enable Winewayland to make the game use Wayland instead of X11
- Added additional methods of detecting game version

### Fixed

- Fixed game version detection through game files

### Changed

- Changed .version file format to be an ascii text file that can be edited in a text editor.
  Old format files will still work correctly and will be overwritten on game update.
- Changed sophon download and update backend, introducing performance improvements and various fixes

## [1.14.5] - 2026-04-23

### Added

- Added support for layered and animated backgrounds. You can disable video background in settings.

### Fixed

- Fixed parts of the game update function to handle new files
- Fixed a panic when the launcher folder is a broken symlink, the launcher will exit with an
  error message instead

### Changed

- Changed mfc140 installation method to not use winetricks

### Removed

- Removed dependency on dwebp/libwebp-utils

## [1.14.4] - 2026-02-13

### Added

- Added mfc140 dependency installation
- Added "remake prefix" button

## [1.14.3] - 2026-02-12

### Fixed

- Fixed game pre-downloading and repairing

## [1.14.2] - 2025-12-21

### Fixed

- Fixed game repair, which was broken due to change of the download/update method

## [1.14.1] - 2025-12-18

### Fixed

- Fixed insufficient debug.log message filtering, resulting in large log files on download/update

## [1.14.0] - 2025-12-17

### Changed

- Changed the download and update method to anticipate future migration in the API

## [1.13.0] - 12.11.2025

### Fixed

- Fixed size of images in the "Appearance" preferences section (most noticeable on flatpak)
- Updated default window size in classic appearance option to match the other launchers
- Fixed the package name for libwebp-utils on Arch Linux

## [1.12.1] - 25.09.2025

### Fixed

- Fixed some places that should have localized strings being empty instead

## [1.12.0] - 22.09.2025

### Added

- Added DXVK installation check for broken dxvk installations

## [1.11.1] - 13.09.2025

### Changed

- Removed build-time dependency on protobuf

## [1.11.0] - 10.09.2025

### Added

- Added (initial?) support for `wow64` wine builds

### Changed

- Removed support for launching with Proton from the launcher.
  Launching with proton externally is unaffected.

### Fixed

- Fixed error determining currently installed voiceover version.
  The launcher assumes latest is installed if it can't find the `.version` file.

## [1.10.0] - 14.01.2025

### Added

- Added (untested) support for new `hdiffmap.json` update file
- Added `zh-tw` localization

## [1.9.1] - 05.12.2024

### Fixed

- (supposedly) fixed background picture updating
- (supposedly) fixed wishes URL parsing
- Fixed game version parsing on updated game files layout

## [1.9.0] - 09.10.2024

### Removed

- Removed Discord RPC support

## [1.8.2] - 11.09.2024

### Added

- Added support for new game installation format
- Added 7z binary requirement

## [1.8.1] - 02.09.2024

### Fixed

- Fixed gamescope config file layout

## [1.8.0] - 01.09.2024

### Added

- Apply chmod 755 to extracted files if 7z was used

### Changed

- Reworked gamescope settings

### Fixed

- Create cache folder if it doesn't exist
- (potentially) fixed a bug with pre-download button
- Fixed calculation of unpacked files size due to API changes
- Respect downloaded file size in free space check

## [1.7.1] - 03.08.2024

### Removed

- Removed `p7zip` dependency

## [1.7.0] - 02.08.2024

### Added

- Added "Indonesia" wine language option
- Added writing of the game's output to the `game.log` file in the launcher's folder.
  Size of this file is controlled by the `LAUNCHER_GAME_LOG_FILE_LIMIT` environment variable.
- Respect root `.version` file for game version parsing
- Added 2.4.0 voiceovers sizes

### Fixed

- Fixed `dwebp` package name for fedora during initial setup
- Fixed Discord RPC updates

### Changed

- Changed background images processing logic
- Prioritize parsed game version over the API response

### Removed

- Removed `xdelta3` dependency
- Removed migrate installation feature

## [1.6.1] - 02.07.2024

### Added

- Handle dwebp re-coding errors
- Added 2.3.0 voiceovers sizes

### Fixed

- Added workaround for wrong pre-downloads API format

## [1.6.0] - 17.06.2024

### Added

- List missing dependencies on non-standard distros during initial setup
- Added 2.2.0 voiceovers sizes

### Fixed

- Fixed Italian localization breaking the launcher

### Changed

- Support new game API
- Improved background pictures processing
- Updated desktop file entry to include "aagl" keyword
- Localized `force-grab-cursor` to Ukrainian

## [1.5.5] - 08.05.2024

### Added

- Added Czech

## [1.5.4] - 27.03.2024

### Changed

- Updated voiceovers sizes
- Updated game version parsing algorithm

## [1.5.3] - 24.03.2024

### Added

- Bundle `applications-system-symbolic` icon to the app
- Added "force grab cursor" option to the gamescope settings
- Added Thai
- Added Ukrainian

### Fixed

- Fixed GtkSwitch UI state representation

### Changed

- Update wish url
- Updated dependencies
- Improved app args parsing
- Updated locales

### Fixed

- Fixed GtkSwitch UI state representation

## [1.5.2] - 29.12.2023

### Fixed

- Fixed "Kill game process" button

### Changed

- Updated Turkish
- Updated German
- Updated Polish
- Updated Chinese

## [1.5.1] - 15.11.2023

### Added

- Added `UpdatingPermissions` installation step
- Downloaders now will skip finished files and truncate them if needed
- Added new fix for the API responses
- Added voiceovers repairing support
- Added special tooltips for concerning patch status

### Fixed

- Fixed launch button color in concerning patches

### Changed

- Increased voiceovers version prediction error
- Updated FPS Unlocker version which fixes new game version integration issue
- Updated Turkish
- Updated German
- Updated Chinese
- Updated Polish

## [1.5.0] - 13.11.2023

### Added

- Added Vietnamese
- Added Korean
- Added Dutch
- Made free space checks resolve symlinks
- Added voiceovers support
- Added new `Concerning` patch status

### Changed

- Updated development libraries versions
- Updated Japanese
- Updated Chinese

## [1.4.0] - 20.08.2023

### Added

- Added feature to map wine drives
- Added `%launch_args%` magic word for game launching command.
  Now you can use `%bash_command% <script> %launch_args%` to run custom script
- Added `--session <name>` flag to switch active session
- Added Portuguese
- Added Polish

### Fixed

- Fixed logo size in the first run window

### Changed

- Updated Turkish
- Updated Italian
- Updated Japanese
- Updated Swedish
- Improved files migration code. In the best case scenarios, it will work immediately now
- Updated wishes url extractor to use new cache storage

## [1.3.0] - 02.08.2023

### Added

- Added new gamescope version compatibility
- Added "launcher behavior" option
- Added "kill game process" button when chosen behavior keeps launcher window open
- Bundled some icons into the app for consistency across the systems
- Added better panics handler
- Added Swedish

### Fixed

- Fixed predownload button sensitivity

### Changed

- Improved pre-downloads state checking
- Replaced translation functions by `tr!` macro
- Reworked app resources structure

## [1.2.5] - 19.07.2023

### Fixed

- Added a workaround to remove outdated `Telemetry.dll` file which fixes login error 400 in game login screen

## [1.2.4] - 17.07.2023

### Fixed

- Fixed jadeite patch state handling from the metadata file
- Fixed game pre-downloading button sensitivity when the update was partially downloaded, but then interrupted
- Fixed game pre-downloading button visibility when jadeite patch state is not "verified"

## [1.2.3] - 14.07.2023

### Fixed

- Fixed telemetry disabling

### Changed

- Updated Italian
- Updated Hungarian
- Updated Japanese
- Updated Indonesian
- Updated Spanish
- Updated Turkish
- Updated Chinese

## [1.2.2] - 18.06.2023

### Added

- Added deletion of old patch files (just in case)
- Added telemetry disabling state support
- Added Discord RPC icons updating

### Changed

- Replaced xlua patch by "disable mhypbase" option
- Returned back old `background` file path

## [1.2.1] - 15.06.2023

### Added

- Added Discord RPC icon selection
- Added Japanese
- Added Hungarian
- Integrated Jadeite patch

### Fixed

- Fixed default launcher language selection at the first start
- Fixed some installer updates reporting (including "checking free space")
- Fixed check button style for newly made sessions
- Fixed repairer's NaN progress
- Fixed game session selection when current one is removed

### Changed

- Reworked game sessions selection
- Updated Indonesian
- Updated French
- Made initial tasks async which has decreased startup time
- Updated Spanish

### Removed

- Removed patch mirror migration

## [1.2.0] - 24.05.2023

### Added

- Added Italian
- Added Indonesian
- Added dynamic main button icon switching
- Set button label as "Resume" when the diff is part downloaded
- Added options to use wine / gstreamer shared libraries from selected wine build.
  These options will configure `LD_LIBRARY_PATH` and `GST_PLUGIN_PATH` environment variables
- Added setting of `LC_ALL` in wine lang setting
- Added `LAUNCHER_REQUESTS_TIMEOUT` environment variable

### Fixed

- Fixed session applying on each launcher start
- Fixed predownload button ui
- Fixed proton builds integration with sandbox
- Fixed compatibility between sessions manager and sandbox
- Fixed sandboxing of inexisting folders

### Changed

- Apply selected session before launching the game.
  This will properly save your game session when you switch between wine prefixes
- Redesigned main button
- Used `whatadistro` to identify recommended package manager in the first run window
- Moved a lot of settings to separate page
- Set fsr quality mode in enhancements settings instead of strength
- Updated fps unlocker data
- Made temporary workaround to the game API changes
- Increased default requests timeout to 8 seconds
- Updated minreq to support `http_proxy`-like variables

### Removed

- Removed Futex2 wine sync option

## [1.1.0] - 06.05.2023

### Added

- Added game settings section
- Added game sessions manager
- Added `LAUNCHER_FOLDER` variable support.
  Using this you can specify root path where the launcher stores `config.json` and other files
- Added patch repository mirror

### Changed

- Improved launcher logo rendering quality
- Reworked entry rows in the settings

### Fixed

- Fixed sandboxed game running (sounds are broken for now)

## [1.0.0] - 01.05.2023

🚀 Initial release

<br>

[unreleased]: https://github.com/an-anime-team/the-honkers-railway-launcher/compare/1.15.3...next
[1.15.3]: https://github.com/an-anime-team/the-honkers-railway-launcher/compare/1.15.2...1.15.3
[1.15.2]: https://github.com/an-anime-team/the-honkers-railway-launcher/compare/1.15.1...1.15.2
[1.15.1]: https://github.com/an-anime-team/the-honkers-railway-launcher/compare/1.15.0...1.15.1
[1.15.0]: https://github.com/an-anime-team/the-honkers-railway-launcher/compare/1.14.5...1.15.0
[1.14.5]: https://github.com/an-anime-team/the-honkers-railway-launcher/compare/1.14.4...1.14.5
[1.14.4]: https://github.com/an-anime-team/the-honkers-railway-launcher/compare/1.14.3...1.14.4
[1.14.3]: https://github.com/an-anime-team/the-honkers-railway-launcher/compare/1.14.2...1.14.3
[1.14.2]: https://github.com/an-anime-team/the-honkers-railway-launcher/compare/1.14.1...1.14.2
[1.14.1]: https://github.com/an-anime-team/the-honkers-railway-launcher/compare/1.14.0...1.14.1
[1.14.0]: https://github.com/an-anime-team/the-honkers-railway-launcher/compare/1.13.0...1.14.0
[1.13.0]: https://github.com/an-anime-team/the-honkers-railway-launcher/compare/1.12.1...1.13.0
[1.12.1]: https://github.com/an-anime-team/the-honkers-railway-launcher/compare/1.12.0...1.12.1
[1.12.0]: https://github.com/an-anime-team/the-honkers-railway-launcher/compare/1.11.1...1.12.0
[1.11.1]: https://github.com/an-anime-team/the-honkers-railway-launcher/compare/1.11.0...1.11.1
[1.11.0]: https://github.com/an-anime-team/the-honkers-railway-launcher/compare/1.10.0...1.11.0
[1.10.0]: https://github.com/an-anime-team/the-honkers-railway-launcher/compare/1.9.1...1.10.0
[1.9.1]: https://github.com/an-anime-team/the-honkers-railway-launcher/compare/1.9.0...1.9.1
[1.9.0]: https://github.com/an-anime-team/the-honkers-railway-launcher/compare/1.8.2...1.9.0
[1.8.2]: https://github.com/an-anime-team/the-honkers-railway-launcher/compare/1.8.1...1.8.2
[1.8.1]: https://github.com/an-anime-team/the-honkers-railway-launcher/compare/1.8.0...1.8.1
[1.8.0]: https://github.com/an-anime-team/the-honkers-railway-launcher/compare/1.7.1...1.8.0
[1.7.1]: https://github.com/an-anime-team/the-honkers-railway-launcher/compare/1.7.0...1.7.1
[1.7.0]: https://github.com/an-anime-team/the-honkers-railway-launcher/compare/1.6.1...1.7.0
[1.6.1]: https://github.com/an-anime-team/the-honkers-railway-launcher/compare/1.6.0...1.6.1
[1.6.0]: https://github.com/an-anime-team/the-honkers-railway-launcher/compare/1.5.5...1.6.0
[1.5.5]: https://github.com/an-anime-team/the-honkers-railway-launcher/compare/1.5.4...1.5.5
[1.5.4]: https://github.com/an-anime-team/the-honkers-railway-launcher/compare/1.5.3...1.5.4
[1.5.3]: https://github.com/an-anime-team/the-honkers-railway-launcher/compare/1.5.2...1.5.3
[1.5.2]: https://github.com/an-anime-team/the-honkers-railway-launcher/compare/1.5.1...1.5.2
[1.5.1]: https://github.com/an-anime-team/the-honkers-railway-launcher/compare/1.5.0...1.5.1
[1.5.0]: https://github.com/an-anime-team/the-honkers-railway-launcher/compare/1.4.0...1.5.0
[1.4.0]: https://github.com/an-anime-team/the-honkers-railway-launcher/compare/1.3.0...1.4.0
[1.3.0]: https://github.com/an-anime-team/the-honkers-railway-launcher/compare/1.2.5...1.3.0
[1.2.5]: https://github.com/an-anime-team/the-honkers-railway-launcher/compare/1.2.4...1.2.5
[1.2.4]: https://github.com/an-anime-team/the-honkers-railway-launcher/compare/1.2.3...1.2.4
[1.2.3]: https://github.com/an-anime-team/the-honkers-railway-launcher/compare/1.2.2...1.2.3
[1.2.2]: https://github.com/an-anime-team/the-honkers-railway-launcher/compare/1.2.1...1.2.2
[1.2.1]: https://github.com/an-anime-team/the-honkers-railway-launcher/compare/1.2.0...1.2.1
[1.2.0]: https://github.com/an-anime-team/the-honkers-railway-launcher/compare/1.1.0...1.2.0
[1.1.0]: https://github.com/an-anime-team/the-honkers-railway-launcher/compare/1.0.0...1.1.0
[1.0.0]: https://github.com/an-anime-team/the-honkers-railway-launcher/releases/tag/1.0.0
