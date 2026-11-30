import { can } from "./capabilities.js";

const ANDROID_AGENT = /Android/i;

export { can };

export const isAndroid = () => ANDROID_AGENT.test(navigator.userAgent);

export const byCapability = (capability, { on, off }) => () => (can(capability) ? on : off);

export const byDevice = ({ android, other }) => () => (isAndroid() ? android : other);

export const ifCan = (capability, build) => (can(capability) ? build() : null);
