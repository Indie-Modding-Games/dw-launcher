export const $ = (id) => document.getElementById(id);

export const cssId = (id) => id.replace(/[^A-Za-z0-9_-]/g, "-");

export const topDialog = () => [...document.querySelectorAll("dialog[open]")].at(-1) ?? null;

const present = (child) => child != null && child !== false;

function setProp(node, key, value) {
  if (key === "class") node.className = value;
  else if (key === "text") node.textContent = value;
  else if (key.startsWith("on")) {
    if (value) node.addEventListener(key.slice(2), value);
  } else if (value === true) node.setAttribute(key, "");
  else if (present(value)) node.setAttribute(key, value);
}

export function el(tag, props = {}, ...children) {
  const node = document.createElement(tag);
  for (const [key, value] of Object.entries(props)) setProp(node, key, value);
  node.append(...children.filter(present));
  return node;
}

export function add(parent, ...children) {
  parent.append(...children.filter(present));
  return parent;
}

export const iconMarkup = (paths, size, { hidden = false } = {}) =>
  `<svg viewBox="0 0 24 24" width="${size}" height="${size}" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"${hidden ? ' aria-hidden="true"' : ""} focusable="false">${paths}</svg>`;

export function icon(paths, size = 20) {
  const span = el("span", { class: "icon", "aria-hidden": "true" });
  span.insertAdjacentHTML("afterbegin", iconMarkup(paths, size));
  return span;
}

export function announce(text) {
  $("live").textContent = text;
}

export function reconcile(container, keys, make) {
  const existing = new Map([...container.children].map((child) => [child.dataset.key, child]));
  for (const [key, node] of existing) if (!keys.includes(key)) node.remove();
  const nodes = new Map();
  let previous = null;
  for (const key of keys) {
    let node = existing.get(key);
    if (!node) {
      node = make(key);
      node.dataset.key = key;
    }
    const wanted = previous ? previous.nextSibling : container.firstChild;
    if (node !== wanted) container.insertBefore(node, wanted);
    nodes.set(key, node);
    previous = node;
  }
  return nodes;
}

// A modal dialog lives in the browser's top layer, above any z-index. When popovers exist the
// toast region is one, re-shown on every toast so it stacks above a dialog opened before it.
function raise(region) {
  if (typeof region.showPopover !== "function") return;
  if (!region.hasAttribute("popover")) region.setAttribute("popover", "manual");
  try {
    if (region.matches(":popover-open")) region.hidePopover();
    region.showPopover();
  } catch {
    // Not supported here: the region stays a plain fixed element.
  }
}

export function toast({ title = "", text, kind = "info" }) {
  const region = $("toasts");
  if (!region) return;
  const node = el(
    "div",
    { class: `toast is-${kind}`, role: kind === "warning" ? "alert" : "status" },
    title ? el("strong", { class: "toast-title", text: title }) : null,
    el("span", { class: "toast-text", text }),
  );
  region.append(node);
  while (region.children.length > 4) region.firstElementChild.remove();
  raise(region);
  setTimeout(() => {
    node.classList.add("is-leaving");
    setTimeout(() => node.remove(), 220);
  }, 5000);
}

export function ask({ title, body, ok, cancel, danger = false }) {
  const dialog = $("askDialog");
  $("askTitle").textContent = title;
  $("askBody").replaceChildren(body);
  const okButton = $("askOk");
  const cancelButton = $("askCancel");
  okButton.textContent = ok;
  cancelButton.textContent = cancel;
  okButton.classList.toggle("danger", danger);
  return new Promise((resolve) => {
    const finish = (value) => {
      okButton.onclick = null;
      cancelButton.onclick = null;
      dialog.onclose = null;
      if (dialog.open) dialog.close();
      resolve(value);
    };
    okButton.onclick = () => finish(true);
    cancelButton.onclick = () => finish(false);
    // The close event of the question before this one can arrive once this one is already open.
    dialog.onclose = () => dialog.open || finish(false);
    // autofocus makes showModal itself pick the cancel button; a focus() alone can lose to the
    // dialog when it opens on top of another modal.
    okButton.autofocus = false;
    cancelButton.autofocus = true;
    dialog.showModal();
    cancelButton.focus();
  });
}
