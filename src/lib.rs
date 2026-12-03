//! A board of records grouped by a status column.
//! Unofficial community plugin. Not affiliated with the Filament team.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Plugin;

impl Plugin {
    pub const NAME: &'static str = "filament-kanban";
    pub fn register(self) -> &'static str { Self::NAME }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_plugin_has_a_stable_name() {
        assert_eq!(Plugin.register(), "filament-kanban");
    }
}
