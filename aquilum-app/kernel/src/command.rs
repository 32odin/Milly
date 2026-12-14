use std::collections::BTreeMap;

use milly_api::{
    CommandId, CommandRegistrar, CommandRun, CommandSpec, Permissions, PluginId, Subscription,
};

pub(crate) struct CommandEntry {
    pub(crate) spec: CommandSpec,
    pub(crate) run: CommandRun,
    pub(crate) permissions: Permissions,
    pub(crate) owner: Option<PluginId>,
}

/// Commands registered by activated plugins. The registry is the kernel-side
/// half of `CommandRegistrar`; the UI reads `list()` and invokes through the
/// host.
#[derive(Default)]
pub struct CommandRegistry {
    entries: BTreeMap<CommandId, CommandEntry>,
    permissions: Permissions,
    owner: Option<PluginId>,
    next: u64,
}

impl CommandRegistry {
    pub fn new() -> Self {
        CommandRegistry::default()
    }

    pub fn list(&self) -> Vec<&CommandSpec> {
        self.entries.values().map(|entry| &entry.spec).collect()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub(crate) fn set_permissions(&mut self, permissions: Permissions) {
        self.permissions = permissions;
    }

    pub(crate) fn set_owner(&mut self, owner: Option<PluginId>) {
        self.owner = owner;
    }

    pub(crate) fn take(&mut self, id: &str) -> Option<CommandEntry> {
        self.entries.remove(&CommandId::from(id))
    }

    pub(crate) fn put(&mut self, id: impl Into<CommandId>, entry: CommandEntry) {
        self.entries.insert(id.into(), entry);
    }
}

impl CommandRegistrar for CommandRegistry {
    fn register(&mut self, spec: CommandSpec, run: CommandRun) -> Subscription {
        self.next += 1;
        let subscription = Subscription::new(self.next);
        let permissions = self.permissions.clone();
        let owner = self.owner.clone();
        let id = spec.command_id();
        self.entries.insert(
            id,
            CommandEntry {
                spec,
                run,
                permissions,
                owner,
            },
        );
        subscription
    }
}
