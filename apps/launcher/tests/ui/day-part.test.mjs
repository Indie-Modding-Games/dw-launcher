import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { runInNewContext } from "node:vm";

const SOURCE = readFileSync(new URL("../../ui/js/appearance-boot.js", import.meta.url), "utf8");

function start(hour, saved = null, key = "dwe.look") {
  const clock = { hour };
  const attributes = new Map();
  const listeners = new Map();
  const store = new Map(saved ? [[key, JSON.stringify(saved)]] : []);
  const window = {};
  const every = [];
  runInNewContext(SOURCE, {
    window,
    document: {
      documentElement: {
        setAttribute: (name, value) => attributes.set(name, value),
        getAttribute: (name) => attributes.get(name) ?? null,
        removeAttribute: (name) => attributes.delete(name),
        style: { setProperty() {}, removeProperty() {} },
      },
      write() {},
      addEventListener: (name, handler) => listeners.set(name, handler),
    },
    localStorage: { getItem: (key) => store.get(key) ?? null, setItem: (key, value) => store.set(key, value), removeItem: (key) => store.delete(key) },
    matchMedia: () => ({ matches: false, addEventListener() {} }),
    setInterval: (work) => every.push(work),
    Date: class { getHours() { return clock.hour; } },
  });
  return { clock, attributes, listeners, tick: () => every.forEach((work) => work()), look: window.dweAppearance };
}

test("each hour has its picture", () => {
  const { look } = start(0);
  const parts = Array.from({ length: 24 }, (_, hour) => look.dayPart(hour));
  const expected = [
    ...Array(5).fill("night"), ...Array(3).fill("dawn"), ...Array(9).fill("day"), ...Array(3).fill("sunset"), ...Array(4).fill("night"),
  ];
  assert.deepEqual(parts, expected);
});

test("the picture is set before the first paint and follows the clock while the launcher is open", () => {
  const { clock, attributes, listeners, tick } = start(7);
  assert.equal(attributes.get("data-day-part"), "dawn");
  clock.hour = 8;
  tick();
  assert.equal(attributes.get("data-day-part"), "day");
  clock.hour = 20;
  listeners.get("visibilitychange")();
  assert.equal(attributes.get("data-day-part"), "night");
});

test("Island is what nobody chose and a chosen theme stays", () => {
  assert.equal(start(12).attributes.get("data-theme"), "island");
  assert.equal(start(12, { theme: "light" }).attributes.get("data-theme"), "light");
  assert.equal(start(12, { theme: "system" }).attributes.get("data-theme"), "dark");
});

test("the first start after an update shows Island at once, unless a look had been chosen", () => {
  const before = { accent: "", wallpaper: "", dim: 0, blur: 0 };
  const theme = (saved) => start(12, saved, "dwe.appearance").attributes.get("data-theme");
  assert.equal(theme({ theme: "system", ...before }), "island");
  assert.equal(theme({ theme: "light", ...before }), "light");
  assert.equal(theme({ theme: "system", ...before, accent: "rose" }), "dark");
});
