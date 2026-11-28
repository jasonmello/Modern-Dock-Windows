//! What the dock shows and in which order: pinned apps and groups on the
//! left, then a separator, then running apps that are not pinned.

/// Stable app identity: an AppUserModelID, a `shell:AppsFolder\…` path or an
/// executable path, decided by the shell crate.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct AppId(pub String);

impl AppId {
    #[must_use]
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }
}

/// A pinned position: one app, or several apps folded into one icon.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    App(AppId),
    Group { name: String, apps: Vec<AppId> },
}

impl Entry {
    #[must_use]
    pub fn contains(&self, app: &AppId) -> bool {
        match self {
            Entry::App(id) => id == app,
            Entry::Group { apps, .. } => apps.contains(app),
        }
    }
}

/// One item as drawn, left to right.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Item {
    Pinned { entry: Entry, running: bool },
    Separator,
    Running(AppId),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Roster {
    pinned: Vec<Entry>,
    /// Running apps in the order they were first seen.
    running: Vec<AppId>,
}

impl Roster {
    #[must_use]
    pub fn new(pinned: Vec<Entry>) -> Self {
        Self {
            pinned,
            running: Vec::new(),
        }
    }

    #[must_use]
    pub fn pinned(&self) -> &[Entry] {
        &self.pinned
    }

    #[must_use]
    pub fn is_pinned(&self, app: &AppId) -> bool {
        self.pinned.iter().any(|entry| entry.contains(app))
    }

    /// Pins `app` at the end. Does nothing if it is already pinned anywhere.
    pub fn pin(&mut self, app: AppId) {
        if !self.is_pinned(&app) {
            self.pinned.push(Entry::App(app));
        }
    }

    /// Removes `app` wherever it is pinned. A group left with one app
    /// becomes a plain entry; an empty group disappears.
    pub fn unpin(&mut self, app: &AppId) {
        self.pinned
            .retain(|entry| !matches!(entry, Entry::App(id) if id == app));
        for entry in &mut self.pinned {
            if let Entry::Group { apps, .. } = entry {
                apps.retain(|id| id != app);
            }
        }
        self.collapse_groups();
    }

    /// Moves (or pins) `app` so it sits right before the pinned entry that
    /// contains `before`, or at the end when `before` is `None` or not pinned.
    /// Dragging an app out of a group uses this too.
    pub fn pin_before(&mut self, app: AppId, before: Option<&AppId>) {
        if before == Some(&app) {
            return;
        }
        self.unpin(&app);
        let index = before
            .and_then(|b| self.pinned.iter().position(|entry| entry.contains(b)))
            .unwrap_or(self.pinned.len());
        self.pinned.insert(index, Entry::App(app));
    }

    /// Drops `app` onto the pinned entry containing `onto`: two apps form a
    /// new group named `name`; dropping onto a group adds to it.
    /// Returns false (and changes nothing) if `onto` is not pinned or is `app`.
    pub fn merge(&mut self, app: AppId, onto: &AppId, name: &str) -> bool {
        if &app == onto || !self.is_pinned(onto) {
            return false;
        }
        self.unpin(&app);
        let Some(index) = self.pinned.iter().position(|entry| entry.contains(onto)) else {
            return false;
        };
        let entry = &mut self.pinned[index];
        match entry {
            Entry::Group { apps, .. } => apps.push(app),
            Entry::App(existing) => {
                let first = existing.clone();
                *entry = Entry::Group {
                    name: name.to_owned(),
                    apps: vec![first, app],
                };
            }
        }
        true
    }

    /// Replaces the set of running apps. Apps already known keep their
    /// position; new ones go to the end.
    pub fn set_running(&mut self, now: &[AppId]) {
        self.running.retain(|id| now.contains(id));
        for id in now {
            if !self.running.contains(id) {
                self.running.push(id.clone());
            }
        }
    }

    /// Moves a running, unpinned app right before another one (or to the end).
    pub fn move_running_before(&mut self, app: &AppId, before: Option<&AppId>) {
        let Some(from) = self.running.iter().position(|id| id == app) else {
            return;
        };
        let moved = self.running.remove(from);
        let index = before
            .and_then(|b| self.running.iter().position(|id| id == b))
            .unwrap_or(self.running.len());
        self.running.insert(index, moved);
    }

    /// Items left to right. The separator appears only when both sides have items.
    #[must_use]
    pub fn items(&self) -> Vec<Item> {
        let mut items: Vec<Item> = self
            .pinned
            .iter()
            .map(|entry| Item::Pinned {
                entry: entry.clone(),
                running: self.running.iter().any(|id| entry.contains(id)),
            })
            .collect();
        let unpinned: Vec<&AppId> = self
            .running
            .iter()
            .filter(|id| !self.is_pinned(id))
            .collect();
        if !items.is_empty() && !unpinned.is_empty() {
            items.push(Item::Separator);
        }
        items.extend(unpinned.into_iter().cloned().map(Item::Running));
        items
    }

    fn collapse_groups(&mut self) {
        self.pinned.retain(|entry| match entry {
            Entry::Group { apps, .. } => !apps.is_empty(),
            Entry::App(_) => true,
        });
        for entry in &mut self.pinned {
            if let Entry::Group { apps, .. } = entry
                && apps.len() == 1
            {
                let only = apps.remove(0);
                *entry = Entry::App(only);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(name: &str) -> AppId {
        AppId::new(name)
    }

    fn roster(names: &[&str]) -> Roster {
        Roster::new(names.iter().map(|n| Entry::App(id(n))).collect())
    }

    fn names(roster: &Roster) -> Vec<String> {
        roster
            .pinned()
            .iter()
            .map(|entry| match entry {
                Entry::App(app) => app.0.clone(),
                Entry::Group { apps, .. } => {
                    let inner: Vec<&str> = apps.iter().map(|a| a.0.as_str()).collect();
                    format!("[{}]", inner.join(","))
                }
            })
            .collect()
    }

    #[test]
    fn pinning_twice_keeps_one_entry() {
        let mut r = roster(&["a"]);
        r.pin(id("a"));
        assert_eq!(names(&r), ["a"]);
    }

    #[test]
    fn pin_before_reorders() {
        let mut r = roster(&["a", "b", "c"]);
        r.pin_before(id("c"), Some(&id("a")));
        assert_eq!(names(&r), ["c", "a", "b"]);
        r.pin_before(id("c"), None);
        assert_eq!(names(&r), ["a", "b", "c"]);
    }

    #[test]
    fn merging_two_apps_makes_a_group() {
        let mut r = roster(&["a", "b", "c"]);
        assert!(r.merge(id("c"), &id("a"), "Work"));
        assert_eq!(names(&r), ["[a,c]", "b"]);
        assert!(r.merge(id("b"), &id("c"), "Work"));
        assert_eq!(names(&r), ["[a,c,b]"]);
    }

    #[test]
    fn merging_onto_itself_or_unpinned_does_nothing() {
        let mut r = roster(&["a"]);
        assert!(!r.merge(id("a"), &id("a"), "x"));
        assert!(!r.merge(id("a"), &id("zzz"), "x"));
        assert_eq!(names(&r), ["a"]);
    }

    #[test]
    fn dragging_out_of_a_two_app_group_dissolves_it() {
        let mut r = roster(&["a", "b"]);
        r.merge(id("b"), &id("a"), "G");
        r.pin_before(id("b"), None);
        assert_eq!(names(&r), ["a", "b"]);
    }

    #[test]
    fn running_apps_follow_a_separator() {
        let mut r = roster(&["a"]);
        r.set_running(&[id("a"), id("x"), id("y")]);
        assert_eq!(
            r.items(),
            vec![
                Item::Pinned {
                    entry: Entry::App(id("a")),
                    running: true
                },
                Item::Separator,
                Item::Running(id("x")),
                Item::Running(id("y")),
            ]
        );
    }

    #[test]
    fn no_separator_without_unpinned_running_apps() {
        let mut r = roster(&["a"]);
        r.set_running(&[id("a")]);
        assert!(!r.items().contains(&Item::Separator));
    }

    #[test]
    fn running_order_survives_refresh_and_can_be_moved() {
        let mut r = Roster::default();
        r.set_running(&[id("x"), id("y"), id("z")]);
        r.set_running(&[id("z"), id("y"), id("x")]);
        r.move_running_before(&id("z"), Some(&id("x")));
        assert_eq!(
            r.items(),
            vec![
                Item::Running(id("z")),
                Item::Running(id("x")),
                Item::Running(id("y")),
            ]
        );
    }
}
