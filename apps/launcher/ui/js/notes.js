function inline(parent, text) {
  const pattern = /(\*\*[^*]+\*\*|`[^`]+`|\[[^\]]+\]\([^)]+\))/g;
  let last = 0;
  for (const match of text.matchAll(pattern)) {
    if (match.index > last) parent.append(text.slice(last, match.index));
    const token = match[0];
    if (token.startsWith("**")) {
      const strong = document.createElement("strong");
      strong.textContent = token.slice(2, -2);
      parent.append(strong);
    } else if (token.startsWith("`")) {
      const code = document.createElement("code");
      code.textContent = token.slice(1, -1);
      parent.append(code);
    } else {
      parent.append(token.slice(1, token.indexOf("]")));
    }
    last = match.index + token.length;
  }
  if (last < text.length) parent.append(text.slice(last));
}

const linesOf = (markdown) => markdown.replace(/\r/g, "").split("\n").map((line) => line.trim());

const HEADING = /^(#{1,6})\s+(.*)$/;
const ITEM = /^[-*]\s+(.*)$/;

// The first list items or, in notes without any, the first lines of text.
export function renderHighlights(list, markdown, count) {
  const lines = linesOf(markdown);
  const items = lines.map((line) => line.match(ITEM)?.[1]).filter(Boolean);
  const picked = (items.length ? items : lines.filter((line) => line && !HEADING.test(line))).slice(0, count);
  list.replaceChildren(
    ...picked.map((text) => {
      const entry = document.createElement("li");
      inline(entry, text);
      return entry;
    }),
  );
  return picked.length;
}

export function renderNotes(container, markdown) {
  container.replaceChildren();
  let list = null;
  for (const line of linesOf(markdown)) {
    if (!line) {
      list = null;
      continue;
    }
    const heading = line.match(HEADING);
    const item = line.match(ITEM);
    if (heading) {
      list = null;
      const h = document.createElement(heading[1].length <= 2 ? "h3" : "h4");
      inline(h, heading[2]);
      container.append(h);
    } else if (item) {
      if (!list) {
        list = document.createElement("ul");
        container.append(list);
      }
      const li = document.createElement("li");
      inline(li, item[1]);
      list.append(li);
    } else {
      list = null;
      const p = document.createElement("p");
      inline(p, line);
      container.append(p);
    }
  }
}
