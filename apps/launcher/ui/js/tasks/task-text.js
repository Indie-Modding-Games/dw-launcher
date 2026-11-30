import { TASK } from "../contract/events.js";
import { formatBytes, t, textOr } from "../i18n.js";
import { STEP_SEPARATOR } from "./constants.js";

const plainText = (task) => t(`task.${task.task}`);

function stepText(task) {
  const text = t(`task.${task.task}`, { percent: Math.round(task.percent ?? 0) });
  const step = task.step ? textOr(`steps.${task.step}`, "") : "";
  return step ? `${text}${STEP_SEPARATOR}${step}` : text;
}

const downloadText = (task) => t("task.download", { done: formatBytes(task.done ?? 0), total: formatBytes(task.total ?? 0) });

const TASK_TEXT = { [TASK.DOWNLOAD]: downloadText, [TASK.EXTRACT]: stepText, [TASK.CONVERT]: stepText };

export const taskText = (task) => (task ? (TASK_TEXT[task.task] ?? plainText)(task) : "");
