export const SLOT_NAMES = ["sidebar", "tabs", "news", "settings", "addons"];

const ADDON_ITEM_PREFIX = "addon:";

export const addonItemId = (addon) => `${ADDON_ITEM_PREFIX}${addon}`;

export const isAddonItem = (id) => id.startsWith(ADDON_ITEM_PREFIX);

const items = new Map(SLOT_NAMES.map((name) => [name, []]));
const mounts = new Map();

export function register(slot, item) {
  const list = items.get(slot);
  if (!list) throw new Error(`unknown slot ${slot}`);
  const at = list.findIndex((existing) => existing.id === item.id);
  if (at >= 0) list.splice(at, 1);
  list.push({ order: 100, ...item });
  list.sort((a, b) => a.order - b.order);
}

export function unregister(slot, id) {
  const list = items.get(slot);
  if (!list) return;
  const at = list.findIndex((existing) => existing.id === id);
  if (at >= 0) list.splice(at, 1);
}

export function itemsOf(slot) {
  return [...(items.get(slot) ?? [])];
}

export function mount(slot, renderer) {
  mounts.set(slot, renderer);
}

export function render(slot, context) {
  const renderer = mounts.get(slot);
  if (renderer) renderer(itemsOf(slot), context);
}

export function renderAll(context) {
  for (const slot of SLOT_NAMES) render(slot, context);
}
