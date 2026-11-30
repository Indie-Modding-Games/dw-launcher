import { t } from "../i18n.js";
import { MAKER_KEYS, UNKNOWN_MAKER_KEY, UNKNOWN_VALUE } from "./constants.js";

export const gpuName = (graphics) => (graphics?.gpu?.name ? t("req.gpuName", { name: graphics.gpu.name }) : "");

export const driverText = (gpu) => (gpu?.api ? `${gpu.driver}, Vulkan ${gpu.api}` : gpu?.driver ?? "");

export const phoneGpuLine = (phone) =>
  t("phone.gpuRow", {
    gpu: phone.gpu || UNKNOWN_VALUE,
    maker: t(`phone.${MAKER_KEYS[phone.family] ?? UNKNOWN_MAKER_KEY}`),
    vulkan: phone.vulkan ?? UNKNOWN_VALUE,
  });
