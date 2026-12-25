import { el } from "../dom.js";
import { t } from "../i18n.js";
import { isAndroid } from "../platform/platform.js";
import { driverText } from "./gpu-text.js";

const TITLES = { driver: "phone.gpuOldDriver", hardware: "phone.gpuCannot" };
const WHYS = { driver: "phone.gpuWhyDriver", hardware: "phone.gpuWhyHardware", "no-known-driver": "phone.gpuWhyNoDriver" };
const WITHOUT_VULKAN = new Set(["no-loader", "no-gpu", "hardware-no-vulkan"]);
const NOT_THE_DRIVER = new Set(["compatible-path", "device-lost", "out-of-memory", "low-vram"]);

export const checkingText = () => t(isAndroid() ? "phone.reqChecking" : "req.checking");

export const rescueText = () => t(isAndroid() ? "phone.gpuRescue" : "req.vulkan12Rescue");

export const PHONE_CARD = "GPU";

export const phoneTitle = (graphics) => t(TITLES[graphics?.advice?.[0]?.fix] ?? "phone.gpuUnusable");

// null: the reason's own text is as true on a phone as on a computer.
export const phoneWhat = ({ code }) => (WITHOUT_VULKAN.has(code) ? t("phone.gpuNoVulkan") : null);

export const phoneWhy = ({ code, fix }) => (NOT_THE_DRIVER.has(code) ? null : t(WHYS[fix] ?? "phone.gpuWhyUnknown"));

export const phoneDriverLine = (gpu) => (gpu?.driver ? el("p", { class: "muted small", text: t("phone.gpuDriver", { driver: driverText(gpu) }) }) : null);
