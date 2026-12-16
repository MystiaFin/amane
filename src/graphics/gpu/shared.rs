use std::cell::{Cell, OnceCell, RefCell};
use std::ffi::c_void;
use std::process;
use std::rc::Rc;
use std::sync::Arc;

use vello::wgpu::{
    Adapter, Device, DeviceDescriptor, DeviceLostReason, Instance, InstanceDescriptor, MemoryHints,
    Queue, RequestAdapterOptions, Surface,
};
use vello::{AaSupport, RendererOptions};

use super::target::Display;
use super::wait::wait;

/*
 * one gpu device and one vello for every window: separate devices are
 * separate gpu contexts, which the driver switches between whenever two
 * windows draw, and each compiled every shader again on its first frame
 */
#[derive(Clone)]
pub struct Shared {
    pub adapter: Adapter,
    pub device: Device,
    pub queue: Queue,

    // none until something is drawn as a vector shape, see `start_vello`
    pub vello: Rc<RefCell<Option<vello::Renderer>>>,

    // how many times vello dropped its image atlas, which every window's images were in
    pub atlas_drops: Rc<Cell<u64>>,
}

// every window draws on the main thread, so thread locals are enough
thread_local! {
    static INSTANCE: OnceCell<Instance> = const { OnceCell::new() };

    static SHARED: RefCell<Option<Shared>> = const { RefCell::new(None) };
}

/*
 * the surfaces of every window come from the same instance, made with the
 * first window's display: the gl backend picks how it presents when the
 * instance is made, and without the display it can only draw offscreen
 */
pub fn instance(display: *mut c_void) -> Instance {
    INSTANCE.with(|instance| instance.get_or_init(|| open_instance(display)).clone())
}

fn open_instance(display: *mut c_void) -> Instance {
    let display = Box::new(Display::new(display));

    let descriptor = InstanceDescriptor::new_with_display_handle_from_env(display);

    Instance::new(descriptor)
}

// opened by the first window, with a gpu that can draw to its surface; later windows reuse it
pub fn get(instance: &Instance, surface: &Surface) -> Shared {
    SHARED.with_borrow_mut(|shared| shared.get_or_insert_with(|| open(instance, surface)).clone())
}

pub fn clear() {
    // wgpu's destruction uses thread locals, so finish before thread-local teardown begins.
    drop(SHARED.with_borrow_mut(Option::take));
}

fn open(instance: &Instance, surface: &Surface) -> Shared {
    let adapter_options = RequestAdapterOptions {
        compatible_surface: Some(surface),
        ..RequestAdapterOptions::default()
    };

    let adapter = wait(instance.request_adapter(&adapter_options))
        .expect("failed to find a gpu that can draw to the window");

    // a software driver draws on the cpu and keeps every texture in ram, so say which one was picked
    let info = adapter.get_info();

    eprintln!(
        "amane: drawing with {} ({:?}, {:?})",
        info.name, info.backend, info.device_type
    );

    // shells keep their textures alive, so favor smaller allocation blocks over spare capacity
    let descriptor = DeviceDescriptor {
        memory_hints: MemoryHints::MemoryUsage,
        ..DeviceDescriptor::default()
    };

    let (device, queue) = wait(adapter.request_device(&descriptor)).expect("failed to open gpu");

    // one bad command only loses its frame, the default handler would panic and end the shell
    device.on_uncaptured_error(Arc::new(|error| eprintln!("amane: gpu error: {error}")));

    /*
     * a driver reset or a gpu taken away loses every texture and pipeline; amane
     * cannot build them again yet, so it exits with a message instead of freezing
     */
    device.set_device_lost_callback(|reason, message| {
        // the device is also reported lost when it is dropped on the way out
        if reason == DeviceLostReason::Destroyed {
            return;
        }

        eprintln!("amane: lost the gpu ({message}), start the shell again");

        process::exit(1);
    });

    Shared {
        adapter,
        device,
        queue,
        vello: Rc::new(RefCell::new(None)),
        atlas_drops: Rc::new(Cell::new(0)),
    }
}

/*
 * started by the first shape, shadow or blur: its pipelines take a few MiB of ram, and a
 * shell drawn with rectangles, letters and images never needs them
 */
pub fn start_vello(device: &Device) -> vello::Renderer {
    // area anti-aliasing matches how edges looked with the cpu renderer
    let options = RendererOptions {
        antialiasing_support: AaSupport::area_only(),
        ..RendererOptions::default()
    };

    vello::Renderer::new(device, options).expect("failed to start vello")
}
