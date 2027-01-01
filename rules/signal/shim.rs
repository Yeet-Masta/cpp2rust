// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

use crate::thread::{is_blocked, run_handler_in_turn, runtime_static};
use crate::{
    AnyPtr, FnPtr, Ptr, cpp2rust_errno, cpp2rust_errno_unsafe, defer_signal, is_accessing,
    use_handlers, without_foreign_turn, without_turn,
};

// The first is that of no signal.
const SIGNALS: usize = 65;
// The handlers that aren't functions.
const DEFAULT: usize = libc::SIG_DFL;
const IGNORE: usize = libc::SIG_IGN;

// The functions of the program don't have the ABI of C. The kernel calls one of
// the runtime for them, which finds them in a table.

trait HandlerTable {
    // The function for the kernel.
    const RUN: extern "C" fn(i32);
    const RUN_INFO: extern "C" fn(i32, *mut libc::siginfo_t, *mut libc::c_void);
    type Handler: Clone;

    fn address(handler: &Self::Handler) -> usize;
    fn from_address(address: usize) -> Self::Handler;
    fn swap(signal: i32, handler: Self::Handler) -> Self::Handler;
}

struct UnsafeTable;
struct SafeTable;

type UnsafeHandler = Option<unsafe fn(i32)>;
type Handler = FnPtr<fn(i32)>;

static HANDLERS: [AtomicUsize; SIGNALS] = [const { AtomicUsize::new(DEFAULT) }; SIGNALS];

extern "C" fn run_unsafe(signal: i32) {
    let handler = HANDLERS[signal as usize].load(SeqCst);
    if handler != DEFAULT && handler != IGNORE {
        unsafe { UnsafeTable::from_address(handler).expect("a function")(signal) };
    }
}

impl HandlerTable for UnsafeTable {
    const RUN: extern "C" fn(i32) = run_unsafe;
    const RUN_INFO: extern "C" fn(i32, *mut libc::siginfo_t, *mut libc::c_void) = run_info_unsafe;
    type Handler = UnsafeHandler;

    fn address(handler: &UnsafeHandler) -> usize {
        unsafe { std::mem::transmute(*handler) }
    }

    fn from_address(address: usize) -> UnsafeHandler {
        unsafe { std::mem::transmute(address) }
    }

    fn swap(signal: i32, handler: UnsafeHandler) -> UnsafeHandler {
        Self::from_address(HANDLERS[signal as usize].swap(Self::address(&handler), SeqCst))
    }
}

runtime_static! {
    static FUNCTIONS: RefCell<HashMap<i32, Handler>> = RefCell::default();
}

// Runs in the turn of the thread. As in any signal handler, it is an error to
// access an object that is being written, unless it is volatile or atomic.
extern "C" fn run_safe(signal: i32) {
    run_after_access(signal, move || {
        let handler = FUNCTIONS.with(|functions| functions.borrow().get(&signal).cloned());
        if let Some(handler) = handler {
            handler.call(signal);
        }
    });
}

fn run_after_access(signal: i32, handler: impl FnOnce() + 'static) {
    if is_blocked() {
        run_handler_in_turn(handler);
        return;
    }
    if !is_accessing() {
        handler();
        return;
    }
    without_signals(|| {
        defer_signal(
            signal,
            Box::new(move || {
                let _blocked = BlockedSignals::new(1 << (signal - 1));
                handler();
            }),
        );
    });
}

pub fn without_signals<R>(f: impl FnOnce() -> R) -> R {
    let _blocked = BlockedSignals::new(u64::MAX);
    f()
}

impl HandlerTable for SafeTable {
    const RUN: extern "C" fn(i32) = run_safe;
    const RUN_INFO: extern "C" fn(i32, *mut libc::siginfo_t, *mut libc::c_void) = run_info_safe;
    type Handler = Handler;

    fn address(handler: &Handler) -> usize {
        handler.to_int()
    }

    fn from_address(address: usize) -> Handler {
        FnPtr::from_int(address)
    }

    fn swap(signal: i32, handler: Handler) -> Handler {
        FUNCTIONS
            .with(|functions| functions.borrow_mut().insert(signal, handler))
            .unwrap_or_else(FnPtr::null)
    }
}

fn to_mask(set: &libc::sigset_t) -> u64 {
    // The first word, as in the kernel.
    unsafe { std::ptr::from_ref(set).cast::<u64>().read() }
}

fn from_mask(mask: u64) -> libc::sigset_t {
    unsafe {
        let mut set = std::mem::zeroed::<libc::sigset_t>();
        std::ptr::from_mut(&mut set).cast::<u64>().write(mask);
        set
    }
}

fn last_error() -> i32 {
    std::io::Error::last_os_error().raw_os_error().unwrap_or(0)
}

// The signals that a thread doesn't handle while this exists.
struct BlockedSignals(libc::sigset_t);

impl BlockedSignals {
    fn new(mask: u64) -> Self {
        BlockedSignals(change_mask(libc::SIG_BLOCK, Some(mask)).0)
    }
}

impl Drop for BlockedSignals {
    fn drop(&mut self) {
        change_mask(libc::SIG_SETMASK, Some(to_mask(&self.0)));
    }
}

// Returns the previous mask, and the error.
fn change_mask(how: i32, mask: Option<u64>) -> (libc::sigset_t, i32) {
    let mut old = from_mask(0);
    let new = mask.map(from_mask);
    let new = new.as_ref().map_or(std::ptr::null(), std::ptr::from_ref);
    let error = unsafe { libc::pthread_sigmask(how, new, &mut old) };
    (old, error)
}

struct Action<H> {
    handler: H,
    flags: i32,
    mask: u64,
}

// Returns the previous action. With SA_SIGINFO there is no handler, see
// set_siginfo_handler.
fn change_action<T: HandlerTable>(
    signal: i32,
    action: Option<Action<T::Handler>>,
) -> Result<Action<T::Handler>, i32> {
    // No signal is handled while the table is written.
    let _blocked = BlockedSignals::new(u64::MAX);
    let run = T::RUN as usize;
    let mut old = unsafe { std::mem::zeroed::<libc::sigaction>() };
    let mut old_function = T::from_address(DEFAULT);
    let result = if let Some(action) = &action {
        use_handlers();
        let address = T::address(&action.handler);
        let with_info = action.flags & libc::SA_SIGINFO != 0;
        let is_function = !with_info && address != DEFAULT && address != IGNORE;
        let in_range = (1..SIGNALS as i32).contains(&signal);
        if in_range {
            old_function = T::swap(signal, action.handler.clone());
        }
        let mut new = unsafe { std::mem::zeroed::<libc::sigaction>() };
        new.sa_sigaction = if with_info {
            T::RUN_INFO as usize
        } else if is_function {
            run
        } else {
            address
        };
        new.sa_flags = action.flags;
        new.sa_mask = from_mask(action.mask);
        let result = unsafe { libc::sigaction(signal, &new, &mut old) };
        if result != 0 && in_range {
            T::swap(signal, old_function.clone());
        }
        result
    } else {
        let result = unsafe { libc::sigaction(signal, std::ptr::null(), &mut old) };
        if result == 0 {
            old_function = T::swap(signal, old_function);
            T::swap(signal, old_function.clone());
        }
        result
    };
    if result != 0 {
        return Err(last_error());
    }
    Ok(Action {
        handler: if old.sa_sigaction == run {
            old_function
        } else if old.sa_sigaction == T::RUN_INFO as usize {
            T::from_address(DEFAULT)
        } else {
            T::from_address(old.sa_sigaction)
        },
        flags: old.sa_flags,
        mask: to_mask(&old.sa_mask),
    })
}

fn set_handler<T: HandlerTable>(signal: i32, handler: T::Handler) -> Result<T::Handler, i32> {
    if T::address(&handler) == libc::SIG_ERR {
        return Err(libc::EINVAL);
    }
    let mask = match signal {
        1..=64 => 1 << (signal - 1),
        _ => 0,
    };
    change_action::<T>(
        signal,
        Some(Action {
            handler,
            flags: libc::SA_RESTART,
            mask,
        }),
    )
    .map(|old| old.handler)
}

/// # Safety
/// The handler only does what a signal handler may do.
pub unsafe fn set_signal_handler_unsafe(signal: i32, handler: UnsafeHandler) -> UnsafeHandler {
    set_handler::<UnsafeTable>(signal, handler).unwrap_or_else(|error| {
        unsafe { *cpp2rust_errno_unsafe() = error };
        UnsafeTable::from_address(libc::SIG_ERR)
    })
}

pub fn set_signal_handler(signal: i32, handler: Handler) -> Handler {
    set_handler::<SafeTable>(signal, handler).unwrap_or_else(|error| {
        cpp2rust_errno().write(error);
        FnPtr::from_int(libc::SIG_ERR)
    })
}

/// # Safety
/// The pointers are valid, and the handler only does what one may do.
pub unsafe fn set_signal_action_unsafe(
    signal: i32,
    how: i32,
    handler: UnsafeHandler,
    flags: *mut i32,
    mask: *mut u64,
    error: *mut i32,
) -> UnsafeHandler {
    unsafe {
        let new = (how == 1).then(|| Action {
            handler,
            flags: *flags,
            mask: *mask,
        });
        match change_action::<UnsafeTable>(signal, new) {
            Ok(old) => {
                *flags = old.flags;
                *mask = old.mask;
                old.handler
            }
            Err(e) => {
                *error = e;
                None
            }
        }
    }
}

pub fn set_signal_action(
    signal: i32,
    how: i32,
    handler: Handler,
    flags: Ptr<i32>,
    mask: Ptr<u64>,
    error: Ptr<i32>,
) -> Handler {
    let new = (how == 1).then(|| Action {
        handler,
        flags: flags.read(),
        mask: mask.read(),
    });
    match change_action::<SafeTable>(signal, new) {
        Ok(old) => {
            flags.write(old.flags);
            mask.write(old.mask);
            old.handler
        }
        Err(e) => {
            error.write(e);
            FnPtr::null()
        }
    }
}

type UnsafeInfoHandler = Option<unsafe fn(i32, i32, i32, i32, u32, i32, i64, i32, u64)>;
type InfoHandler = FnPtr<fn(i32, i32, i32, i32, u32, i32, i64, i32, u64)>;

static INFO_HANDLER: AtomicUsize = AtomicUsize::new(0);

runtime_static! {
    static INFO_FUNCTION: RefCell<Option<InfoHandler>> = RefCell::new(None);
}

struct Info {
    code: i32,
    error: i32,
    pid: i32,
    uid: u32,
    status: i32,
    band: i64,
    fd: i32,
    // The address, or the value given to sigqueue.
    value: u64,
}

impl Info {
    fn new(signal: i32, info: *const libc::siginfo_t) -> Self {
        // The members of the union start at this offset.
        let fields = unsafe { info.cast::<u64>().add(2) };
        let word = |i: usize| unsafe { fields.add(i).read() };
        let info = unsafe { &*info };
        let is_fault = info.si_code > 0
            && matches!(
                signal,
                libc::SIGILL | libc::SIGFPE | libc::SIGSEGV | libc::SIGBUS | libc::SIGTRAP
            );
        let is_child = signal == libc::SIGCHLD;
        let is_poll = signal == libc::SIGPOLL && info.si_code > 0;
        let has_process = !is_fault && !is_poll;
        Info {
            code: info.si_code,
            error: info.si_errno,
            pid: if has_process { word(0) as i32 } else { 0 },
            uid: if has_process {
                (word(0) >> 32) as u32
            } else {
                0
            },
            status: if is_child { word(1) as i32 } else { 0 },
            band: if is_poll { word(0) as i64 } else { 0 },
            fd: if is_poll { word(1) as i32 } else { 0 },
            value: if is_fault {
                word(0)
            } else if is_child {
                0
            } else {
                word(1)
            },
        }
    }
}

extern "C" fn run_info_unsafe(signal: i32, info: *mut libc::siginfo_t, _: *mut libc::c_void) {
    let handler = INFO_HANDLER.load(SeqCst);
    let handler = unsafe { std::mem::transmute::<usize, UnsafeInfoHandler>(handler) };
    if let Some(handler) = handler {
        let i = Info::new(signal, info);
        unsafe {
            handler(
                signal, i.code, i.error, i.pid, i.uid, i.status, i.band, i.fd, i.value,
            )
        };
    }
}

extern "C" fn run_info_safe(signal: i32, info: *mut libc::siginfo_t, _: *mut libc::c_void) {
    let i = Info::new(signal, info);
    run_after_access(signal, move || {
        if let Some(handler) = INFO_FUNCTION.with(|handler| handler.borrow().clone()) {
            handler.call(
                signal, i.code, i.error, i.pid, i.uid, i.status, i.band, i.fd, i.value,
            )
        }
    });
}

/// # Safety
/// The handler only does what a signal handler may do.
pub unsafe fn set_siginfo_handler_unsafe(handler: UnsafeInfoHandler) {
    let handler = unsafe { std::mem::transmute::<UnsafeInfoHandler, usize>(handler) };
    INFO_HANDLER.store(handler, SeqCst);
}

pub fn set_siginfo_handler(handler: InfoHandler) {
    let _blocked = BlockedSignals::new(u64::MAX);
    INFO_FUNCTION.with(|function| function.replace(Some(handler)));
}

// The previous mask and the error. Doesn't change it if how is -1.
pub fn signal_mask(how: i32, set: u64) -> (u64, i32) {
    let (old, error) = change_mask(how.max(0), (how != -1).then_some(set));
    (to_mask(&old), error)
}

pub fn pending_signals() -> u64 {
    let mut set = from_mask(0);
    unsafe { libc::sigpending(&mut set) };
    to_mask(&set)
}

pub fn suspend_until_signal(mask: u64) -> i32 {
    without_turn(|| unsafe { libc::sigsuspend(&from_mask(mask)) })
}

// The signal and the error.
pub fn wait_for_signal(mask: u64) -> (i32, i32) {
    let mut signal = 0;
    let error = without_turn(|| unsafe { libc::sigwait(&from_mask(mask), &mut signal) });
    (signal, error)
}

/// Waits for one of the signals, for ever if the time is negative. Gives the
/// arguments of a handler with SA_SIGINFO, and the signal or -1.
pub fn wait_for_signal_info(mask: u64, sec: i64, nsec: i64) -> ([i64; 8], i32) {
    let mut info = unsafe { std::mem::zeroed::<libc::siginfo_t>() };
    let time = libc::timespec {
        tv_sec: sec as _,
        tv_nsec: nsec as _,
    };
    let time = if sec < 0 {
        std::ptr::null()
    } else {
        std::ptr::from_ref(&time)
    };
    let signal = unsafe { libc::sigtimedwait(&from_mask(mask), &mut info, time) };
    let i = Info::new(signal, &info);
    let fields = [
        i.code.into(),
        i.error.into(),
        i.pid.into(),
        i.uid.into(),
        i.status.into(),
        i.band,
        i.fd.into(),
        i.value as i64,
    ];
    (fields, signal)
}

pub fn queue_signal(process: libc::pid_t, signal: i32, value: u64) -> i32 {
    let value = libc::sigval {
        sival_ptr: std::ptr::without_provenance_mut(value as usize),
    };
    unsafe { libc::sigqueue(process, signal, value) }
}

pub(crate) fn with_mask<R>(mask: Option<u64>, f: impl FnOnce(*const libc::sigset_t) -> R) -> R {
    let mask = mask.map(from_mask);
    f(mask.as_ref().map_or(std::ptr::null(), std::ptr::from_ref))
}

// Calls the handler of the program, unless the kernel has to do more than that,
// so that a longjmp can leave it.
fn raise<T: HandlerTable>(signal: i32, call: impl FnOnce(T::Handler)) -> i32 {
    let blocked = to_mask(&change_mask(0, None).0);
    if (1..SIGNALS as i32).contains(&signal)
        && blocked & (1 << (signal - 1)) == 0
        && let Ok(action) = change_action::<T>(signal, None)
        && !matches!(T::address(&action.handler), DEFAULT | IGNORE)
        && action.flags & (libc::SA_RESETHAND | libc::SA_ONSTACK) == 0
    {
        let own = if action.flags & libc::SA_NODEFER == 0 {
            1 << (signal - 1)
        } else {
            0
        };
        let _blocked = BlockedSignals::new(action.mask | own);
        call(action.handler);
        return 0;
    }
    unsafe { libc::raise(signal) }
}

/// # Safety
/// The handler can run now.
pub unsafe fn raise_signal_unsafe(signal: i32) -> i32 {
    raise::<UnsafeTable>(signal, |handler| unsafe {
        handler.expect("a function")(signal)
    })
}

/// The functions of the unsafe model that take a set of signals.
pub mod unsafe_signal {
    use super::with_mask;

    /// # Safety
    /// Same contract as C's `ppoll`.
    #[cfg(target_os = "linux")]
    pub unsafe fn ppoll(
        fds: *mut libc::pollfd,
        count: u64,
        time: *const libc::timespec,
        mask: Option<u64>,
    ) -> i32 {
        with_mask(mask, |mask| unsafe { libc::ppoll(fds, count, time, mask) })
    }

    /// # Safety
    /// Same contract as C's `pselect`.
    pub unsafe fn pselect(
        count: i32,
        sets: [*mut libc::fd_set; 3],
        time: *const libc::timespec,
        mask: Option<u64>,
    ) -> i32 {
        let [read, write, except] = sets;
        with_mask(mask, |mask| unsafe {
            libc::pselect(count, read, write, except, time, mask)
        })
    }
}

pub fn raise_signal(signal: i32) -> i32 {
    raise::<SafeTable>(signal, |handler| handler.call(signal))
}

// Functions of the refcount model, whose errno isn't the one of C.

pub fn send_signal(process: libc::pid_t, signal: i32) -> i32 {
    without_foreign_turn(|| unsafe { libc::kill(process, signal) })
}

pub fn send_signal_to_group(group: libc::pid_t, signal: i32) -> i32 {
    without_foreign_turn(|| unsafe { libc::killpg(group, signal) })
}

pub fn wait_until_signal(mask: Option<u64>) -> i32 {
    without_foreign_turn(|| match mask {
        Some(mask) => unsafe { libc::sigsuspend(&from_mask(mask)) },
        None => pause(),
    })
}

// A signal ends these.
unsafe extern "C" {
    pub safe fn sleep(seconds: u32) -> u32;
    pub safe fn alarm(seconds: u32) -> u32;
    pub safe fn pause() -> i32;
}

crate::thread::runtime_static! {
    // By the number of the thread.
    static STACKS: std::cell::RefCell<std::collections::BTreeMap<u64, (AnyPtr, i32, u64)>> =
        std::cell::RefCell::default();
}

/// Keeps the stack, but a handler runs on that of its thread.
pub fn c_sigaltstack(
    new: Option<(AnyPtr, i32, u64)>,
    old: Ptr<AnyPtr>,
    old_flags: Ptr<i32>,
    old_size: Ptr<u64>,
) -> i32 {
    let none = || (AnyPtr::default(), libc::SS_DISABLE, 0);
    let previous = STACKS.with_borrow(|stacks| stacks.get(&crate::thread_id()).cloned());
    if let Some((stack, flags, size)) = new {
        let is_disabled = match flags {
            0 | libc::SS_ONSTACK => false,
            libc::SS_DISABLE => true,
            _ => {
                crate::cpp2rust_errno().write(libc::EINVAL);
                return -1;
            }
        };
        if !is_disabled && size < libc::MINSIGSTKSZ as u64 {
            crate::cpp2rust_errno().write(libc::ENOMEM);
            return -1;
        }
        let new = if is_disabled {
            none()
        } else {
            (stack, 0, size)
        };
        STACKS.with_borrow_mut(|stacks| stacks.insert(crate::thread_id(), new));
    }
    let (stack, flags, size) = previous.unwrap_or_else(none);
    old.write(stack);
    old_flags.write(flags);
    old_size.write(size);
    0
}

fn meaning_of_code(signal: i32, code: i32) -> Option<&'static str> {
    let meanings: &[&str] = match signal {
        libc::SIGILL => &[
            "Illegal opcode",
            "Illegal operand",
            "Illegal addressing mode",
            "Illegal trap",
            "Privileged opcode",
            "Privileged register",
            "Coprocessor error",
            "Internal stack error",
        ],
        libc::SIGFPE => &[
            "Integer divide by zero",
            "Integer overflow",
            "Floating-point divide by zero",
            "Floating-point overflow",
            "Floating-point underflow",
            "Floating-poing inexact result",
            "Invalid floating-point operation",
            "Subscript out of range",
        ],
        libc::SIGSEGV => &[
            "Address not mapped to object",
            "Invalid permissions for mapped object",
        ],
        libc::SIGBUS => &[
            "Invalid address alignment",
            "Nonexisting physical address",
            "Object-specific hardware error",
        ],
        libc::SIGTRAP => &["Process breakpoint", "Process trace trap"],
        libc::SIGCHLD => &[
            "Child has exited",
            "Child has terminated abnormally and did not create a core file",
            "Child has terminated abnormally and created a core file",
            "Traced child has trapped",
            "Child has stopped",
            "Stopped child has continued",
        ],
        SIGNAL_OF_POLL => &[
            "Data input available",
            "Output buffers available",
            "Input message available",
            "I/O error",
            "High priority input available",
            "Device disconnected",
        ],
        _ => &[],
    };
    if let Some(meaning) = usize::try_from(code - 1).ok().and_then(|i| meanings.get(i)) {
        return Some(meaning);
    }
    // The numbers of Linux.
    Some(match code {
        0 => "Signal sent by kill()",
        -1 => "Signal sent by sigqueue()",
        -2 => "Signal generated by the expiration of a timer",
        -3 => "Signal generated by the arrival of a message on an empty message queue",
        -4 => "Signal generated by the completion of an asynchronous I/O request",
        -5 => "Signal generated by the completion of an I/O request",
        -6 => "Signal sent by tkill()",
        -60 => "Signal generated by the completion of an asynchronous name lookup request",
        128 => "Signal sent by the kernel",
        _ => return None,
    })
}

// SIGPOLL, which macOS doesn't have.
const SIGNAL_OF_POLL: i32 = 29;

/// psiginfo. The value is the address, the band or the process of the signal.
pub fn print_signal(text: &[u8], (signal, code): (i32, i32), value: i64, user: u32, status: i32) {
    let mut line = text.to_vec();
    if !text.is_empty() {
        line.extend_from_slice(b": ");
    }
    // The signals of real-time applications are from 34 to 64.
    match signal {
        1..32 => {
            // SAFETY: it returns a string, for each of these.
            let name = unsafe { std::ffi::CStr::from_ptr(libc::strsignal(signal)) };
            line.extend_from_slice(name.to_bytes());
        }
        34..49 => line.extend_from_slice(format!("SIGRTMIN{:+}", signal - 34).as_bytes()),
        49..65 => line.extend_from_slice(format!("SIGRTMAX{:+}", signal - 64).as_bytes()),
        _ => {
            line.extend_from_slice(format!("Unknown signal {signal}\n").as_bytes());
            return write_error(&line);
        }
    }
    let meaning = match meaning_of_code(signal, code) {
        Some(meaning) => meaning.to_owned(),
        None => code.to_string(),
    };
    let values = match signal {
        libc::SIGILL | libc::SIGFPE | libc::SIGSEGV | libc::SIGBUS if value == 0 => {
            "[(nil)]".to_owned()
        }
        libc::SIGILL | libc::SIGFPE | libc::SIGSEGV | libc::SIGBUS => format!("[{value:#x}]"),
        libc::SIGCHLD => format!("{value} {status} {user}"),
        SIGNAL_OF_POLL => value.to_string(),
        _ => format!("{value} {user}"),
    };
    line.extend_from_slice(format!(" ({meaning} {values})\n").as_bytes());
    write_error(&line);
}

fn write_error(line: &[u8]) {
    // SAFETY: the pointer is valid for the length.
    unsafe { libc::write(libc::STDERR_FILENO, line.as_ptr().cast(), line.len()) };
}
