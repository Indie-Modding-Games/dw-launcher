import { api } from "../api.js";
import { checkPacks } from "../packs/packs.js";
import { state } from "../state/state.js";
import { settingCall } from "../status/refresh.js";
import { checkUpdates } from "./check.js";

export async function changeChannel(channel) {
  await settingCall(() => api.setUpdateChannel(channel));
  state.update = null;
  state.updateFailure = null;
  state.packs = null;
  state.packsFailure = null;
  checkUpdates();
  checkPacks();
}
