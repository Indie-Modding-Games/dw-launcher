import { add, el } from "../dom.js";
import { formatDateTime, t, textOr } from "../i18n.js";

const MS_PER_SECOND = 1000;
const KIND_TONE = { pruned: "is-quiet", disabled: "is-warning", conflict: "is-danger", fallback: "is-quiet", kept: "is-quiet" };

function noteRow(note) {
  return el(
    "li", { class: "species-note" },
    el("span", { class: `chip ${KIND_TONE[note.kind] ?? "is-quiet"}`, text: textOr(`species.kind.${note.kind}`, note.kind) }),
    el(
      "div", {},
      el("code", { text: note.what }),
      el("p", { class: "muted small", text: note.why }),
      note.fallback ? el("p", { class: "muted small", text: t("species.planB", { fallback: note.fallback }) }) : null,
    ),
  );
}

export function renderLoadReport(box, report) {
  if (!box) return;
  const written = report?.written ? t("species.reportWritten", { date: formatDateTime(new Date(report.written * MS_PER_SECOND)) }) : null;
  const body = !report
    ? el("p", { class: "muted", text: t("species.reportNone") })
    : report.notes.length
      ? el("ul", { class: "species-notes", role: "list" }, ...report.notes.map(noteRow))
      : el("p", { class: "is-ok", text: t("species.reportClean") });
  box.replaceChildren();
  add(
    box,
    el("h2", { id: "speciesReportTitle", text: t("species.reportTitle") }),
    el("p", { class: "muted small", text: t("species.reportLead") }),
    written ? el("p", { class: "muted small", text: written }) : null,
    body,
  );
}
