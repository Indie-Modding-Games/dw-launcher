export const UPDATE_PLAN = Object.freeze({ INSTALL: "install", OFFER: "offer", WAIT: "wait" });

export const CHECK_OUTCOME = Object.freeze({ UPDATED: "updated", AVAILABLE: "available", FAILED: "failed" });

export const UPDATE_CHANNEL = Object.freeze({ STABLE: "stable", TESTING: "testing" });
export const CHANNEL_LABELS = Object.freeze({ [UPDATE_CHANNEL.STABLE]: "s.channelStable", [UPDATE_CHANNEL.TESTING]: "s.channelTesting" });

export const AUTO_UPDATE = Object.freeze({ LAUNCHER: "launcher", GAME: "game" });

export const MS_PER_SECOND = 1000;
