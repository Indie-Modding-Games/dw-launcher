import { TASK, TASK_STEP } from "../contract/events.js";

export const STOPPABLE_TASKS = new Set([TASK.DOWNLOAD, TASK.EXTRACT, TASK.CONVERT, TASK.IDENTIFY, TASK.UNPACK]);

export const PACKS_TASKS = new Set([TASK.DOWNLOAD, TASK.VERIFY, TASK.INSTALL]);

export const starting = () => ({ task: TASK.IDENTIFY });

export const converting = () => ({ task: TASK.CONVERT, percent: 0, step: TASK_STEP.COOK });

export const DISC_EXTENSIONS = ["cue", "bin", "iso", "zip", "7z"];

export const STEP_SEPARATOR = " · ";
