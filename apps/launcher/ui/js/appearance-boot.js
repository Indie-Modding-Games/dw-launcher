// The launcher's themes, accents and built-in wallpapers, and the saved look applied before the first paint
// (apps/docs/modules/apps/launcher.md, Appearance). A new theme is css/themes/<id>.css plus one line in THEMES.
(() => {
  const SYSTEM = "system";
  const CUSTOM = "custom";
  const CONTRAST = "contrast";
  const THEMES = [
    { id: "island", scheme: "dark" },
    { id: SYSTEM, scheme: null },
    { id: "dark", scheme: "dark" },
    { id: "light", scheme: "light" },
    { id: "midnight", scheme: "dark" },
    { id: "forest", scheme: "dark" },
    { id: "ember", scheme: "dark" },
    { id: "sakura", scheme: "light" },
    { id: "high-contrast", scheme: CONTRAST },
  ];
  const ACCENTS = ["teal", "blue", "violet", "rose", "amber", "green"];
  const WALLPAPERS = ["aurora", "dunes", "grid", "dusk"];
  const DEFAULTS = Object.freeze({ theme: "island", accent: "", wallpaper: "", dim: 0, blur: 0 });
  // The island's four pictures and the hour each one starts at; before the first one it is still night.
  const DAY_PARTS = [["night", 20], ["sunset", 17], ["day", 8], ["dawn", 5], ["night", 0]];
  const CLOCK_MS = 60_000;
  const CHOICE_KEY = "dwe.look";
  // Launchers before Island also kept here the default nobody had chosen, which was System.
  const OLD_CHOICE_KEY = "dwe.appearance";
  const IMAGE_KEY = "dwe.wallpaper";

  const root = document.documentElement;
  const prefersLight = matchMedia("(prefers-color-scheme: light)");
  let current = DEFAULTS;
  let image = null;

  // Written by the parser, so the first paint waits for them like any other stylesheet.
  for (const { id } of THEMES) if (id !== SYSTEM) document.write(`<link rel="stylesheet" href="css/themes/${id}.css" />`);

  const read = (key) => {
    try {
      return localStorage.getItem(key);
    } catch {
      return null;
    }
  };
  const write = (key, value) => {
    try {
      if (value == null) localStorage.removeItem(key);
      else localStorage.setItem(key, value);
    } catch {
      // Without storage the next start paints the default look until the settings arrive.
    }
  };
  const setData = (name, value) => (value ? root.setAttribute(`data-${name}`, value) : root.removeAttribute(`data-${name}`));
  const clamp = (value, max) => Math.min(max, Math.max(0, Number(value) || 0));

  function resolve(id) {
    const chosen = THEMES.find((theme) => theme.id === id && theme.scheme);
    return chosen ?? THEMES.find((theme) => theme.id === (prefersLight.matches ? "light" : "dark"));
  }

  function shownWallpaper(id) {
    if (WALLPAPERS.includes(id)) return id;
    return id === CUSTOM && image ? CUSTOM : null;
  }

  function apply(choice) {
    current = { ...DEFAULTS, ...choice };
    const theme = resolve(current.theme);
    setData("theme", theme.id);
    setData("scheme", theme.scheme);
    setData("accent", theme.scheme !== CONTRAST && ACCENTS.includes(current.accent) ? current.accent : null);
    setData("wallpaper", shownWallpaper(current.wallpaper));
    root.style.setProperty("--wallpaper-dim", String(clamp(current.dim, 100) / 100));
    root.style.setProperty("--wallpaper-blur", `${clamp(current.blur, 40)}px`);
    write(CHOICE_KEY, JSON.stringify(current));
  }

  function showImage(url) {
    image = url;
    if (url) root.style.setProperty("--wallpaper-image", `url("${url}")`);
    else root.style.removeProperty("--wallpaper-image");
    apply(current);
  }

  const isOldDefault = ({ theme, accent, wallpaper, dim, blur }) => theme === SYSTEM && !(accent || wallpaper || dim || blur);

  function saved() {
    try {
      const look = JSON.parse(read(CHOICE_KEY));
      if (look) return look;
      const old = JSON.parse(read(OLD_CHOICE_KEY));
      return old && !isOldDefault(old) ? old : DEFAULTS;
    } catch {
      return DEFAULTS;
    }
  }

  const dayPart = (hour) => DAY_PARTS.find(([, start]) => hour >= start)[0];

  // While hidden the timers may sleep, so the clock is read again when the window comes back.
  function showHour() {
    const part = dayPart(new Date().getHours());
    if (root.getAttribute("data-day-part") !== part) setData("day-part", part);
  }

  showHour();
  setInterval(showHour, CLOCK_MS);
  document.addEventListener("visibilitychange", showHour);

  current = saved();
  showImage(read(IMAGE_KEY));
  prefersLight.addEventListener("change", () => apply(current));

  window.dweAppearance = Object.freeze({
    SYSTEM,
    CUSTOM,
    CONTRAST,
    THEMES,
    ACCENTS,
    WALLPAPERS,
    DEFAULTS,
    dayPart,
    apply,
    showImage,
    rememberImage: (url) => write(IMAGE_KEY, url),
    current: () => current,
    scheme: () => resolve(current.theme).scheme,
    hasImage: () => image != null,
  });
})();
