const EMBLEMS = {
  base: {
    hue: ["#fee369", "#fc9e1b"],
    shape: `<ellipse cx="50" cy="43" rx="30" ry="8" fill="none" stroke="#93d0e0" stroke-width="5"/>
      <path d="M50 10 C53 26 58 36 66 44 C72 58 80 66 90 72 L90 80 C76 88 24 88 10 80 L10 72 C20 66 28 58 34 44 C42 36 47 26 50 10 Z" fill="url(#g)"/>
      <path d="M20 43 A30 8 0 0 0 80 43" fill="none" stroke="#93d0e0" stroke-width="5" stroke-linecap="round"/>
      <path d="M38 58 V85" stroke="#0d466d" stroke-width="5" stroke-linecap="round"/>`,
  },
  cards: {
    hue: ["#fcd34d", "#f59e0b"],
    shape: `<rect x="22" y="20" width="36" height="52" rx="6" fill="none" stroke="url(#g)" stroke-width="5" transform="rotate(-10 40 46)"/>
      <rect x="42" y="28" width="36" height="52" rx="6" fill="url(#g)" opacity=".9" transform="rotate(8 60 54)"/>
      <path d="M60 44 L68 54 L60 64 L52 54 Z" fill="#081420"/>`,
  },
  dungeons: {
    hue: ["#93c5fd", "#6366f1"],
    shape: `<path d="M16 86 V46 a34 34 0 0 1 68 0 V86" fill="none" stroke="url(#g)" stroke-width="6" stroke-linecap="round" stroke-linejoin="round"/>
      <path d="M28 86 V44 H41 V55 H53 V66 H65 V77 H74 V86 Z" fill="url(#g)"/>
      <path d="M56 36 L67 47 M67 38 V47 H58" fill="none" stroke="#dbeafe" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/>`,
  },
  continent: {
    hue: ["#fda4af", "#e11d48"],
    shape: `<path d="M12 46 C10 26 26 14 44 16 C62 8 86 18 88 38 C94 56 84 80 64 82 C50 92 28 88 24 70 C16 64 12 56 12 46 Z" fill="none" stroke="url(#g)" stroke-width="4" stroke-dasharray="16 7" stroke-linecap="round" opacity=".7"/>
      <path d="M23 45 C22 32 32 26 44 28 C58 20 76 26 77 40 C81 54 74 70 60 70 C50 79 36 76 35 64 C27 60 23 54 23 45 Z" fill="url(#g)"/>
      <path d="M33 58 L45 39 L52 50 L57 43 L67 58 Z" fill="#081420"/>`,
  },
};

let next = 0;

export function emblem(game, size = 48) {
  const art = EMBLEMS[game] ?? EMBLEMS.base;
  const id = `g${next++}`;
  return `<svg class="emblem" viewBox="0 0 100 100" width="${size}" height="${size}" aria-hidden="true" focusable="false">
    <defs><linearGradient id="${id}" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="${art.hue[0]}"/><stop offset="1" stop-color="${art.hue[1]}"/></linearGradient></defs>
    ${art.shape.replaceAll("url(#g)", `url(#${id})`)}</svg>`;
}

export const GAMES = ["base", "cards", "dungeons", "continent"];

const PICTURES = new Set(["cards", "dungeons", "continent"]);

export const picture = (game) => (PICTURES.has(game) ? `art/expansions/${game}.webp` : null);
