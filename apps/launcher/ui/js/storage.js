const ON = "1";
const OFF = "0";

export function readFlag(key) {
  try {
    return localStorage.getItem(key) === ON;
  } catch {
    return false;
  }
}

export function writeFlag(key, on) {
  try {
    localStorage.setItem(key, on ? ON : OFF);
  } catch {
    // Without storage the flag is simply not kept.
  }
}
