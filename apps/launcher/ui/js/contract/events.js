export const EVENT = Object.freeze({
  TASK: "task",
  AUTOSTART: "autostart",
  EXTRAS: "extras",
  GAME_EXITED: "game-exited",
});

export const TASK = Object.freeze({
  UNPACK: "unpack",
  IDENTIFY: "identify",
  EXTRACT: "extract",
  CONVERT: "convert",
  DOWNLOAD: "download",
  VERIFY: "verify",
  INSTALL: "install",
  LAUNCHER: "launcher",
});

export const TASK_STEP = Object.freeze({
  READ: "read",
  TRANSFER: "transfer",
  COOK: "cook",
});

export const AUTOSTART_STEP = Object.freeze({
  SEARCH: "search",
  DOWNLOAD: "download",
  ENTER: "enter",
});
