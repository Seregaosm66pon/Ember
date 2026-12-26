//! Ask Windows to enforce a resident-memory ceiling on Ember alone.
//! Other processes (including the user's browser) retain their own settings.
use windows_sys::Win32::System::{
    Memory::{
        GetProcessWorkingSetSizeEx, QUOTA_LIMITS_HARDWS_MAX_ENABLE, SetProcessWorkingSetSizeEx,
    },
    Threading::GetCurrentProcess,
};

// Leave headroom below 200 decimal MB. Use an integral number of 4 KiB pages.
pub const TARGET: usize = 192_000_000 / 4096 * 4096;

fn settings() -> Option<(usize, usize, u32)> {
    let (mut min, mut max, mut flags) = (0, 0, 0);
    // SAFETY: the pseudo-handle is valid for this process. All three outputs
    // point to initialized, writable variables of the API's declared sizes.
    let ok =
        unsafe { GetProcessWorkingSetSizeEx(GetCurrentProcess(), &mut min, &mut max, &mut flags) };
    (ok != 0).then_some((min, max, flags))
}

pub fn apply() -> bool {
    let Some((minimum, maximum, flags)) = settings() else {
        return false;
    };
    if flags & QUOTA_LIMITS_HARDWS_MAX_ENABLE != 0 && maximum <= TARGET {
        return true;
    }
    if minimum > TARGET {
        return false;
    }
    // SAFETY: this changes only our process. Preserve its minimum and leave
    // unrelated quotas alone. No periodic trimming or allocation failures.
    unsafe {
        SetProcessWorkingSetSizeEx(
            GetCurrentProcess(),
            minimum,
            TARGET,
            QUOTA_LIMITS_HARDWS_MAX_ENABLE,
        ) != 0
    }
}

#[cfg(feature = "preview")]
pub fn enforced() -> bool {
    settings()
        .is_some_and(|(_, max, flags)| flags & QUOTA_LIMITS_HARDWS_MAX_ENABLE != 0 && max <= TARGET)
}
