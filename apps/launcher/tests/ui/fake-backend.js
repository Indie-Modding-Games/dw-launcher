// A backend that answers from memory, so the interface runs in a plain browser. The address chooses the scene:
// state=ready|first-run|update|running, theme, lang, platform, hour (0-23), addon=1 (the example add-on), space=low, version.
(() => {
  const query = new URLSearchParams(location.search);
  const scene = query.get("state") ?? "ready";
  const firstRun = scene === "first-run";
  const android = query.get("platform") === "android";
  const hour = query.get("hour");
  if (hour !== null) Date.prototype.getHours = () => Number(window.fakeHour ?? hour);

  const status = {
    language: query.get("lang") ?? "en",
    appearance: { theme: query.get("theme") ?? "island", accent: "", wallpaper: "", dim: 0, blur: 0 },
    launcher_version: "0.1.0",
    platform: android ? "android" : "linux",
    capabilities: {
      drag_drop_disc: !android, disc_from_documents: android, launcher_self_replace: !android, game_package_update: true, team_packs: android,
      desktop_requirements: !android, data_folder_change: !android, open_logs_folder: !android, custom_images: !android,
    },
    data_folder: "/data", own_data_folder: false, check_updates: true, auto_update_launcher: false, auto_update_game: false,
    update_channel: "stable", last_check: null, compatibility_mode: false, low_performance_mode: false, launch_mode: "auto", graphics_step: "card",
    extra_args: "", extra_env: "", launcher_ready: null, launcher_replaceable: true,
    game: firstRun ? null : { dir: "/game", version: query.get("version") ?? "0.1.0", commit: "abc", extractor_version: 1 },
    has_previous: !firstRun, content_installed: !firstRun, content_outdated: false, content_loose: false, content_extractor_version: 1,
    disc_source: firstRun ? null : "/discs/game.cue", disc_source_exists: true, signing_ready: true, busy: false, game_running: scene === "running",
    auto_start: false, download_on_notice: false, game_available: true,
    formats: { images: ["cue", "bin"], archives: ["zip"], unsupported: ["ecm"] },
    links: [{ kind: "repo", url: "https://example.com/repo" }],
    games: [{ id: "base", state: firstRun ? "needs-disc" : "available" }, { id: "cards", state: "needs-disc" }, { id: "dungeons", state: "soon" }, { id: "continent", state: "soon" }],
  };
  const newer = scene === "update";
  const update = {
    game_update: newer, game_version: newer ? "0.2.0" : "0.1.0", game_plan: newer ? "offer" : null, download_bytes: 1024, launcher_update: null, launcher_plan: null,
    notes: "## New\n- **First** change.\n- Second change.\n- Third change.\n- Fourth change.\n### Fixes\n- A fix.", release_name: newer ? "0.2.0" : "0.1.0", published_at: "2026-01-02T10:00:00Z",
  };
  const EXAMPLE = "example-notes";
  const addonFolder = `${location.origin}/addons/${EXAMPLE}/`;
  async function addonsList() {
    const addons = [];
    if (query.get("addon")) {
      const file = await (await fetch(`${addonFolder}addon.json`)).json();
      const manifest = { ...file, permissions: { storage: true, notify: true, hosts: [] } };
      addons.push({ id: manifest.id, manifest, enabled: true, active: true, problem: null, ungranted: [], base_url: addonFolder });
    }
    return { addons, safe_mode: false, crashed_last_time: false };
  }
  const gib = 1024 ** 3;
  const replies = {
    status: () => status,
    check_updates: () => update,
    set_language: ({ language }) => Object.assign(status, { language }),
    set_appearance: ({ appearance }) => Object.assign(status, { appearance }),
    addons_list: addonsList,
    addon_call: ({ method }) => (method === "context" ? { language: status.language, game: status.game } : null),
    species_list: () => ({ species: [], folder: "/data/species", report: null }),
    expansions_list: () => ({ expansions: [], folder: "/data/expansions" }),
    images_overview: () => firstRun ? Promise.reject({ code: "images-no-content", detail: "" }) : ({ prepared: false, enabled: true, custom_count: 0, groups: [] }),
    list_reports: () => [],
    check_system: () => ({
      os: "linux", graphics: { graphics: "hardware", gpu: { name: "Card", driver: "1", api: "1.3" }, vendor: "nvidia", compat_rescues: false },
      space: { folder: "/data", free: gib, install_needed: 1, install_ok: true, play_needed: 1, play_ok: query.get("space") !== "low" },
    }),
  };

  const handlers = new Map();
  let drop = null;
  window.fakeCalls = [];
  window.fakeEmit = (name, payload) => handlers.get(name)?.({ payload });
  window.fakeDrop = (payload) => drop?.({ payload });
  window.__TAURI__ = {
    core: {
      invoke: async (command, args) => {
        window.fakeCalls.push(command);
        return structuredClone((await replies[command]?.(args)) ?? null);
      },
    },
    event: { listen: async (name, handler) => handlers.set(name, handler) },
    dialog: { open: async () => null },
    webview: { getCurrentWebview: () => ({ onDragDropEvent: async (handler) => (drop = handler) }) },
  };
})();
