use std::collections::BTreeMap;

use milly_api::{
    CommandCheck, CommandId, CommandRegistrar, CommandRun, CommandSpec, Permissions, PluginId,
    Subscription,
};

pub(crate) struct CommandEntry {
    pub(crate) spec: CommandSpec,
    pub(crate) run: CommandRun,
    pub(crate) check: Option<CommandCheck>,
    pub(crate) permissions: Permissions,
    pub(crate) owner: Option<PluginId>,
    subscription: Subscription,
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
        self.insert(spec, None, run)
    }

    fn register_checked(
        &mut self,
        spec: CommandSpec,
        check: CommandCheck,
        run: CommandRun,
    ) -> Subscription {
        self.insert(spec, Some(check), run)
    }

    fn cancel(&mut self, subscription: Subscription) -> bool {
        let Some(id) = self.entries.iter().find_map(|(id, entry)| {
            (entry.subscription == subscription).then(|| id.clone())
        }) else {
            return false;
        };
        self.entries.remove(&id);
        true
    }
}

impl CommandRegistry {
    fn insert(&mut self, spec: CommandSpec, check: Option<CommandCheck>, run: CommandRun) -> Subscription {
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
                check,
                permissions,
                owner,
                subscription,
            },
        );
        subscription
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancelling_a_command_removes_only_its_token() {
        let mut registry = CommandRegistry::new();
        let first = registry.register(CommandSpec::new("demo.one", "One"), Box::new(|_| Ok(Default::default())));
        let second = registry.register(CommandSpec::new("demo.two", "Two"), Box::new(|_| Ok(Default::default())));
        assert!(registry.cancel(first));
        assert!(!registry.cancel(first));
        assert_eq!(registry.len(), 1);
        assert_eq!(registry.list()[0].id.as_str(), "demo.two");
        assert!(registry.cancel(second));
        assert!(registry.is_empty());
    }
}
