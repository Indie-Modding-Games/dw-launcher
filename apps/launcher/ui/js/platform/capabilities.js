let source = () => undefined;

export function bindCapabilities(read) {
  source = read;
}

export const can = (name) => source()?.[name] === true;
