use super::mapped::{mapped, shape_ok};
use super::{discover, fill};
use nonos_libc::{
    slice::service::mmap_fresh, slice::surface::surface_register, mk_surface_release, mk_surface_share, SurfaceDescriptor,
    SURFACE_FORMAT_ARGB8888,
};

use crate::clients::compositor;
use crate::clients::display_info;
use crate::state::Context;

const PROT_READ_WRITE: i32 = 0x3;
const MAP_PRIVATE_ANON: i32 = 0x22;
const OVERLAY_Z: u32 = 1;
const FILL_ARGB: u32 = 0xFF20_3040;

pub fn run() -> Result<Context, &'static str> {
    let (compositor_port, router_port) = discover::wait_for_desktop()?;
    let policy_port = discover::lookup_policy_port();
    compositor::healthcheck(compositor_port, 1).map_err(|_| "compositor health failed")?;
    let di = display_info::query_display_info(compositor_port, 3)
        .map_err(|_| "display info query failed")?;
    let width = di.width;
    let height = di.height;
    let stride = di.stride;
    if !shape_ok(width, height, stride) {
        return Err("display shape refused");
    }
    let byte_len = (stride as u64).checked_mul(height as u64).ok_or("surface size overflow")?;
    let base =
        mmap_fresh(byte_len as usize, (PROT_READ_WRITE) as u32).unwrap_or_else(|e| e as *mut u8);
    let Some(backing_va) = mapped(base) else {
        return Err("backing mmap failed");
    };
    let desc = SurfaceDescriptor {
        width,
        height,
        stride,
        format: SURFACE_FORMAT_ARGB8888,
        byte_len,
        base_va: backing_va,
        flags: 0,
        owner_pid: 0,
        writable: 0,
    };
    let sid = surface_register(&desc);
    if sid < 0 {
        return Err("surface register rejected");
    }
    let handle = mk_surface_share(sid as u64, discover::lookup_compositor_pid()?, 0);
    if handle <= 0 {
        return Err("surface share rejected");
    }
    fill::fill(backing_va, width, height, stride, FILL_ARGB);
    let at = compositor::Placement { x: 0, y: 0, width, height, z: OVERLAY_Z };
    let submit = compositor::push_scene_submit(compositor_port, 1, handle as u64, &at);
    if submit.is_err() {
        let _ = mk_surface_release(handle as u64);
        return Err("compositor scene submit failed");
    }
    if compositor::damage_commit(compositor_port, 2, width, height).is_err() {
        let _ = mk_surface_release(handle as u64);
        return Err("compositor damage commit failed");
    }
    let mut ctx =
        Context::new(backing_va, width, height, stride, compositor_port, router_port, policy_port);
    // The frame each screen is drawn in before what changed goes on screen;
    // without one, screens draw on the surface and commit it whole.
    let back =
        mmap_fresh(byte_len as usize, (PROT_READ_WRITE) as u32).unwrap_or_else(|e| e as *mut u8);
    ctx.back = mapped(back).unwrap_or(0);
    Ok(ctx)
}
