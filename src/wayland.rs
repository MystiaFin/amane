mod clipboard;
mod compositor;
mod dropped;
mod keyboard;
mod layer;
mod lock;
mod normal;
mod output;
mod pointer;
mod redraw;
mod scale;
mod seat;
mod socket;
mod surface;
mod update;
mod wake;
mod windows;

use smithay_client_toolkit::reexports::protocols::ext::data_control::v1::client::{
    ext_data_control_device_v1::ExtDataControlDeviceV1,
    ext_data_control_manager_v1::ExtDataControlManagerV1,
};
use smithay_client_toolkit::reexports::protocols::wp::{
    fractional_scale::v1::client::wp_fractional_scale_manager_v1::WpFractionalScaleManagerV1,
    viewporter::client::wp_viewporter::WpViewporter,
};
use smithay_client_toolkit::reexports::protocols_misc::zwp_input_method_v2::client::zwp_input_method_manager_v2::ZwpInputMethodManagerV2;
use smithay_client_toolkit::{
    compositor::CompositorState,
    data_device_manager::{DataDeviceManagerState, data_device::DataDevice},
    delegate_dispatch2, delegate_registry,
    output::OutputState,
    reexports::{
        calloop::{EventLoop, LoopHandle},
        calloop_wayland_source::WaylandSource,
    },
    registry::{ProvidesRegistryState, RegistryState},
    registry_handlers,
    seat::{SeatState, pointer::ThemedPointer},
    session_lock::{SessionLock, SessionLockState},
    shell::{wlr_layer::LayerShell, xdg::XdgShell},
    shm::{Shm, ShmHandler},
};
use wayland_client::{
    Connection, QueueHandle,
    globals::registry_queue_init,
    protocol::{wl_keyboard::WlKeyboard, wl_surface::WlSurface},
};

use crate::ipc::IpcHandlers;
use crate::scale::ScaleFactor;
use crate::wayland::clipboard::ClipboardCopy;
use crate::window::NamedWindow;
use crate::{Cursor, LayerWindow, Monitor};

use clipboard::ClipboardPaste;
use surface::{OpenWindow, View};

struct WaylandState {
    // every window has its own layer surface and gpu, and is dropped before the connection
    windows: Vec<OpenWindow>,

    // each of these gets a window on every monitor, including ones plugged in later
    per_monitor: Vec<fn(&Monitor) -> LayerWindow>,

    scale_factor: ScaleFactor,

    // keys do not say which window they are for, so the window that has focus is kept
    keyboard_focus: Option<WlSurface>,

    registry: RegistryState,
    output: OutputState,
    seat: SeatState,

    // kept so new windows can be made while the shell runs
    compositor: CompositorState,
    layer_shell: LayerShell,
    xdg_shell: XdgShell,
    shm: Shm,

    // both are needed for fractional scales like 1.25, none when the compositor lacks one
    fractional_scale: Option<WpFractionalScaleManagerV1>,
    viewporter: Option<WpViewporter>,

    /*
     * the lock screen's view, what asks the compositor for a lock (kept, so
     * the session can be locked again), and the lock while the session is locked
     */
    lock_view: Option<fn(&Monitor) -> LayerWindow>,
    lock_state: Option<SessionLockState>,
    session_lock: Option<SessionLock>,
    connection: Connection,

    // kept so they can be released when the mouse or keyboard is unplugged
    pointer_device: Option<ThemedPointer<()>>,
    keyboard_device: Option<WlKeyboard>,

    // files dragged in from other programs, none when the compositor lacks it
    data_device_manager: Option<DataDeviceManagerState>,
    data_device: Option<DataDevice>,

    // sees and sets the clipboard without focus, none when the compositor lacks it
    clipboard_manager: Option<ExtDataControlManagerV1>,
    clipboard_device: Option<ExtDataControlDeviceV1>,

    // types a clipboard entry into the focused app, none when the compositor lacks it
    input_method_manager: Option<ZwpInputMethodManagerV2>,

    // the paste being typed, which holds the seat's only input method until it's done
    clipboard_paste: Option<ClipboardPaste>,

    clipboard_copy: Option<ClipboardCopy>,

    // what the pointer was last set to on one of the windows, none after it leaves
    cursor_shown: Option<Cursor>,

    qh: QueueHandle<WaylandState>,

    // a held key repeats on a timer in the event loop
    loop_handle: LoopHandle<'static, WaylandState>,

    running: bool,
}

// the state is dropped before the event loop, which holds the connection the gpu draws through
pub struct WaylandApp {
    state: WaylandState,

    event_loop: EventLoop<'static, WaylandState>,
}

impl WaylandApp {
    pub fn new(
        views: Vec<fn() -> LayerWindow>,
        normal_views: Vec<NamedWindow>,
        per_monitor: Vec<fn(&Monitor) -> LayerWindow>,
        lock_view: Option<fn(&Monitor) -> LayerWindow>,
        handlers: Option<IpcHandlers>,
        scale_factor: ScaleFactor,
    ) -> Self {
        let connection = connect();

        let (globals, event_queue) =
            registry_queue_init(&connection).expect("failed to discover Wayland globals");

        let qh = event_queue.handle();

        let compositor =
            CompositorState::bind(&globals, &qh).expect("failed to bind wl_compositor");

        let layer_shell = LayerShell::bind(&globals, &qh).expect("failed to bind wlr-layer-shell");

        let xdg_shell = XdgShell::bind(&globals, &qh).expect("failed to bind xdg-shell");

        let shm = Shm::bind(&globals, &qh).expect("failed to bind wl_shm");

        let fractional_scale = globals.bind(&qh, 1..=1, ()).ok();
        let viewporter = globals.bind(&qh, 1..=1, ()).ok();

        let data_device_manager = DataDeviceManagerState::bind(&globals, &qh).ok();

        let clipboard_manager = globals.bind(&qh, 1..=1, ()).ok();

        let input_method_manager = globals.bind(&qh, 1..=1, ()).ok();

        let event_loop = EventLoop::try_new().expect("failed to create event loop");

        // windows per monitor are opened once the compositor describes each monitor
        let mut state = WaylandState {
            windows: Vec::new(),

            per_monitor,

            scale_factor,

            keyboard_focus: None,

            registry: RegistryState::new(&globals),
            output: OutputState::new(&globals, &qh),
            seat: SeatState::new(&globals, &qh),

            compositor,
            layer_shell,
            xdg_shell,
            shm,

            fractional_scale,
            viewporter,

            lock_view,
            lock_state: None,
            session_lock: None,
            connection: connection.clone(),

            pointer_device: None,
            cursor_shown: None,
            keyboard_device: None,

            data_device_manager,
            data_device: None,

            clipboard_manager,
            clipboard_device: None,

            input_method_manager,
            clipboard_paste: None,

            clipboard_copy: None,

            qh,

            loop_handle: event_loop.handle(),

            running: true,
        };

        // seats that exist at startup never reach new_seat
        for seat in state.seat.seats() {
            state.create_clipboard_device(&seat);
        }

        for view in views {
            state.open(View::Plain(view), None);
        }

        for (name, view) in normal_views {
            state.open_normal(name, view);
        }

        if lock_view.is_some() {
            state.lock_state = Some(SessionLockState::new(&globals, &state.qh));
        }

        // a Lock::start before run() has no event loop to wake yet
        state.start_lock_if_asked();

        WaylandSource::new(connection, event_queue)
            .insert(event_loop.handle())
            .expect("failed to insert Wayland source");

        if let Some(handlers) = handlers {
            socket::insert(&event_loop.handle(), handlers);
        }

        wake::insert(&event_loop.handle());

        Self { state, event_loop }
    }

    pub fn run(&mut self) {
        while self.state.running {
            self.event_loop
                .dispatch(None, &mut self.state)
                .expect("failed to dispatch events");
        }
    }
}

impl ProvidesRegistryState for WaylandState {
    fn registry(&mut self) -> &mut RegistryState {
        &mut self.registry
    }

    registry_handlers![OutputState, SeatState];
}

// the cursor theme fallback draws its icons into shared memory
impl ShmHandler for WaylandState {
    fn shm_state(&mut self) -> &mut Shm {
        &mut self.shm
    }
}

fn connect() -> Connection {
    Connection::connect_to_env().expect("failed to connect to Wayland")
}

delegate_registry!(WaylandState);

delegate_dispatch2!(WaylandState);
