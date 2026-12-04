//! Petit Planet (星布谷地) specific metadata.
//!
//! Every place where the launcher has to know *which* game it is running lives
//! here, so the paths, the executable, the process name and the launcher folder
//! stay in sync with each other.

use std::path::PathBuf;

/// Name of the game's main executable, located in the game installation folder.
pub const GAME_EXE: &str = "PetitPlanet.exe";

/// Telemetry library inside the game's Unity data folder (`PetitPlanet_Data`).
///
/// The launcher removes it before launching the game when it is present.
pub const GAME_TELEMETRY_DLL: &str = "PetitPlanet_Data/Plugins/x86_64/Telemetry.dll";

/// Prefix of the game's business id in the HoYoPlay background API
/// (`game_info_list[].game.biz`).
pub const GAME_BIZ_PREFIX: &str = "pp_";

/// Default folder name of the global game installation.
pub const GAME_FOLDER: &str = "PetitPlanet";

/// Default folder name of the Chinese game installation.
pub const GAME_FOLDER_CHINA: &str = "PetitPlanet China";

/// Name of the launcher's own folder inside `$XDG_DATA_HOME` / `$XDG_CACHE_HOME`.
pub const LAUNCHER_FOLDER_NAME: &str = "petit-planet-launcher";

/// Pattern used to match the running game process, e.g. with `pkill -f`.
pub fn game_process_pattern() -> String {
    GAME_EXE.replace('.', "\\.")
}

/// Make the SDK-derived launcher folders use this launcher's own name instead of
/// the upstream one, unless the user already pointed them somewhere explicitly.
///
/// The SDK resolves both folders from its own hardcoded folder name, so they are
/// overridden through the environment variables it checks first. Must be called
/// before the first access to `LAUNCHER_FOLDER` / `CACHE_FOLDER`.
pub fn ensure_launcher_folders() {
    if std::env::var_os("LAUNCHER_FOLDER").is_none() {
        if let Some(dir) = base_dir("XDG_DATA_HOME", ".local/share") {
            std::env::set_var("LAUNCHER_FOLDER", dir.join(LAUNCHER_FOLDER_NAME));
        }
    }

    if std::env::var_os("CACHE_FOLDER").is_none() {
        if let Some(dir) = base_dir("XDG_CACHE_HOME", ".cache") {
            std::env::set_var("CACHE_FOLDER", dir.join(LAUNCHER_FOLDER_NAME));
        }
    }
}

fn base_dir(xdg_var: &str, home_suffix: &str) -> Option<PathBuf> {
    std::env::var_os(xdg_var)
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME")
                .map(|home| PathBuf::from(home).join(home_suffix))
        })
}
