/// The picked file, or a file its CUE sheet names, is not there.
pub const MISSING_FILE: &str = "missing-file";
/// A disc format dwx does not read (ECM, PBP, RAR, CHD...).
pub const UNSUPPORTED_FORMAT: &str = "unsupported-format";
/// An archive that holds no disc image dwx reads.
pub const NO_IMAGE_IN_ARCHIVE: &str = "no-image-in-archive";
/// dwx cannot read it as a disc image.
pub const CANNOT_READ: &str = "cannot-read";
/// A disc image, but not of the game.
pub const NOT_THE_GAME: &str = "not-the-game";
/// The game, but another region's release.
pub const OTHER_REGION: &str = "other-region";
/// dwx extract failed, or its packs could not be moved into place.
pub const EXTRACT_FAILED: &str = "extract-failed";
/// The loose base pack of an older install could not be cooked into base.pak (it stays loose).
pub const CONVERT_FAILED: &str = "convert-failed";
/// No game is installed yet and none could be downloaded.
pub const NO_GAME: &str = "no-game";
/// The release server could not be reached.
pub const NETWORK: &str = "network";
/// The release server refused us: the beta key this launcher sends is missing or no longer
/// accepted (an old launcher after the key changed: a new one has the new key).
pub const AUTH: &str = "auth";
/// No release has a game package for this computer.
pub const NO_RELEASE: &str = "no-release";
/// A release file is not what its manifest says.
pub const BAD_CHECKSUM: &str = "bad-checksum";
/// A release file is not signed by the team's key.
pub const BAD_SIGNATURE: &str = "bad-signature";
/// This build has no public key to check updates with.
pub const NO_SIGNING_KEY: &str = "no-signing-key";
/// A manifest that cannot be read.
pub const BAD_MANIFEST: &str = "bad-manifest";
/// A file or folder could not be read or written.
pub const IO: &str = "io";
/// The system keyring cannot be used.
pub const KEYRING: &str = "keyring";
/// Another task is running.
pub const BUSY: &str = "busy";
/// Refused while the game runs (updates and restarts never interrupt it).
pub const GAME_RUNNING: &str = "game-running";
/// The player stopped the task.
pub const CANCELLED: &str = "cancelled";
/// The disc the content was read from is no longer where it was.
pub const DISC_MOVED: &str = "disc-moved";
/// This computer's launcher cannot do it (Android: the game is another app, no disc tools here).
pub const UNSUPPORTED: &str = "unsupported";
/// Android: no release carries the team's packs for this phone (`android-aarch64` in game-manifest.json).
pub const NO_ANDROID_PACK: &str = "no-android-pack";
/// The game did not start, or stopped with an error.
pub const GAME_FAILED: &str = "game-failed";
/// Android: the APK has no game yet (apps/docs/architecture/android.md).
pub const GAME_UNAVAILABLE: &str = "game-unavailable";
/// The release of the player's channel is not newer than the installed game (never a downgrade).
pub const UP_TO_DATE: &str = "up-to-date";
/// There is no previous version to go back to.
pub const NO_PREVIOUS: &str = "no-previous";
/// An add-on whose addon.json is wrong; the detail is "<field>:<reason>" (addons/manifest.rs).
pub const ADDON_INVALID: &str = "addon-invalid";
/// An add-on written for an API version this launcher does not have; the detail is that version.
pub const ADDON_API: &str = "addon-api";
/// An add-on package with a path that leaves its folder, a link or a file type it may not have.
pub const ADDON_UNSAFE: &str = "addon-unsafe";
/// An add-on package bigger than the launcher accepts.
pub const ADDON_TOO_BIG: &str = "addon-too-big";
/// No add-on with that id is installed (or it is off).
pub const ADDON_NOT_FOUND: &str = "addon-not-found";
/// An add-on asked for something it may not do: an unknown call or one it has no permission for.
pub const ADDON_DENIED: &str = "addon-denied";
/// An add-on's own storage is full.
pub const ADDON_STORAGE_FULL: &str = "addon-storage-full";
/// An add-on asked for an address whose host it did not declare.
pub const ADDON_HOST: &str = "addon-host";
/// Not enough free space in the data folder; the detail is the folder (system_check/).
pub const NO_SPACE: &str = "no-space";
/// Android: there is no bug report to share (the game writes them with F12 or Select + Start).
pub const NO_REPORTS: &str = "no-reports";
/// Android: the logs folder has no file to share.
pub const NO_LOGS: &str = "no-logs";
/// The player's images need the game and its content installed first.
pub const IMAGES_NO_CONTENT: &str = "images-no-content";
/// dwx export-images failed; the detail is what it said.
pub const IMAGES_EXPORT_FAILED: &str = "images-export-failed";
/// The originals are not exported yet (the Images section exports them first).
pub const IMAGES_NOT_READY: &str = "images-not-ready";
/// What was picked to load images from is no folder and no .zip.
pub const IMAGES_NOT_A_SOURCE: &str = "images-not-a-source";
/// An image file larger than the launcher reads.
pub const IMAGES_TOO_BIG: &str = "images-too-big";
/// No image of the game has this name.
pub const IMAGES_UNKNOWN: &str = "images-unknown";
/// A species package that breaks the species folder format; the detail is "<what>:<reason>"
/// (species/package.rs).
pub const SPECIES_INVALID: &str = "species-invalid";
/// A species package with a path that leaves its folder, a link or a file type it may not have.
pub const SPECIES_UNSAFE: &str = "species-unsafe";
/// A species package bigger than the game loads.
pub const SPECIES_TOO_BIG: &str = "species-too-big";
/// A texture in a species package's model.glb is larger than the game takes; the detail is its
/// size, "<width>x<height>".
pub const SPECIES_TEXTURE_TOO_BIG: &str = "species-texture-too-big";
/// No species with that id is installed.
pub const SPECIES_NOT_FOUND: &str = "species-not-found";
/// The game's load report lists the species as essential: the base game needs it.
pub const SPECIES_ESSENTIAL: &str = "species-essential";
/// An expansion package that is no content pack of the mods layer; the detail is "<what>:<reason>"
/// (expansions/zip_import.rs).
pub const EXPANSION_INVALID: &str = "expansion-invalid";
/// An expansion package with a path that leaves its folder, a link or a file type it may not have.
pub const EXPANSION_UNSAFE: &str = "expansion-unsafe";
/// An expansion package bigger than the launcher installs.
pub const EXPANSION_TOO_BIG: &str = "expansion-too-big";
/// No expansion with that id is installed.
pub const EXPANSION_NOT_FOUND: &str = "expansion-not-found";
/// The picked wallpaper is no PNG, JPEG or WebP image.
pub const WALLPAPER_UNREADABLE: &str = "wallpaper-unreadable";
/// The card expansion was asked to start without the card game's pack (games.rs).
pub const NEEDS_CARD_DISC: &str = "needs-card-disc";
/// The installed game has no --mode switch yet, so it cannot start the card expansion.
pub const MODE_UNSUPPORTED: &str = "mode-unsupported";
