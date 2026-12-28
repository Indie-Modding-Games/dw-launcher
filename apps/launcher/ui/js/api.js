const tauri = window.__TAURI__;

const call = (command, args) => tauri.core.invoke(command, args);

export const api = {
  status: () => call("status"),
  background: () => call("background"),
  checkUpdates: (record = true) => call("check_updates", { recordResult: record }),
  installDisc: (path) => call("install_disc", { path }),
  reextract: (path = null) => call("reextract", { path }),
  installDocuments: (uris) => call("install_documents", { uris }),
  convertContent: () => call("convert_content"),
  updateGame: () => call("update_game"),
  rollbackGame: () => call("rollback_game"),
  cancel: () => call("cancel"),
  lastSession: () => call("last_session"),
  setCrashReports: (enabled) => call("set_crash_reports", { enabled }),
  play: (game = null) => call("play", { game }),
  setLanguage: (language) => call("set_language", { language }),
  setAppearance: (appearance) => call("set_appearance", { appearance }),
  setWallpaperFile: (path) => call("set_wallpaper_file", { path }),
  removeWallpaper: () => call("remove_wallpaper"),
  wallpaperImage: () => call("wallpaper_image"),
  setCheckUpdates: (enabled) => call("set_check_updates", { enabled }),
  setDataFolder: (path) => call("set_data_folder", { path }),
  openLogs: () => call("open_logs"),
  installLauncherUpdate: () => call("install_launcher_update"),
  restartLauncher: () => call("restart_launcher"),
  setAutoUpdate: (what, enabled) => call("set_auto_update", { what, enabled }),
  setGraphicsSwitch: (what, enabled) => call("set_graphics_switch", { switch: what, enabled }),
  setLaunchOptions: (mode, args, env) => call("set_launch_options", { mode, args, env }),
  resetGraphicsStep: () => call("reset_graphics_step"),
  checkSystem: (again = false) => call("check_system", { again }),
  openDriverPage: (page) => call("open_driver_page", { page }),
  syncExtras: (asked) => call("sync_extras", { asked }),
  checkPacks: () => call("check_packs"),
  updatePacks: () => call("update_packs"),
  rollbackPacks: () => call("rollback_packs"),
  setGameInterface: (choice) => call("set_game_interface", { interface: choice }),
  setGraphicsMode: (mode) => call("set_graphics_mode", { mode }),
  setAutoStart: (enabled) => call("set_auto_start", { enabled }),
  setDownloadOnNotice: (enabled) => call("set_download_on_notice", { enabled }),
  autoStart: () => call("auto_start"),
  autoStartCancel: () => call("auto_start_cancel"),
  listReports: () => call("list_reports"),
  shareReport: (name, title) => call("share_report", { name, title }),
  shareLogs: (title) => call("share_logs", { title }),
  addonsList: () => call("addons_list"),
  addonInspect: (path) => call("addon_inspect", { path }),
  addonInstall: (ticket, accept) => call("addon_install", { ticket, accept }),
  addonSetEnabled: (id, enabled) => call("addon_set_enabled", { id, enabled }),
  addonUninstall: (id) => call("addon_uninstall", { id }),
  addonsSafeMode: (on) => call("addons_safe_mode", { on }),
  addonsDismissCrash: () => call("addons_dismiss_crash"),
  addonCall: (addon, method, params) => call("addon_call", { addon, method, params }),
  imagesOverview: () => call("images_overview"),
  imagesPrepare: () => call("images_prepare"),
  imagesInspect: (path) => call("images_inspect", { path }),
  imagesApply: (path) => call("images_apply", { path }),
  imagesAssign: (target, path) => call("images_assign", { target, path }),
  imagesReset: (target) => call("images_reset", { target }),
  imagesThumbnail: (target, custom) => call("images_thumbnail", { target, custom }),
  imagesSetEnabled: (enabled) => call("images_set_enabled", { enabled }),
  imagesRemoveAll: () => call("images_remove_all"),
  imagesExport: (folder) => call("images_export", { folder }),
  speciesList: (language) => call("species_list", { language }),
  speciesInstall: (path, language) => call("species_install", { path, language }),
  speciesSetEnabled: (id, enabled, language) => call("species_set_enabled", { id, enabled, language }),
  speciesMove: (id, step, language) => call("species_move", { id, step, language }),
  speciesRemove: (id, language) => call("species_remove", { id, language }),
  expansionsList: (language) => call("expansions_list", { language }),
  expansionInstall: (path, language) => call("expansion_install", { path, language }),
  expansionSetEnabled: (id, enabled, language) => call("expansion_set_enabled", { id, enabled, language }),
  expansionMove: (id, step, language) => call("expansion_move", { id, step, language }),
  expansionRemove: (id, language) => call("expansion_remove", { id, language }),
  expansionsRestore: () => call("expansions_restore"),
};

export function openUrl(url) {
  return tauri.opener.openUrl(url);
}

export function listen(event, handler) {
  return tauri.event.listen(event, (e) => handler(e.payload));
}

const ANY_FILE = ["*"];
const ADDON_EXTENSIONS = ["zip", "json"];

const pickedPath = (picked) => (typeof picked === "string" ? picked : picked?.path ?? null);

async function pickOne(title, filters) {
  return pickedPath(await tauri.dialog.open({ title, multiple: false, directory: false, filters }));
}

export const pickFile = (title, filterName, extensions) => pickOne(title, [{ name: filterName, extensions }]);

export const pickDisc = (title, filterName, extensions, allName) =>
  pickOne(title, [{ name: filterName, extensions }, { name: allName, extensions: ANY_FILE }]);

export const pickAddonFile = (title, filterName) => pickFile(title, filterName, ADDON_EXTENSIONS);

export async function pickDocuments(title) {
  // No type filter: Android knows no type for CUE or BIN.
  const picked = await tauri.dialog.open({ title, multiple: true, directory: false });
  const list = Array.isArray(picked) ? picked : picked ? [picked] : [];
  return list.map(pickedPath).filter(Boolean);
}

export async function pickFolder(title) {
  const picked = await tauri.dialog.open({ title, multiple: false, directory: true });
  return typeof picked === "string" ? picked : null;
}

export function onDragDrop(handler) {
  return tauri.webview.getCurrentWebview().onDragDropEvent((e) => handler(e.payload));
}
