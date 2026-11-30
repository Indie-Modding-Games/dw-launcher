export const firstMatch = (rules, ...args) => rules.find((rule) => rule.when(...args));

export const always = () => true;
