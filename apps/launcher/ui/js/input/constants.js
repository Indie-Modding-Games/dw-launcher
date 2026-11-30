export const INPUT_MODE = Object.freeze({ TOUCH: "touch", POINTER: "pointer", PAD: "pad" });

export const TOUCH_POINTERS = new Set(["touch", "pen"]);

export const FOCUSABLE = [
  "button:not(:disabled)", "a[href]", "input:not(:disabled):not([type=hidden])", "select:not(:disabled)", "summary",
  '[tabindex]:not([tabindex="-1"]):not([role="tabpanel"])', '[role="tab"]', '[role="menuitem"]:not(:disabled)',
].join(",");

export const TYPING_FIELDS = "input:not([type=checkbox]):not([type=radio]), textarea, select";

export const OWN_ARROW_KEYS = '[role="menu"], [role="tablist"], #rail';

export const POPUP_SCOPE = ".menu, .popover";

export const HIDDEN_NODES = "[hidden], [aria-hidden='true'], .sr-only";

export const SCROLLABLE_OVERFLOW = /(auto|scroll)/;

export const DIRECTION = Object.freeze({ UP: "up", DOWN: "down", LEFT: "left", RIGHT: "right" });

export const ARROW_KEYS = Object.freeze({ ArrowUp: DIRECTION.UP, ArrowDown: DIRECTION.DOWN, ArrowLeft: DIRECTION.LEFT, ArrowRight: DIRECTION.RIGHT });

export const HORIZONTAL = new Set([DIRECTION.LEFT, DIRECTION.RIGHT]);

export const VERTICAL = new Set([DIRECTION.UP, DIRECTION.DOWN]);

export const FORWARD_EDGE_PX = 2;

export const LATERAL_WEIGHT = 3;

export const SCROLL_STEP_PX = 140;

export const OVERFLOW_SLACK_PX = 1;

export const DEAD_ZONE = 0.55;

export const FIRST_REPEAT_MS = 380;

export const REPEAT_MS = 130;

export const BUTTON = Object.freeze({ a: 0, b: 1, x: 2, y: 3, lb: 4, rb: 5, up: 12, down: 13, left: 14, right: 15 });

export const HOLD_LABEL_MS = 500;

export const TIP_VISIBLE_MS = 2200;

export const TIP_TARGET = "[data-tip]";

export const TIP_OPEN = "tip-open";

export const PAD_HINTS = [["A", "pad.select"], ["B", "pad.back"], ["LB RB", "pad.section"], ["Y", "pad.configure"], ["X", "pad.news"]];
