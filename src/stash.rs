//! Values a mixin sets aside at one point of a game function and puts back at a later one.

use std::any::Any;
use std::cell::RefCell;
use std::collections::HashMap;

thread_local!(static STASH: RefCell<HashMap<&'static str, Box<dyn Any>>> = Default::default());

pub fn put<T: 'static>(key: &'static str, value: T) {
    STASH.with_borrow_mut(|stash| stash.insert(key, Box::new(value)));
}

pub fn take<T: 'static>(key: &'static str) -> Option<T> {
    STASH.with_borrow_mut(|stash| stash.remove(key)).and_then(|value| value.downcast().ok()).map(|value| *value)
}

/// A copy of a value that stays.
pub fn peek<T: 'static + Clone>(key: &'static str) -> Option<T> {
    STASH.with_borrow(|stash| stash.get(key).and_then(|value| value.downcast_ref().cloned()))
}

#[repr(C)]
struct Tm {
    sec: i32,
    min: i32,
    hour: i32,
    day: i32,
    month: i32,
    year: i32,
    wday: i32,
    yday: i32,
    isdst: i32,
    gmtoff: i64,
    zone: *const u8,
}

#[cfg(not(windows))]
unsafe extern "C" {
    fn localtime_r(time: *const i64, out: *mut Tm) -> *mut Tm;
}
// Windows has the same call with the arguments the other way round; it fills the nine numbers at the start of `Tm`.
#[cfg(windows)]
unsafe extern "C" {
    fn _localtime64_s(out: *mut Tm, time: *const i64) -> i32;
}
#[cfg(windows)]
unsafe fn localtime_r(time: *const i64, out: *mut Tm) -> *mut Tm {
    // SAFETY: the caller passes valid pointers.
    if unsafe { _localtime64_s(out, time) } == 0 { out } else { std::ptr::null_mut() }
}

/// `yyyy-MM-dd HH:mm:ss` in the local time zone.
pub fn local_time(at: std::time::SystemTime) -> String {
    let secs = at.duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs() as i64;
    let mut tm = Tm { sec: 0, min: 0, hour: 0, day: 1, month: 0, year: 70, wday: 0, yday: 0, isdst: 0, gmtoff: 0, zone: std::ptr::null() };
    // SAFETY: `Tm` is the C `struct tm` of macOS and Linux, and both pointers are valid.
    unsafe { localtime_r(&secs, &mut tm) };
    format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", tm.year + 1900, tm.month + 1, tm.day, tm.hour, tm.min, tm.sec)
}
