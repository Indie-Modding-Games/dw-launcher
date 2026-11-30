import { TASK } from "./contract/events.js";

const MIN_VISIBLE_PERCENT = 2;
const FULL_PERCENT = 100;

export const isTransfer = (task) => task?.task === TASK.DOWNLOAD && task.total > 0;

export const transferPercent = (task) => (FULL_PERCENT * (task.done ?? 0)) / task.total;

export const visiblePercent = (percent) => Math.max(MIN_VISIBLE_PERCENT, Math.min(FULL_PERCENT, percent));

export const progressValue = (percent) => String(Math.round(percent));
