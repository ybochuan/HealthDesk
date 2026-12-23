use super::*;

#[test]
fn auth_centers_in_physical_workarea_including_negative_coordinates() {
    assert_eq!(
        auth_frame((-1920, -50), (1920, 1040), 1.),
        Some((-1405, 229, 890, 482))
    );
}
#[test]
fn scale_and_taskbar_are_respected_before_first_show() {
    assert_eq!(
        auth_frame((0, 0), (1280, 690), 1.5),
        Some((24, 24, 1232, 642))
    );
    assert_eq!(auth_frame((3, 2), (30, 20), 2.), Some((3, 2, 30, 20)));
    assert!(auth_frame((0, 0), (0, 480), 1.).is_none());
    assert!(auth_frame((0, 0), (800, 480), f64::NAN).is_none());
}
#[test]
fn auth_radius_is_logical_and_uses_ellipse_diameter() {
    for (dpi, diameter) in [(96, 32), (120, 40), (144, 48), (192, 64)] {
        assert_eq!(Region::new(1000, 600, dpi).unwrap().diameter, diameter);
    }
    assert_eq!(Region::new(25, 20, 192).unwrap().diameter, 20);
    assert!(Region::new(0, 20, 96).is_none());
    assert!(Region::new(30, 20, 0).is_none());
}
#[test]
fn region_is_owned_only_after_success_and_never_touched_if_unchanged() {
    let a = Region::new(890, 482, 96).unwrap();
    let mut installed = None;
    assert_eq!(
        change_region(&mut installed, Some(a), |_| true, || panic!()),
        Ok(true)
    );
    assert_eq!(
        change_region(&mut installed, Some(a), |_| panic!(), || panic!()),
        Ok(true)
    );
    assert_eq!(
        change_region(&mut installed, None, |_| panic!(), || true),
        Ok(false)
    );
    assert_eq!(
        change_region(&mut installed, None, |_| panic!(), || panic!()),
        Ok(false)
    );
}
#[test]
fn failed_replacement_cleans_old_region_before_fallback_and_clear_failure_blocks_workspace() {
    let a = Region::new(890, 482, 96).unwrap();
    let b = Region::new(900, 490, 144).unwrap();
    let mut installed = Some(a);
    assert!(change_region(&mut installed, Some(b), |_| false, || false).is_err());
    assert_eq!(installed, Some(a));
    assert!(change_region(&mut installed, None, |_| panic!(), || false).is_err());
    assert_eq!(installed, Some(a));
    assert_eq!(
        change_region(&mut installed, Some(b), |_| false, || true),
        Ok(false)
    );
    assert_eq!(installed, None);
}
