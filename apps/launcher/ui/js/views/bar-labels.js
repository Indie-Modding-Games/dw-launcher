// The labels of the phone's bottom bar stay on one line. When the system's text size makes them wider than the bar, the
// five get smaller together.
const ZOOM = "--bar-label-zoom";
const STEP = 0.02;
const SMALLEST_PX = 10;

const labelsOf = (rail) => [...rail.querySelectorAll(".side-item > .side-label")];

function fit(rail) {
  rail.style.removeProperty(ZOOM);
  if (getComputedStyle(rail).flexDirection !== "row") return;
  const labels = labelsOf(rail).filter((label) => label.checkVisibility());
  if (!labels.length) return;
  const smallest = SMALLEST_PX / parseFloat(getComputedStyle(labels[0]).fontSize);
  const isCut = () => labels.some((label) => label.scrollWidth > label.clientWidth);
  for (let zoom = 1 - STEP; isCut() && zoom >= smallest; zoom -= STEP) rail.style.setProperty(ZOOM, zoom.toFixed(2));
}

const watcher = new ResizeObserver(() => fit(document.getElementById("rail")));

export function watchBarLabels(rail) {
  for (const node of [rail, ...labelsOf(rail)]) watcher.observe(node);
}
