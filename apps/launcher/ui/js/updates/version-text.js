const BUILD = /-(?:[a-z]+\.)?(\d+)$/i;

// "0.9.0-preview.1212" is shown as "0.9.0.1212": version and build.
export const versionText = (version) => String(version ?? "").replace(BUILD, ".$1");

export const isPreview = (version) => version.startsWith("0.");
