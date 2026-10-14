//! A gate for the systems that look for newly named entities (`Added<Name>`: door leaves, roll-up curtains, laser
//! emitters, Landfall Valley's backdrop tiles). Such a query looks at every named entity's added tick, every frame:
//! 169 000 entities on Landfall Valley, four systems, about 0.16 ms a frame for nothing once the map has loaded
//! (DESIGN_DELTAS 95). An observer counts the names added; each system asks [`NewNames::any`] first and returns at
//! once when none came since it last ran. When one did, it runs exactly as before (its `Added<Name>` query sees every
//! name added since its last run).

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

pub struct NewNamesPlugin;

impl Plugin for NewNamesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<NamesAdded>().add_observer(|_: On<Add, Name>, mut added: ResMut<NamesAdded>| {
            added.0 = added.0.wrapping_add(1);
        });
    }
}

/// How many names have been added so far (wrapping).
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct NamesAdded(pub u64);

/// A system's view of [`NamesAdded`]: whether any name was added since it last asked.
#[derive(SystemParam)]
pub struct NewNames<'w, 's> {
    added: Option<Res<'w, NamesAdded>>,
    seen: Local<'s, Option<u64>>,
}

impl NewNames<'_, '_> {
    /// A name was added since the last call (the first call: always). Without the plugin: always.
    pub fn any(&mut self) -> bool {
        let Some(now) = self.added.as_deref().map(|a| a.0) else { return true };
        let new = *self.seen != Some(now);
        *self.seen = Some(now);
        new
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Resource, Default)]
    struct Ran(Vec<usize>);

    fn tagger(mut names: NewNames, added: Query<&Name, Added<Name>>, mut ran: ResMut<Ran>) {
        if !names.any() {
            return;
        }
        ran.0.push(added.iter().count());
    }

    /// The gated system runs on its first frame and whenever a name came since its last run (it then sees every one,
    /// also those added after it ran in the frame before), and not otherwise.
    #[test]
    fn a_gated_system_runs_only_after_a_name_came() {
        let mut app = App::new();
        app.add_plugins(NewNamesPlugin).init_resource::<Ran>().add_systems(Update, tagger);
        app.world_mut().spawn(Name::new("a"));
        app.update();
        app.update();
        app.update();
        assert_eq!(app.world().resource::<Ran>().0, [1], "once for the first name, then idle");
        // A name added outside the schedule (after the system ran) is seen next frame, with the unnamed spawn ignored.
        app.world_mut().spawn(Name::new("b"));
        app.world_mut().spawn(Transform::default());
        app.update();
        app.update();
        assert_eq!(app.world().resource::<Ran>().0, [1, 1]);
        // Names given to existing entities count too.
        let e = app.world_mut().spawn_empty().id();
        app.world_mut().entity_mut(e).insert(Name::new("c"));
        app.world_mut().spawn(Name::new("d"));
        app.update();
        assert_eq!(app.world().resource::<Ran>().0, [1, 1, 2]);
    }
}
