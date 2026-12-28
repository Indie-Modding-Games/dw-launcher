// A backend that answers from memory, so the interface runs in a plain browser. The address chooses the scene:
// state=ready|first-run|update|running, theme, lang, platform, hour (0-23), addon=1 (the example add-on), space=low, version,
// gpu=old-driver|cannot|unknown|compatible (what the check says of a phone's GPU), expansions=1 (some are installed),
// interface=new|classic|other (the installed game brings the new interface), crash=ask|on|off (a crash report server; what the player
// answered), last=off (the computer went off while the game ran).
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
    last_check: null, compatibility_mode: false, low_performance_mode: false, launch_mode: "auto", graphics_step: "card",
    extra_args: "", extra_env: "", launcher_ready: null, launcher_replaceable: true,
    game: firstRun ? null : { dir: "/game", version: query.get("version") ?? "0.1.0", commit: "abc", extractor_version: 1 },
    has_previous: !firstRun, content_installed: !firstRun, content_outdated: false, content_loose: false, content_extractor_version: 1,
    disc_source: firstRun ? null : "/discs/game.cue", disc_source_exists: true, signing_ready: true, busy: false, game_running: scene === "running",
    auto_start: false, download_on_notice: false, game_available: true,
    game_interface: query.get("interface"),
    crash_reports: query.has("crash") ? query.get("crash") === "on" : null,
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
  const ADRENO = { name: "Adreno (TM) 725", driver: "Qualcomm 512.615.35", api: "1.1.128" };
  const OLDER_ADRENO = { name: "Adreno (TM) 650", driver: "Qualcomm 512.502.0", api: "1.1.128" };
  const MALI = { name: "Mali-G52 MC2", driver: "ARM 49.1.0", api: "1.3.278" };
  const refused = (gpu, fix, steps, code = "vulkan-too-old", lacks = { required: "1.2" }) => ({
    graphics: "blocked", gpu, vendor: "other", reason: "unsuitable", compat_rescues: false, meanwhile: "nothing",
    advice: [{ code, severity: "blocker", fix, params: { gpu: gpu.name, api: gpu.api.slice(0, 3), vendor: "other", ...lacks }, steps, links: [], detail: "" }],
    report: `system: android\ngpu 0: ${gpu.name}, driver ${gpu.driver.split(" ")[1]}, Vulkan ${gpu.api}`,
  });
  const PHONE_CHECKS = {
    "old-driver": refused(ADRENO, "driver", ["android-update", "android-no-update"]),
    "no-driver": refused(OLDER_ADRENO, "no-known-driver", ["android-other-device"]),
    cannot: refused(MALI, "hardware", ["android-other-device"], "missing-features", { features: "descriptorIndexing" }),
    unknown: refused(ADRENO, "unknown", ["android-update", "android-maybe-hardware"]),
    compatible: {
      graphics: "compatible", gpu: { name: "Mali-G77", driver: "ARM 38.1", api: "1.2.0" }, vendor: "other", reason: "ok", compat_rescues: false, meanwhile: "compatible", report: "system: android",
      advice: [{ code: "compatible-path", severity: "warning", fix: "driver", params: { gpu: "Mali-G77", api: "1.2", vendor: "other" }, steps: ["android-update"], links: [], detail: "" }],
    },
  };
  const phone = {
    family: "adreno", gpu: ADRENO.name, vulkan: "1.3", screen: { kind: "phone", width: 1080, height: 2400, refresh_hz: 120 },
    suggestion: { preset: "balanced", provisional: true, reason: "untested" }, mode: "auto", preset: "balanced", applied: null,
  };
  const expansion = (id, name, more) => ({
    id, name, description: "", version: "0.1.0", enabled: true, order: 0, credits: null, license: null, species: 0, missing: [], needed_by: [], includes: [], ...more,
  });
  const expansions = query.has("expansions")
    ? [expansion("places", "Places"), expansion("maps", "Maps", { order: 1, includes: ["Caves"] }), expansion("old", "Old", { enabled: false, order: null, missing: ["base_maps 2.0.0"] })]
    : [];
  let restored = !expansions.length;
  const expansionsView = () => {
    if (expansions.length) expansions[0].needed_by = [{ name: "Maps", enabled: expansions[1].enabled }];
    return { expansions, removed: !restored };
  };

  const replies = {
    status: () => status,
    last_session: () => (query.get("last") === "off" ? { code: "K7F3", kind: "pc-off", asks: query.get("crash") === "ask" } : null),
    set_crash_reports: ({ enabled }) => Object.assign(status, { crash_reports: enabled }),
    check_updates: () => update,
    sync_extras: () => new Promise((resolve) => (window.fakeExtrasDone = resolve)),
    check_packs: () => ({ available: false, download_now: false, bytes: 0, version: "0.1.0" }),
    set_language: ({ language }) => Object.assign(status, { language }),
    set_appearance: ({ appearance }) => Object.assign(status, { appearance }),
    set_game_interface: ({ interface: choice }) => Object.assign(status, { game_interface: choice }),
    addons_list: addonsList,
    addon_call: ({ method }) => (method === "context" ? { language: status.language, game: status.game } : null),
    species_list: () => ({ species: [], folder: "/data/species", report: null }),
    expansions_list: expansionsView,
    expansion_set_enabled: ({ id, enabled }) => {
      expansions.find((one) => one.id === id).enabled = enabled;
      if (!enabled && id === "places") expansions[1].enabled = false;
      return expansionsView();
    },
    expansions_restore: () => {
      restored = true;
    },
    images_overview: () => firstRun ? Promise.reject({ code: "images-no-content", detail: "" }) : ({ prepared: false, enabled: true, custom_count: 0, groups: [] }),
    list_reports: () => [],
    check_system: () => ({
      os: android ? "android" : "linux", phone: android ? phone : null,
      graphics: PHONE_CHECKS[query.get("gpu")] ?? { graphics: "hardware", gpu: { name: "Card", driver: "1", api: "1.3" }, vendor: "nvidia", compat_rescues: false },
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
