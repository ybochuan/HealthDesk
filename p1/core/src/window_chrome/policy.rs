//! Pure geometry and ownership rules; no HWND or member/session state.
pub(super) fn auth_frame(
    origin: (i32, i32),
    work: (u32, u32),
    scale: f64,
) -> Option<(i32, i32, u32, u32)> {
    if !scale.is_finite() || scale <= 0.0 || work.0 == 0 || work.1 == 0 {
        return None;
    }
    let px = |dip: f64| (dip * scale).round() as u32;
    let fit = |ideal: u32, available: u32| {
        let inset = px(16.).saturating_mul(2);
        ideal
            .min(if available > inset {
                available - inset
            } else {
                available
            })
            .max(1)
    };
    let w = fit(px(890.), work.0);
    let h = fit(px(482.), work.1);
    Some((
        origin.0.saturating_add(((work.0 - w) / 2) as i32),
        origin.1.saturating_add(((work.1 - h) / 2) as i32),
        w,
        h,
    ))
}

#[cfg(any(test, feature = "auth-region-candidate"))]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Region {
    pub(super) width: i32,
    pub(super) height: i32,
    pub(super) diameter: i32,
}

#[cfg(any(test, feature = "auth-region-candidate"))]
impl Region {
    pub(super) fn new(width: i32, height: i32, dpi: u32) -> Option<Self> {
        if width <= 0 || height <= 0 || dpi == 0 {
            return None;
        }
        // Express the desired 16-DIP radius as an ellipse diameter, in real HWND pixels.
        let radius = (16 * u64::from(dpi) + 48) / 96;
        let diameter = (2 * radius).clamp(1, i32::MAX as u64) as i32;
        Some(Self {
            width,
            height,
            diameter: diameter.min(width.min(height)),
        })
    }
}

/// Only successful SetWindowRgn hands ownership to Windows. A failed replacement
/// can leave the old shape attached: clear it before either falling back or expanding.
#[cfg(any(test, feature = "auth-region-candidate"))]
pub(super) fn change_region(
    installed: &mut Option<Region>,
    desired: Option<Region>,
    set: impl FnOnce(Region) -> bool,
    clear: impl FnOnce() -> bool,
) -> Result<bool, ()> {
    if *installed == desired {
        return Ok(installed.is_some());
    }
    if let Some(region) = desired {
        if set(region) {
            *installed = desired;
            return Ok(true);
        }
    }
    if installed.is_some() && !clear() {
        return Err(());
    }
    *installed = None;
    Ok(false)
}

#[cfg(test)]
#[path = "policy_tests.rs"]
mod tests;
