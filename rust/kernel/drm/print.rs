// SPDX-License-Identifier: GPL-2.0 OR MIT

//! DRM printer.
//!
//! C header: [`include/drm/drm_print.h`](srctree/include/drm/drm_print.h)

use crate::{
    bindings,
    fmt,
    str::CStrExt as _,
    types::{
        NotThreadSafe,
        Opaque, //
    }, //
};

/// A wrapper around a C `struct drm_printer`.
///
/// DRM uses printers to send output to different sinks (a `seq_file`, the kernel log, a
/// devcoredump, ...) through one interface. Use [`drm_print!`](crate::drm_print) to write to one.
///
/// # Invariants
///
/// `self.inner` is a valid `struct drm_printer`, which is only used from the current thread.
#[repr(transparent)]
pub struct Printer {
    inner: Opaque<bindings::drm_printer>,
    _not_send: NotThreadSafe,
}

impl Printer {
    /// Creates a new [`Printer`] from a raw pointer.
    ///
    /// # Safety
    ///
    /// The caller must ensure that for the duration of `'a`:
    /// * `ptr` points at a valid `struct drm_printer`, and
    /// * the `struct drm_printer` is not accessed from any other thread.
    pub unsafe fn from_raw<'a>(ptr: *mut bindings::drm_printer) -> &'a Printer {
        // SAFETY: The caller ensures that the pointer is valid for `'a` and only used on this
        // thread.
        //
        // CAST: `Printer` is a transparent wrapper around `struct drm_printer`.
        unsafe { &*ptr.cast() }
    }

    /// Returns the raw pointer to the `struct drm_printer`.
    pub fn as_raw(&self) -> *mut bindings::drm_printer {
        self.inner.get()
    }

    /// Used by the [`drm_print!`](crate::drm_print) macro.
    #[inline]
    pub fn call_printf(&self, args: fmt::Arguments<'_>) {
        // SAFETY:
        // - `self.as_raw()` is valid by the type invariants.
        // - Passing a void pointer to `Arguments` is valid for `%pA`.
        unsafe {
            bindings::drm_printf(
                self.as_raw(),
                c"%pA".as_char_ptr(),
                core::ptr::from_ref(&args).cast::<crate::ffi::c_void>(),
            );
        }
    }
}

/// Write to a [`Printer`] with the ordinary Rust formatting syntax.
///
/// # Examples
///
/// ```ignore
/// kernel::drm_print!(p, "drm-engine-render:\t{} ns\n", busy_ns);
/// ```
#[macro_export]
macro_rules! drm_print {
    ($p:expr, $($arg:tt)+) => (
        $p.call_printf($crate::prelude::fmt!($($arg)+))
    );
}
