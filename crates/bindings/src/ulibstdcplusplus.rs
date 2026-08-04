//! ## µlibstdc++
//!
//! This module contains some minimal implementations of the MSVC/STL symbols required by
//! WebViewLoader2Static.lib. Because these never cross any boundaries, it is safe to provide a
//! custom small implementation without needing to link a whole C++ standard library.
//! The functions use specific (mostly reserved) MSVC name mangling and should never collide with
//! any user-defined symbols. This module is only included on non-MSVC based targets.

use std::{
    alloc::Layout,
    ffi::{c_double, c_int, c_long, c_void},
};

use ctor::ctor;

use windows::Win32::System::Performance::QueryPerformanceCounter;
use windows::Win32::System::SystemInformation::{GetSystemTimeAsFileTime, GetTickCount};
use windows::Win32::System::Threading::{GetCurrentProcess, SwitchToThread, TerminateProcess};
use windows::Win32::System::Threading::{GetCurrentProcessId, GetCurrentThreadId};

// External atomic functions provided by kernel32.dll
#[link(name = "kernel32", kind = "dylib")]
unsafe extern "C" {
    /// Does an interlocked compare and exchange.
    fn _InterlockedCompareExchange(
        destination: *mut c_long,
        exchange: c_long,
        comparand: c_long,
    ) -> c_long;
    /// Does an interlocked increment
    fn _InterlockedIncrement(lpAddend: *mut c_long) -> c_long;
}

/// A small aligned header which is used to store layout information just before a new allocation
#[repr(C, align(8))]
struct __STLAllocationHeader(Layout);

/// The std::nothrow_t type
#[repr(C, align(1))]
pub struct __STLNoThrowT(u8);

/// The global static nothrow instance
#[unsafe(export_name = "?nothrow@std@@3Unothrow_t@1@B")]
static __STL_NOTHROW: __STLNoThrowT = __STLNoThrowT(0);

/// The global static _Init_global_epoch, initialized to LONG_MIN
#[unsafe(export_name = "_Init_global_epoch")]
static mut __STL_INIT_GLOBAL_EPOCH: c_long = c_long::MIN;

/// The global static _Init_thread_epoch, initialized to LONG_MIN
#[unsafe(export_name = "_Init_thread_epoch")]
static mut __STL_INIT_THREAD_EPOCH: c_long = c_long::MIN;

/// The global static __security_cookie
#[unsafe(export_name = "__security_cookie")]
static mut __STL_SECURITY_COOKIE: usize = cfg_select! {
    target_pointer_width = "32" => 0xBB40E64E,
    target_pointer_width = "64" => 0x00002B992DDFA232,
    _ => unreachable!("Windows must always be 32 or 64-bit!"),
};

#[cfg(target_arch = "x86")]
/// The thread local storage array (__tls_array)
#[unsafe(no_mangle)]
static mut __STL_TLS_ARRAY: usize = 0x2C;

#[cfg(target_pointer_width = "32")]
// Creates the @__security_check_cookie@4 alias with proper stdcall decoration
std::arch::global_asm!(
    ".global \"__tls_array\"",
    ".set \"__tls_array\", ___STL_TLS_ARRAY"
);

/// void * __cdecl operator new[](unsigned __int{64/32})
/// >>> referenced by .\..\..\edge_embedded_browser\client\win\simple_string.cc:97
/// >>>               libwebview2_com_sys-b99237635c50742b.rlib(simple_string.obj):(public: bool __cdecl embedded_browser_webview::internal::SimpleString::Reserve(unsigned __int64))
#[cfg_attr(target_pointer_width = "32", unsafe(no_mangle))]
#[cfg_attr(target_pointer_width = "64", unsafe(export_name = "??_U@YAPEAX_K@Z"))]
extern "C" fn __stl_operator_new_array_sized(__s: usize) -> *mut c_void {
    // max_align_t: See https://github.com/microsoft/STL/blob/adf25f70db25f0db934d13811fcc1e4d40c44fd8/stl/inc/cstddef#L30
    // is a double
    let layout = Layout::from_size_align(
        __s + size_of::<__STLAllocationHeader>(),
        align_of::<c_double>(),
    )
    .unwrap();
    let alloc = match unsafe { std::alloc::alloc(layout) } {
        p if p.is_null() => {
            panic!("[STUB!] std::bad_alloc")
        }
        success => success,
    };
    let alloc_typed = alloc as *mut __STLAllocationHeader;
    unsafe { alloc_typed.write(__STLAllocationHeader(layout)) };
    unsafe { alloc.byte_add(size_of::<__STLAllocationHeader>()) as *mut _ }
}

#[cfg(target_pointer_width = "32")]
// Creates the @__security_check_cookie@4 alias with proper stdcall decoration
std::arch::global_asm!(
    ".global \"??_U@YAPAXI@Z\"",
    ".set \"??_U@YAPAXI@Z\", ___stl_operator_new_array_sized"
);

/// void * __cdecl operator new(unsigned __int{64/32}, struct std::nothrow_t const &)
/// >>> referenced by .\..\..\edge_embedded_browser\client\win\loader_impl.cc:1017
/// >>>               libwebview2_com_sys-b99237635c50742b.rlib(loader_impl.obj):(CreateCoreWebView2EnvironmentWithOptions)
#[cfg_attr(target_pointer_width = "32", unsafe(no_mangle))]
#[cfg_attr(
    target_pointer_width = "64",
    unsafe(export_name = "??2@YAPEAX_KAEBUnothrow_t@std@@@Z")
)]
extern "C" fn __stl_operator_new_sized_nothrow(
    __s: usize,
    __nt: *const __STLNoThrowT,
) -> *mut c_void {
    // max_align_t: See https://github.com/microsoft/STL/blob/adf25f70db25f0db934d13811fcc1e4d40c44fd8/stl/inc/cstddef#L30
    // is a double
    let layout = Layout::from_size_align(
        __s + size_of::<__STLAllocationHeader>(),
        align_of::<c_double>(),
    )
    .unwrap();
    let alloc = match unsafe { std::alloc::alloc(layout) } {
        p if p.is_null() => {
            panic!("[STUB!] std::bad_alloc")
        }
        success => success,
    };
    let alloc_typed = alloc as *mut __STLAllocationHeader;
    unsafe { alloc_typed.write(__STLAllocationHeader(layout)) };
    unsafe { alloc.byte_add(size_of::<__STLAllocationHeader>()) as *mut _ }
}

#[cfg(target_pointer_width = "32")]
// Creates the @__security_check_cookie@4 alias with proper stdcall decoration
std::arch::global_asm!(
    ".global \"??2@YAPAXIABUnothrow_t@std@@@Z\"",
    ".set \"??2@YAPAXIABUnothrow_t@std@@@Z\", ___stl_operator_new_sized_nothrow"
);

/// void __cdecl operator delete[](void *)
/// >>> referenced by .\..\..\edge_embedded_browser\client\win\simple_string.cc:117
/// >>>               libwebview2_com_sys-b99237635c50742b.rlib(simple_string.obj):(public: void __cdecl embedded_browser_webview::internal::SimpleString::Release(void))
/// >>> referenced by .\..\..\edge_embedded_browser\client\win\simple_string.cc:107
/// >>>               libwebview2_com_sys-b99237635c50742b.rlib(simple_string.obj):(public: bool __cdecl embedded_browser_webview::internal::SimpleString::Reserve(unsigned __int64))
#[cfg_attr(target_pointer_width = "32", unsafe(no_mangle))]
#[cfg_attr(target_pointer_width = "64", unsafe(export_name = "??_V@YAXPEAX@Z"))]
extern "C" fn __stl_operator_delete_array(__p: *mut c_void) {
    let layout_ptr =
        unsafe { __p.byte_sub(size_of::<__STLAllocationHeader>()) as *mut __STLAllocationHeader };
    let layout = unsafe { layout_ptr.read() };
    unsafe { std::alloc::dealloc(layout_ptr as *mut _, layout.0) };
}

#[cfg(target_pointer_width = "32")]
// Creates the @__security_check_cookie@4 alias with proper stdcall decoration
std::arch::global_asm!(
    ".global \"??_V@YAXPAX@Z\"",
    ".set \"??_V@YAXPAX@Z\", ___stl_operator_delete_array"
);

/// void __cdecl operator delete(void *, unsigned __int{64/32})
/// >>> referenced by .\..\..\edge_embedded_browser\client\win\loader_impl.cc:578
/// >>>               libwebview2_com_sys-b99237635c50742b.rlib(loader_impl.obj):(public: virtual void * __cdecl embedded_browser_webview::internal::`anonymous namespace'::WebViewEnvironmentCreatedRetryHandler::`scalar deleting dtor'(unsigned int))
#[cfg_attr(target_pointer_width = "32", unsafe(no_mangle))]
#[cfg_attr(target_pointer_width = "64", unsafe(export_name = "??3@YAXPEAX_K@Z"))]
extern "C" fn __stl_operator_delete_sized(__p: *mut c_void, __s: usize) {
    let layout_ptr =
        unsafe { __p.byte_sub(size_of::<__STLAllocationHeader>()) as *mut __STLAllocationHeader };
    let layout_old = unsafe { layout_ptr.read() };
    let layout = Layout::from_size_align(__s, layout_old.0.align()).unwrap();
    unsafe { std::alloc::dealloc(layout_ptr as *mut _, layout) };
}

#[cfg(target_pointer_width = "32")]
// Creates the @__security_check_cookie@4 alias with proper stdcall decoration
std::arch::global_asm!(
    ".global \"??3@YAXPAXI@Z\"",
    ".set \"??3@YAXPAXI@Z\", ___stl_operator_delete_sized"
);

/// ADAPTED FROM ReactOS (threadSafeInit.c), licensed under CC0-1.0.
///
/// This function tries to acquire a lock on the initialization for the static
/// variable by changing the value saved in *ptss to -1. If *ptss is 0, the
/// variable was not initialized yet and the function tries to set it to -1.
/// If that succeeds, the function will return. If the value is already -1,
/// another thread is in the process of doing the initialization and we
/// wait for it. If it is any other value the initialization is complete.
/// After returning the compiler generated code will check the value:
/// if it is -1 it will continue with the initialization, otherwise the
/// initialization must be complete and will be skipped.
///
/// _Init_thread_header
/// >>> referenced by .\..\..\edge_embedded_browser\client\win\loader_impl.cc:622
/// >>>               libwebview2_com_sys-b99237635c50742b.rlib(loader_impl.obj):(__int64 (__cdecl * __cdecl embedded_browser_webview::internal::`anonymous namespace'::ResolveVersionInfoFunction(char const *))(void))
/// >>> referenced by .\..\..\edge_embedded_browser\client\win\loader_impl.cc:943
/// >>>               libwebview2_com_sys-b99237635c50742b.rlib(loader_impl.obj):(long __cdecl embedded_browser_webview::internal::FindInstalledClientDllInChannelSearchOrder(struct embedded_browser_webview::internal::WEBVIEW2_ENVIRONMENT_PARAMS const &, class embedded_browser_webview::internal::SimpleString *, class embedded_browser_webview::internal::SimpleString *, class embedded_browser_webview::internal::SimpleString *))
/// >>> referenced by .\..\..\edge_embedded_browser\client\win\loader_impl.cc:943
/// >>>               libwebview2_com_sys-b99237635c50742b.rlib(loader_impl.obj):(long __cdecl embedded_browser_webview::internal::FindInstalledClientDllInChannelSearchOrder(struct embedded_browser_webview::internal::WEBVIEW2_ENVIRONMENT_PARAMS const &, class embedded_browser_webview::internal::SimpleString *, class embedded_browser_webview::internal::SimpleString *, class embedded_browser_webview::internal::SimpleString *))
/// >>> referenced 4 more times
#[unsafe(no_mangle)]
extern "C" fn _Init_thread_header(ptss: *mut c_int) {
    loop {
        // Try to acquire the first initialization lock
        let old_tss = unsafe { _InterlockedCompareExchange(ptss as *mut _, -1, 0) };
        if old_tss == -1 {
            // Busy, wait for the other thread to do the initialization
            unsafe { SwitchToThread().as_bool() };
            continue;
        }
        // Either we acquired the lock and the caller will do the initializaion
        // or the initialization is complete and the caller will skip it
        break;
    }
}

/// ADAPTED FROM ReactOS (threadSafeInit.c), licensed under CC0-1.0.
///
/// _Init_thread_footer
/// >>> referenced by .\..\..\edge_embedded_browser\client\win\loader_impl.cc:622
/// >>>               libwebview2_com_sys-b99237635c50742b.rlib(loader_impl.obj):(__int64 (__cdecl * __cdecl embedded_browser_webview::internal::`anonymous namespace'::ResolveVersionInfoFunction(char const *))(void))
/// >>> referenced by .\..\..\edge_embedded_browser\client\win\loader_impl.cc:943
/// >>>               libwebview2_com_sys-b99237635c50742b.rlib(loader_impl.obj):(long __cdecl embedded_browser_webview::internal::FindInstalledClientDllInChannelSearchOrder(struct embedded_browser_webview::internal::WEBVIEW2_ENVIRONMENT_PARAMS const &, class embedded_browser_webview::internal::SimpleString *, class embedded_browser_webview::internal::SimpleString *, class embedded_browser_webview::internal::SimpleString *))
/// >>> referenced by .\..\..\edge_embedded_browser\client\win\loader_impl.cc:943
/// >>>               libwebview2_com_sys-b99237635c50742b.rlib(loader_impl.obj):(long __cdecl embedded_browser_webview::internal::FindInstalledClientDllInChannelSearchOrder(struct embedded_browser_webview::internal::WEBVIEW2_ENVIRONMENT_PARAMS const &, class embedded_browser_webview::internal::SimpleString *, class embedded_browser_webview::internal::SimpleString *, class embedded_browser_webview::internal::SimpleString *))
/// >>> referenced 4 more times
#[unsafe(no_mangle)]
extern "C" fn _Init_thread_footer(ptss: *mut c_int) {
    /* Initialization is complete */
    unsafe { *ptss = _InterlockedIncrement(&raw mut __STL_INIT_GLOBAL_EPOCH) as _ };
}

/// Checks the integrity of the passed stack cookie and terminates on mismatch
#[unsafe(naked)]
#[unsafe(no_mangle)]
extern "C" fn __security_check_cookie(__c: usize) {
    cfg_select! {
        target_arch = "x86" => {
            core::arch::naked_asm!(
                "push eax",
                "mov eax, dword ptr [{cookie}]",
                "cmp dword ptr [esp + 8], eax",
                "pop eax",
                "jne 1f",
                "ret",
                "1:",
                "jmp {fail}",
                cookie = sym __STL_SECURITY_COOKIE,
                fail = sym __report_gsfailure,
            )
        },
        target_arch = "x86_64" => {
            core::arch::naked_asm!(
                "cmp rcx, qword ptr [{cookie}]",
                "jne 1f",
                "ret",
                "1:",
                "jmp {fail}",
                cookie = sym __STL_SECURITY_COOKIE,
                fail = sym __report_gsfailure,
            )
        },
        target_arch = "aarch64" => {
            core::arch::naked_asm!(
                "adrp x1, {cookie}",
                "ldr x1, [x1, :lo12:{cookie}]",
                "cmp x0, x1",
                "b.ne 1f",
                "ret",
                "1:",
                "b {fail}",
                cookie = sym __STL_SECURITY_COOKIE,
                fail = sym __report_gsfailure,
            )
        }
    }
}

#[cfg(target_pointer_width = "32")]
// Creates the @__security_check_cookie@4 alias with proper stdcall decoration
std::arch::global_asm!(
    ".global @__security_check_cookie@4",
    ".set @__security_check_cookie@4, ___security_check_cookie"
);

/// Fastfail function which exits the program (called by __security_check_cookie) on mismatch
#[unsafe(no_mangle)]
extern "C" fn __report_gsfailure() -> ! {
    // No debugging / exception support, immeadiate crash
    // 0xC0000409L == STATUS_STACK_BUFFER_OVERRUN
    unsafe {
        TerminateProcess(GetCurrentProcess(), 0xC0000409).unwrap();
    }
    unreachable!("Terminated or panicked!")
}

/// CRT routine for initializing the stack cookie to a random value (runs once on startup)
#[unsafe(no_mangle)]
#[ctor(unsafe)]
extern "C" fn __security_init_cookie() {
    let current_cookie = unsafe { __STL_SECURITY_COOKIE };

    if current_cookie != unsafe { __STL_SECURITY_COOKIE } {
        return;
    }

    let file_time = unsafe { GetSystemTimeAsFileTime() };

    let mut cookie: usize =
        ((file_time.dwHighDateTime as u64) << 32 | file_time.dwLowDateTime as u64) as usize;

    unsafe {
        cookie ^= GetCurrentProcessId() as usize;
        cookie ^= GetCurrentThreadId() as usize;
        cookie ^= GetTickCount() as usize;

        let mut perf_counter = 0i64;
        QueryPerformanceCounter(&mut perf_counter).ok();

        cookie ^= perf_counter as usize;
    }

    // Match MSVC Win64 behavior: clear the high 16 bits.
    cookie &= usize::MAX >> 16;

    if cookie == unsafe { __STL_SECURITY_COOKIE } {
        cookie = unsafe { __STL_SECURITY_COOKIE } + 1;
    }

    unsafe {
        __STL_SECURITY_COOKIE = cookie;
    }
}
