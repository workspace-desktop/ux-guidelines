//! Whether the desktop blurs at the moment. There is no shared setting for that, but desktops with
//! `ext-background-effect-v1`, such as KDE and niri, say it there, and say it again when it changes.

use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::wl_registry::{self, WlRegistry};
use wayland_client::{Connection, Dispatch, QueueHandle};
use wayland_protocols::ext::background_effect::v1::client::ext_background_effect_manager_v1::{
    Capability, Event, ExtBackgroundEffectManagerV1 as Manager,
};

struct State<F>(F);

/// Call `tell` with each answer, for as long as it returns true. Returns at once if the desktop says
/// nothing about it.
pub fn follow_blur(tell: impl FnMut(bool) -> bool + 'static) {
    // (one of its own, as that of the window belongs to winit)
    let Ok(desktop) = Connection::connect_to_env() else {
        return;
    };
    let Ok((globals, mut queue)) = registry_queue_init::<State<_>>(&desktop) else {
        return;
    };
    let mut state = State(Some(tell));
    let Ok(_manager) = globals.bind::<Manager, _, _>(&queue.handle(), 1..=1, ()) else {
        return;
    };
    while state.0.is_some() && queue.blocking_dispatch(&mut state).is_ok() {}
}

impl<F: FnMut(bool) -> bool + 'static> Dispatch<Manager, ()> for State<Option<F>> {
    fn event(
        state: &mut Self,
        _: &Manager,
        event: Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let Event::Capabilities { flags } = event {
            let can_blur = flags
                .into_result()
                .is_ok_and(|all| all.contains(Capability::Blur));
            state.0.take_if(|tell| !tell(can_blur));
        }
    }
}

impl<F: 'static> Dispatch<WlRegistry, GlobalListContents> for State<F> {
    fn event(
        _: &mut Self,
        _: &WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}
