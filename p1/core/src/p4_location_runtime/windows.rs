//! Actual WinRT calls exist only in this independent debug Windows candidate.
//! Every COM object stays on the Tauri main/UI thread. The blocking command
//! worker waits for small scheduled status checks, never for OS work on UI.
use super::*;
use crate::p4_weather::location::FixSource;
use ::windows::{
    Devices::Geolocation::{
        GeolocationAccessStatus, Geolocator, Geoposition, PositionAccuracy, PositionSource,
        PositionStatus, StatusChangedEventArgs,
    },
    Foundation::{TimeSpan, TypedEventHandler},
    Win32::System::WinRT::{RoInitialize, RoUninitialize, RO_INIT_SINGLETHREADED},
};
use std::{
    cell::RefCell,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Arc,
    },
    thread,
};
use tauri::{Manager, WebviewWindow};
use windows_future::{AsyncStatus, IAsyncOperation};

const UI_REPLY_LIMIT: Duration = Duration::from_secs(3);
const POLL_INTERVAL: Duration = Duration::from_millis(100);
const RECEIPT_LIMIT: Duration = Duration::from_secs(5);
type Guard = Arc<dyn Fn() -> Result<()> + Send + Sync>;

struct Apartment;
impl Apartment {
    fn open() -> std::result::Result<Self, ()> {
        // The caller is on the native UI thread. Fail closed on incompatible
        // COM apartment; never try to change it or issue a background prompt.
        unsafe { RoInitialize(RO_INIT_SINGLETHREADED).map_err(|_| ())? };
        Ok(Self)
    }
}
impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe { RoUninitialize() }
    }
}

struct Watch {
    locator: Geolocator,
    event: i64,
    revoked: Arc<AtomicBool>,
}
impl Watch {
    fn new() -> std::result::Result<Self, ()> {
        let locator = Geolocator::new().map_err(|_| ())?;
        locator
            .SetDesiredAccuracy(PositionAccuracy::Default)
            .map_err(|_| ())?;
        let revoked = Arc::new(AtomicBool::new(false));
        let flag = revoked.clone();
        let event = locator
            .StatusChanged(
                &TypedEventHandler::<Geolocator, StatusChangedEventArgs>::new(move |_, args| {
                    // A denial/revocation is terminal. Don't register PositionChanged,
                    // keep coordinates, request history or use consentless positions.
                    let denied = args
                        .as_ref()
                        .and_then(|a| a.Status().ok())
                        .map_or(true, |s| {
                            s == PositionStatus::Disabled || s == PositionStatus::NotAvailable
                        });
                    if denied {
                        flag.store(true, Ordering::SeqCst);
                    }
                    Ok(())
                }),
            )
            .map_err(|_| ())?;
        Ok(Self {
            locator,
            event,
            revoked,
        })
    }
    fn access(&self) -> OsAccess {
        if self.revoked.load(Ordering::SeqCst) {
            return OsAccess::Denied;
        }
        match self.locator.LocationStatus() {
            Ok(s) if s == PositionStatus::Disabled => OsAccess::Denied,
            Ok(s) if s == PositionStatus::NotAvailable => OsAccess::Unavailable,
            Err(_) => OsAccess::Unavailable,
            // Explicit permission was Allowed; no tracking is subscribed.
            // NotInitialized may be returned when no tracking session exists.
            Ok(_) => OsAccess::Allowed,
        }
    }
}
impl Drop for Watch {
    fn drop(&mut self) {
        let _ = self.locator.RemoveStatusChanged(self.event);
    }
}

struct PromptOp(IAsyncOperation<GeolocationAccessStatus>);
impl Drop for PromptOp {
    fn drop(&mut self) {
        let _ = self.0.Cancel();
    }
}
struct FixOp {
    operation: IAsyncOperation<Geoposition>,
    watch: Option<Watch>,
}
impl Drop for FixOp {
    fn drop(&mut self) {
        let _ = self.operation.Cancel();
    }
}
enum OsPhase {
    Prompt(PromptOp),
    Fix(FixOp),
    Finished(Watch),
}
struct UiTask {
    id: String,
    phase: OsPhase,
    _apartment: Apartment,
}
// Apartment is last so COM objects and event handlers are released first.
thread_local! {static UI_TASK:RefCell<Option<UiTask>>=const{RefCell::new(None)};}

fn access(value: GeolocationAccessStatus) -> OsAccess {
    if value == GeolocationAccessStatus::Allowed {
        OsAccess::Allowed
    } else if value == GeolocationAccessStatus::Denied {
        OsAccess::Denied
    } else {
        OsAccess::Unavailable
    }
}
fn fix_value(position: &Geoposition) -> std::result::Result<PositionFix, ()> {
    let c = position.Coordinate().map_err(|_| ())?;
    let source = match c.PositionSource().map_err(|_| ())? {
        PositionSource::Satellite => FixSource::Satellite,
        PositionSource::WiFi => FixSource::Wifi,
        PositionSource::Cellular => FixSource::Cellular,
        _ => FixSource::Unsupported,
    };
    // WinRT DateTime is signed 100-ns ticks since 1601-01-01 UTC.
    const UNIX_EPOCH_TICKS: i64 = 116_444_736_000_000_000;
    let ticks = u64::try_from(
        c.Timestamp()
            .map_err(|_| ())?
            .UniversalTime
            .checked_sub(UNIX_EPOCH_TICKS)
            .ok_or(())?,
    )
    .map_err(|_| ())?;
    let observed_at = SystemTime::UNIX_EPOCH
        .checked_add(Duration::new(
            ticks / 10_000_000,
            ((ticks % 10_000_000) * 100) as u32,
        ))
        .ok_or(())?;
    if source == FixSource::Unsupported {
        return Err(());
    }
    let point = c.Point().map_err(|_| ())?.Position().map_err(|_| ())?;
    Ok(PositionFix {
        latitude: point.Latitude,
        longitude: point.Longitude,
        accuracy_m: c.Accuracy().map_err(|_| ())?,
        observed_at,
        source,
    })
}
fn span(deadline: Instant) -> std::result::Result<TimeSpan, ()> {
    let duration = deadline.checked_duration_since(Instant::now()).ok_or(())?;
    let ticks = i64::try_from(duration.as_nanos() / 100).map_err(|_| ())?;
    if ticks <= 0 {
        return Err(());
    }
    Ok(TimeSpan { Duration: ticks })
}
fn main_call<R: Send + 'static>(
    window: &WebviewWindow,
    call: impl FnOnce() -> Result<R> + Send + 'static,
) -> Result<R> {
    let (tx, rx) = mpsc::sync_channel(1);
    window
        .app_handle()
        .run_on_main_thread(move || {
            let _ = tx.send(call());
        })
        .map_err(|_| ec::APP_WINDOW_UNAVAILABLE)?;
    rx.recv_timeout(UI_REPLY_LIMIT)
        .map_err(|_| ec::AI_TIMEOUT)?
}
fn remove_ui(id: &str) {
    let removed = UI_TASK.with(|slot| {
        let mut s = slot.borrow_mut();
        if s.as_ref().is_some_and(|t| t.id == id) {
            s.take()
        } else {
            None
        }
    });
    drop(removed);
}
fn schedule_remove(window: &WebviewWindow, id: String) {
    let _ = window
        .app_handle()
        .run_on_main_thread(move || remove_ui(&id));
}

impl P4LocationRuntime {
    fn tick(
        &self,
        window: &WebviewWindow,
        token: &str,
        id: &str,
        epoch: u64,
        guard: &Guard,
        begin: bool,
    ) -> Result<Progress> {
        guard()?;
        if !window.is_visible().unwrap_or(false) {
            return Err(ec::APP_WINDOW_UNAVAILABLE);
        }
        let accounts = window.app_handle().state::<Mutex<Accounts>>();
        let step = |s| self.advance(accounts.inner(), token, id, epoch, &**guard, s);
        if begin {
            if UI_TASK.with(|s| s.borrow().is_some()) {
                return Err(ec::AI_AUTHORIZATION_CHANGED);
            }
            let p = step(Step::Begin(window.is_focused().unwrap_or(false)))?;
            if !matches!(p, Progress::Pending(_)) {
                return Ok(p);
            }
            guard()?;
            // A real foreground user gesture is required immediately before
            // the first asynchronous access request, not just at preparation.
            if !window.is_focused().unwrap_or(false) {
                return Err(ec::APP_WINDOW_UNAVAILABLE);
            }
            let apartment = match Apartment::open() {
                Ok(a) => a,
                Err(()) => return step(Step::Failed(Status::Unavailable)),
            };
            let recheck = step(Step::Prompt)?;
            if !matches!(recheck, Progress::Pending(_)) {
                return Ok(recheck);
            }
            guard()?;
            let op = match Geolocator::RequestAccessAsync() {
                Ok(op) => op,
                Err(_) => return step(Step::Failed(Status::Unavailable)),
            };
            UI_TASK.with(|s| {
                *s.borrow_mut() = Some(UiTask {
                    id: id.to_owned(),
                    phase: OsPhase::Prompt(PromptOp(op)),
                    _apartment: apartment,
                })
            });
            return Ok(p);
        }
        // Don't hold a RefCell borrow or Accounts lock while touching WinRT.
        let mut task = UI_TASK
            .with(|slot| {
                let mut s = slot.borrow_mut();
                if s.as_ref().is_some_and(|t| t.id == id) {
                    s.take()
                } else {
                    None
                }
            })
            .ok_or(ec::AI_AUTHORIZATION_CHANGED)?;
        let progress = match &mut task.phase {
            OsPhase::Prompt(PromptOp(op)) => {
                let pending = step(Step::Prompt)?;
                if !matches!(pending, Progress::Pending(_)) {
                    return Ok(pending);
                }
                match op.Status() {
                    Ok(s) if s == AsyncStatus::Started => pending,
                    Ok(s) if s == AsyncStatus::Completed => {
                        let allowed = op.GetResults().map(access).unwrap_or(OsAccess::Unavailable);
                        let next = step(Step::Access(allowed))?;
                        let Progress::Pending(deadline) = next else {
                            return Ok(next);
                        };
                        guard()?;
                        let watch = match Watch::new() {
                            Ok(w) => w,
                            Err(()) => return step(Step::Failed(Status::Unavailable)),
                        };
                        let next = step(Step::Fix(watch.access()))?;
                        let Progress::Pending(till) = next else {
                            return Ok(next);
                        };
                        let timeout = match span(deadline.min(till)) {
                            Ok(t) => t,
                            Err(()) => return step(Step::Failed(Status::Timeout)),
                        };
                        guard()?;
                        let operation = match watch
                            .locator
                            .GetGeopositionAsyncWithAgeAndTimeout(TimeSpan { Duration: 0 }, timeout)
                        {
                            Ok(op) => op,
                            Err(_) => return step(Step::Failed(Status::Unavailable)),
                        };
                        task.phase = OsPhase::Fix(FixOp {
                            operation,
                            watch: Some(watch),
                        });
                        Progress::Pending(till)
                    }
                    _ => return step(Step::Failed(Status::Unavailable)),
                }
            }
            OsPhase::Fix(fix_op) => {
                let watch = fix_op.watch.as_ref().ok_or(ec::AI_AUTHORIZATION_CHANGED)?;
                let pending = step(Step::Fix(watch.access()))?;
                if !matches!(pending, Progress::Pending(_)) {
                    return Ok(pending);
                }
                match fix_op.operation.Status() {
                    Ok(s) if s == AsyncStatus::Started => pending,
                    Ok(s) if s == AsyncStatus::Completed => {
                        // Recheck permission and current task before extracting any
                        // coordinate and again when consuming the transient fix.
                        let checked = step(Step::Fix(watch.access()))?;
                        if !matches!(checked, Progress::Pending(_)) {
                            return Ok(checked);
                        }
                        guard()?;
                        let position = match fix_op.operation.GetResults() {
                            Ok(p) => p,
                            Err(_) => return step(Step::Failed(Status::Unavailable)),
                        };
                        let fix = match fix_value(&position) {
                            Ok(f) => f,
                            Err(()) => return step(Step::Failed(Status::UnsupportedVicinity)),
                        };
                        let result = step(Step::Position(watch.access(), fix, SystemTime::now()))?;
                        // Retain only the permission watcher until receipt
                        // validation. Drop the position, raw fix and completed
                        // IAsyncOperation immediately in this callback.
                        if matches!(
                            &result,
                            Progress::Complete(P4LocationProposal {
                                status: Status::Proposed,
                                ..
                            })
                        ) {
                            let watch = fix_op.watch.take().ok_or(ec::AI_AUTHORIZATION_CHANGED)?;
                            task.phase = OsPhase::Finished(watch);
                            UI_TASK.with(|s| *s.borrow_mut() = Some(task));
                            return Ok(result);
                        }
                        return Ok(result);
                    }
                    _ => return step(Step::Failed(Status::Unavailable)),
                }
            }
            OsPhase::Finished(_) => return Err(ec::AI_AUTHORIZATION_CHANGED),
        };
        UI_TASK.with(|s| *s.borrow_mut() = Some(task));
        Ok(progress)
    }

    /// Invoke only from a blocking worker. Its UI callbacks perform quick
    /// WinRT calls and status reads; the OS permission dialogue is asynchronous.
    pub fn run_windows(
        self: &Arc<Self>,
        window: WebviewWindow,
        token: String,
        ticket: String,
        epoch: u64,
        guard: Guard,
    ) -> Result<P4LocationProposal> {
        let result = (|| {
            let limit = Instant::now()
                .checked_add(TASK_LIMIT)
                .ok_or(ec::AI_TIMEOUT)?;
            let mut begin = true;
            loop {
                guard()?;
                if Instant::now() >= limit {
                    return Err(ec::AI_TIMEOUT);
                }
                let rt = Arc::clone(self);
                let win = window.clone();
                let t = token.clone();
                let id = ticket.clone();
                let g = guard.clone();
                let p = main_call(&window, move || rt.tick(&win, &t, &id, epoch, &g, begin))?;
                match p {
                    Progress::Pending(_) => {
                        begin = false;
                        thread::sleep(POLL_INTERVAL);
                    }
                    Progress::Complete(result) => return Ok(result),
                }
            }
        })();
        if result.is_err() {
            self.abort_matching(&ticket);
            schedule_remove(&window, ticket);
        } else {
            // If the async command or frontend disappears between workers,
            // retire this exact receipt and watcher without user activity.
            // No raw location survives the result; this watchdog retains only
            // task identity, never coordinates or OS position objects.
            let rt = Arc::clone(self);
            if thread::Builder::new()
                .name("hd-location-receipt".into())
                .spawn({
                    let w = window.clone();
                    let id = ticket.clone();
                    move || {
                        thread::sleep(RECEIPT_LIMIT);
                        rt.abort_matching(&id);
                        schedule_remove(&w, id);
                    }
                })
                .is_err()
            {
                self.abort_matching(&ticket);
                schedule_remove(&window, ticket);
                return Err(ec::INTERNAL_UNAVAILABLE);
            }
        }
        result
    }

    /// Invoke in a blocking worker after the first worker result. Checks any
    /// retained location permission watcher and the exact native task before
    /// handing only the city enum back to the WebView.
    pub fn finish_windows_delivery(
        self: &Arc<Self>,
        window: WebviewWindow,
        token: String,
        ticket: String,
        epoch: u64,
        proposal: P4LocationProposal,
        guard: Guard,
    ) -> Result<()> {
        let rt = Arc::clone(self);
        let w = window.clone();
        let id = ticket.clone();
        let result = main_call(&window, move || {
            guard()?;
            if !w.is_visible().unwrap_or(false) {
                return Err(ec::APP_WINDOW_UNAVAILABLE);
            }
            let permission_ok = if proposal.status == Status::Proposed {
                UI_TASK.with(|s|s.borrow().as_ref().is_some_and(|t|t.id==id&&matches!(&t.phase,OsPhase::Finished(watch) if watch.access()==OsAccess::Allowed)))
            } else {
                true
            };
            if !permission_ok {
                rt.abort_matching(&id);
                remove_ui(&id);
                return Err(ec::AI_AUTHORIZATION_CHANGED);
            }
            let accounts = w.app_handle().state::<Mutex<Accounts>>();
            let result =
                rt.validate_delivery(accounts.inner(), &token, &id, epoch, &proposal, &*guard);
            remove_ui(&id);
            result
        });
        if result.is_err() {
            self.abort_matching(&ticket);
            schedule_remove(&window, ticket);
        }
        result
    }
}
