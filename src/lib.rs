//! Analog left-stick walking on multiplayer servers.
//!
//! Horizon rounds the stick to eight full-speed directions on external servers. This mod records
//! the raw stick in `controller_move` (which runs earlier in the same tick) and hands it back as
//! analog axes in `movement_input`, which runs after that rounding.
use mod_api::{ClientHost, ControllerMoveEvent, ControllerMoveOverride, Hooks, MovementInputEvent};
use std::sync::Mutex;

struct State {
    /// This tick's `[left, forward]` move vector, when the stick moves the player on a server.
    stick: Option<[f32; 2]>,
    /// Sprint started with the sprint key, held until the stick stops pushing forward.
    sprint_latched: bool,
}

static STATE: Mutex<State> = Mutex::new(State {
    stick: None,
    sprint_latched: false,
});

/// Where sprint lets go: vanilla's forward impulse threshold.
const SPRINT_FORWARD: f32 = 1.0e-5;

fn radial([x, y]: [f32; 2], deadzone: f32) -> Option<[f32; 2]> {
    let len = (x * x + y * y).sqrt();
    if !len.is_finite() || len <= deadzone || len == 0.0 {
        return None;
    }
    let scaled = ((len - deadzone) / (1.0 - deadzone)).min(1.0);
    Some([x / len * scaled, y / len * scaled])
}

/// Undo the game's square movement (`LocalPlayer.modifyInput`), which stretches diagonals for
/// keys, so a tilt in any direction walks at its own speed.
fn unsquare([left, forward]: [f32; 2]) -> [f32; 2] {
    let (x, y) = (left.abs(), forward.abs());
    let big = x.max(y);
    if big == 0.0 {
        return [left, forward];
    }
    let ratio = x.min(y) / big;
    let stretch = (1.0 + ratio * ratio).sqrt();
    [left / stretch, forward / stretch]
}

#[derive(Default)]
struct AnalogStick;

#[mod_api::horizon_mod]
impl Hooks for AnalogStick {
    fn controller_move(
        &self,
        _: &dyn ClientHost,
        event: &mut ControllerMoveEvent,
    ) -> Option<ControllerMoveOverride> {
        if event.external_server {
            let stick = radial(event.axes, event.deadzone).map(|[right, up]| [-right, up]);
            STATE.lock().unwrap().stick = stick;
        }
        None
    }

    fn movement_input(&self, _: &dyn ClientHost, event: &mut MovementInputEvent) {
        let mut state = STATE.lock().unwrap();
        let stick = state.stick.take();
        let forward_push = match stick {
            Some([left, forward]) => {
                let [left, forward] = unsquare([left, forward]);
                event.strafe = left;
                event.forward = forward;
                forward
            }
            None => event.forward,
        };
        // Any movement listener owns sprint: an unchanged `false` would stop a latched sprint the
        // tick the sprint key is let go. Keep asking for it while the player still pushes forward.
        if event.sprint {
            state.sprint_latched = true;
        } else if forward_push <= SPRINT_FORWARD || event.sneak {
            state.sprint_latched = false;
        }
        event.sprint = state.sprint_latched;
    }
}
