use super::{Appearance, Surface};
use windows_sys::Win32::{
    Foundation::HWND,
    Graphics::Dwm::{
        DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND, DWMWCP_ROUND,
    },
};

fn prefer(hwnd: HWND, corners: i32) -> bool {
    // A typed four-byte DWM value is copied synchronously; older OSes may reject it.
    unsafe {
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE as u32,
            (&corners as *const i32).cast(),
            std::mem::size_of::<i32>() as u32,
        ) >= 0
    }
}

pub(super) fn apply(
    hwnd: HWND,
    surface: Surface,
    shadow: impl FnOnce(bool) -> bool,
) -> Result<Appearance, ()> {
    let auth = surface == Surface::Auth;
    #[cfg(feature = "auth-region-candidate")]
    if !auth {
        // Strict barrier: don't touch shadow or report success until the mask is gone.
        mask::update(hwnd, None)?;
    }
    // Avoid repeated shadow calls when DPI/size callbacks refresh an unchanged surface.
    // setup and run_on_main_thread share the window's UI thread.
    thread_local! {static SHADOW: std::cell::Cell<Option<bool>> = const {std::cell::Cell::new(None)};}
    SHADOW.with(|last| {
        if last.get() != Some(auth) && shadow(auth) {
            last.set(Some(auth));
        }
    });
    if auth {
        #[cfg(feature = "auth-region-candidate")]
        {
            let desired = mask::geometry(hwnd);
            if mask::update(hwnd, desired)? {
                return Ok(Appearance::CustomRounded);
            }
        }
        Ok(if prefer(hwnd, DWMWCP_ROUND) {
            Appearance::SystemRounded
        } else {
            Appearance::SystemDefault
        })
    } else {
        Ok(if prefer(hwnd, DWMWCP_DONOTROUND) {
            Appearance::Rectangular
        } else {
            Appearance::SystemDefault
        })
    }
}

#[cfg(feature = "auth-region-candidate")]
mod mask {
    use super::*;
    use crate::window_chrome::policy::{change_region, Region};
    use std::{cell::Cell, ptr::null_mut};
    use windows_sys::Win32::{
        Foundation::RECT,
        Graphics::Gdi::{CreateRoundRectRgn, DeleteObject, SetWindowRgn},
        UI::{
            HiDpi::GetDpiForWindow,
            WindowsAndMessaging::{GetWindowRect, IsIconic, IsZoomed},
        },
    };
    // Single process/main HWND. Only the geometry is cached, never an owned GDI handle.
    thread_local! {static INSTALLED: Cell<Option<Region>> = const {Cell::new(None)};}
    pub(super) fn geometry(hwnd: HWND) -> Option<Region> {
        let mut r = RECT::default();
        unsafe {
            if IsIconic(hwnd) != 0 || IsZoomed(hwnd) != 0 || GetWindowRect(hwnd, &mut r) == 0 {
                return None;
            }
            Region::new(
                r.right.checked_sub(r.left)?,
                r.bottom.checked_sub(r.top)?,
                GetDpiForWindow(hwnd),
            )
        }
    }
    pub(super) fn update(hwnd: HWND, desired: Option<Region>) -> Result<bool, ()> {
        INSTALLED.with(|cached| {
            let mut installed = cached.get();
            let result = change_region(
                &mut installed,
                desired,
                |s| unsafe {
                    let region =
                        CreateRoundRectRgn(0, 0, s.width, s.height, s.diameter, s.diameter);
                    if region.is_null() {
                        return false;
                    }
                    if SetWindowRgn(hwnd, region, 1) == 0 {
                        DeleteObject(region);
                        return false;
                    }
                    // Success transfers ownership to Windows; do not call DeleteObject.
                    true
                },
                || unsafe { SetWindowRgn(hwnd, null_mut(), 1) != 0 },
            );
            cached.set(installed);
            result
        })
    }
}
