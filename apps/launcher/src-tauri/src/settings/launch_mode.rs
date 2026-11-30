use super::LaunchMode;

const MODES: [(LaunchMode, &str); 3] = [(LaunchMode::Auto, "auto"), (LaunchMode::Skip, "skip"), (LaunchMode::Software, "software")];

impl LaunchMode {
    pub fn parse(text: &str) -> Option<Self> {
        MODES.iter().find(|(_, name)| *name == text).map(|&(mode, _)| mode)
    }

    pub fn as_str(self) -> &'static str {
        MODES.iter().find(|(mode, _)| *mode == self).map_or("", |&(_, name)| name)
    }
}

impl std::fmt::Display for LaunchMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
