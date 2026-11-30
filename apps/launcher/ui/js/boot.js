try {
  const overlay = document.getElementById("autostart");
  if (localStorage.getItem(overlay.dataset.storageKey) === "1") {
    overlay.hidden = false;
    document.getElementById("autostartBar").classList.add("is-indeterminate");
  }
} catch (_) {
  // No storage: the overlay appears when the backend starts the steps.
}
