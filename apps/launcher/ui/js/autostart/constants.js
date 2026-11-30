import { AUTOSTART_STEP } from "../contract/events.js";

export const STEPS = [AUTOSTART_STEP.SEARCH, AUTOSTART_STEP.DOWNLOAD, AUTOSTART_STEP.ENTER];

export const STATUS = Object.freeze({
  [AUTOSTART_STEP.SEARCH]: "phone.autoSearch",
  [AUTOSTART_STEP.DOWNLOAD]: "phone.autoDownload",
  [AUTOSTART_STEP.ENTER]: "phone.autoEnter",
});

export const STEP_LABEL = Object.freeze({
  [AUTOSTART_STEP.SEARCH]: "phone.autoStepSearch",
  [AUTOSTART_STEP.DOWNLOAD]: "phone.autoStepDownload",
  [AUTOSTART_STEP.ENTER]: "phone.autoStepEnter",
});

export const ENTERED = "entered";

export const ART_SIZE = 84;

export const INDETERMINATE = "is-indeterminate";
