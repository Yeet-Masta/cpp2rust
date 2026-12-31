extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct itimerspec {
    #[offset(0)]
    #[byte_size(16)]
    pub it_interval: libcc2rs::Timespec,
    #[offset(16)]
    #[byte_size(16)]
    pub it_value: libcc2rs::Timespec,
}
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct sigval {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl sigval {
    pub fn sival_int(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn sival_ptr(this: Ptr<Self>) -> Ptr<AnyPtr> {
        this.reinterpret_cast()
    }
}
pub type anon_0 = u32;
pub const anon_0_thrd_success: anon_0 = 0;
pub const anon_0_thrd_busy: anon_0 = 1;
pub const anon_0_thrd_error: anon_0 = 2;
pub const anon_0_thrd_nomem: anon_0 = 3;
pub const anon_0_thrd_timedout: anon_0 = 4;
pub type anon_1 = u32;
pub const anon_1_mtx_plain: anon_1 = 0;
pub const anon_1_mtx_recursive: anon_1 = 1;
pub const anon_1_mtx_timed: anon_1 = 2;
pub fn cpp2rust_thrd_result_2(mut error: i32) -> i32 {
    return if (error == 0) {
        (anon_0_thrd_success as i32)
    } else {
        if (error == libc::EBUSY) {
            (anon_0_thrd_busy as i32)
        } else {
            if (error == libc::ENOMEM) {
                (anon_0_thrd_nomem as i32)
            } else {
                if (error == libc::ETIMEDOUT) {
                    (anon_0_thrd_timedout as i32)
                } else {
                    (anon_0_thrd_error as i32)
                }
            }
        }
    };
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct cpp2rust_thrd_start {
    #[offset(0)]
    #[byte_size(8)]
    pub start: FnPtr<fn(AnyPtr) -> i32>,
    #[offset(8)]
    #[byte_size(8)]
    pub arg: AnyPtr,
}
pub fn cpp2rust_thrd_exit_value_3(mut result: i32) -> AnyPtr {
    let mut value: Ptr<i32> =
        libcc2rs::c_malloc((::std::mem::size_of::<i32>())).reinterpret_cast::<i32>();
    value.write(result);
    return (value).to_any();
}
pub fn cpp2rust_thrd_run_4(mut arg: AnyPtr) -> AnyPtr {
    let mut data: Ptr<cpp2rust_thrd_start> = arg.reinterpret_cast::<cpp2rust_thrd_start>();
    let mut start: FnPtr<fn(AnyPtr) -> i32> = data.with(|__s| __s.start.clone());
    let mut start_arg: AnyPtr = data.with(|__s| __s.arg.clone());
    libcc2rs::c_free(((data).to_any()));
    return ({ cpp2rust_thrd_exit_value_3(({ start.call(start_arg) })) });
}
pub fn thrd_create_5(
    mut thread: Ptr<u64>,
    mut start: FnPtr<fn(AnyPtr) -> i32>,
    mut arg: AnyPtr,
) -> i32 {
    let mut data: Ptr<cpp2rust_thrd_start> =
        libcc2rs::c_malloc((16usize)).reinterpret_cast::<cpp2rust_thrd_start>();
    field!(data, start).write((start).clone());
    field!(data, arg).write((arg).clone());
    return ({
        cpp2rust_thrd_result_2(libcc2rs::c_pthread_create(
            ((thread).clone()),
            (Ptr::<PthreadAttr>::null()),
            (FnPtr::<fn(AnyPtr) -> AnyPtr>::new(cpp2rust_thrd_run_4)),
            ((data).to_any()),
        ))
    });
}
pub fn thrd_equal_6(mut a: u64, mut b: u64) -> i32 {
    return ((a) == (b)) as i32;
}
pub fn thrd_current_7() -> u64 {
    return libcc2rs::thread_id();
}
pub fn thrd_sleep_8(mut time: Ptr<libcc2rs::Timespec>, mut left: Ptr<libcc2rs::Timespec>) -> i32 {
    return libcc2rs::c_nanosleep(((time).clone()), ((left).clone()));
}
pub fn thrd_yield_9() {
    {
        libcc2rs::yield_turn();
        0
    };
}
pub fn thrd_join_10(mut thread: u64, mut result: Ptr<i32>) -> i32 {
    let value: Value<AnyPtr> = Rc::new(RefCell::new((AnyPtr::default())));
    let mut error: i32 = libcc2rs::c_pthread_join((thread), (value.as_pointer()));
    if (!((*value.borrow()).is_null())) {
        if (!((result).is_null())) {
            result.write({ ((*value.borrow()).reinterpret_cast::<i32>().read()) });
        }
        libcc2rs::c_free(({ (*value.borrow()).clone() }));
    }
    return ({ cpp2rust_thrd_result_2(error) });
}
pub fn mtx_init_11(mut mutex: Ptr<PthreadMutex>, mut type_: i32) -> i32 {
    let attr: Value<PthreadMutexAttr> = Rc::new(RefCell::new(Default::default()));
    {
        (attr.as_pointer()).write(Default::default());
        0
    };
    if ((type_ & (anon_1_mtx_recursive as i32)) != 0) {
        libcc2rs::c_pthread_mutexattr_settype((attr.as_pointer()), (1_i32));
    }
    let mut error: i32 = libcc2rs::c_pthread_mutex_init(((mutex).clone()), (attr.as_pointer()));
    0;
    return ({ cpp2rust_thrd_result_2(error) });
}
pub fn mtx_lock_12(mut mutex: Ptr<PthreadMutex>) -> i32 {
    return ({ cpp2rust_thrd_result_2(libcc2rs::c_pthread_mutex_lock(((mutex).clone()))) });
}
pub fn mtx_unlock_13(mut mutex: Ptr<PthreadMutex>) -> i32 {
    return ({ cpp2rust_thrd_result_2(libcc2rs::c_pthread_mutex_unlock(((mutex).clone()))) });
}
pub fn mtx_destroy_14(mut mutex: Ptr<PthreadMutex>) {
    libcc2rs::c_pthread_mutex_destroy(((mutex).clone()));
}
pub fn call_once_15(mut flag: Ptr<i32>, mut function: FnPtr<fn()>) {
    libcc2rs::c_pthread_once(((flag).clone()), ((function).clone()));
}
pub fn cnd_init_16(mut cond: Ptr<PthreadCond>) -> i32 {
    return ({
        cpp2rust_thrd_result_2(libcc2rs::c_pthread_cond_init(
            ((cond).clone()),
            (Ptr::<PthreadCondAttr>::null()),
        ))
    });
}
pub fn cnd_broadcast_17(mut cond: Ptr<PthreadCond>) -> i32 {
    return ({ cpp2rust_thrd_result_2(libcc2rs::c_pthread_cond_broadcast(((cond).clone()))) });
}
pub fn cnd_wait_18(mut cond: Ptr<PthreadCond>, mut mutex: Ptr<PthreadMutex>) -> i32 {
    return ({
        cpp2rust_thrd_result_2(libcc2rs::c_pthread_cond_wait(
            ((cond).clone()),
            ((mutex).clone()),
        ))
    });
}
pub fn cnd_destroy_19(mut cond: Ptr<PthreadCond>) {
    0;
}
pub fn tss_create_20(mut key: Ptr<u32>, mut destructor: FnPtr<fn(AnyPtr)>) -> i32 {
    return ({
        cpp2rust_thrd_result_2(libcc2rs::c_pthread_key_create(
            ((key).clone()),
            ((destructor).clone()),
        ))
    });
}
pub fn tss_set_21(mut key: u32, mut value: AnyPtr) -> i32 {
    return ({ cpp2rust_thrd_result_2(libcc2rs::c_pthread_setspecific((key), ((value).clone()))) });
}
libcc2rs::shared_static!(
    pub static m_22: Value<PthreadMutex> = Rc::new(RefCell::new(Default::default()));
);
libcc2rs::shared_static!(
    pub static c_23: Value<PthreadCond> = Rc::new(RefCell::new(Default::default()));
);
libcc2rs::shared_static!(
    pub static ready_24: Value<i32> = Rc::new(RefCell::new(0_i32));
);
libcc2rs::shared_static!(
    pub static of_25: Value<i32> = Rc::new(RefCell::new(0));
);
libcc2rs::thread_static!(
    pub static t_26: Value<i32> = Rc::new(RefCell::new(1));
);
libcc2rs::shared_static!(
    pub static key_27: Value<u32> = Rc::new(RefCell::new(0_u32));
);
libcc2rs::shared_static!(
    pub static d_28: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn init_29() {
    (*d_28.with(Value::clone).borrow_mut()).postfix_inc();
}
pub fn del_30(mut p: AnyPtr) {
    d_28.with(|rc| *rc.borrow_mut() += (p.reinterpret_cast::<i32>().read()));
}
pub fn work_31(mut a: AnyPtr) -> i32 {
    ({
        call_once_15(
            (of_25.with(|v| v.as_pointer())),
            FnPtr::<fn()>::new(init_29),
        )
    });
    ({ mtx_lock_12((m_22.with(|v| v.as_pointer()))) });
    'loop_: while !(ready_24.with(|rc| *rc.borrow()) != 0) {
        ({
            cnd_wait_18(
                (c_23.with(|v| v.as_pointer())),
                (m_22.with(|v| v.as_pointer())),
            )
        });
    }
    ({ mtx_unlock_13((m_22.with(|v| v.as_pointer()))) });
    ({
        tss_set_21(
            key_27.with(|rc| *rc.borrow()),
            (v_32.with(|v| v.as_pointer())).to_any(),
        )
    });
    (*t_26.with(Value::clone).borrow_mut()).postfix_inc();
    return ({ (a.reinterpret_cast::<i32>().read()) } + { t_26.with(|rc| *rc.borrow()) });
}
libcc2rs::shared_static!(
    static v_32: Value<i32> = Rc::new(RefCell::new(4));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let __literal0: Value<libcc2rs::Timespec> = Rc::new(RefCell::new(Default::default()));
    let h: Value<u64> = Rc::new(RefCell::new(0_u64));
    let a: Value<i32> = Rc::new(RefCell::new(40));
    let r: Value<i32> = Rc::new(RefCell::new(0_i32));
    ({ mtx_init_11((m_22.with(|v| v.as_pointer())), (anon_1_mtx_plain as i32)) });
    ({ cnd_init_16((c_23.with(|v| v.as_pointer()))) });
    ({
        tss_create_20(
            (key_27.with(|v| v.as_pointer())),
            FnPtr::<fn(AnyPtr)>::new(del_30),
        )
    });
    ({
        call_once_15(
            (of_25.with(|v| v.as_pointer())),
            FnPtr::<fn()>::new(init_29),
        )
    });
    if (({
        thrd_create_5(
            (h.as_pointer()),
            FnPtr::<fn(AnyPtr) -> i32>::new(work_31),
            (a.as_pointer()).to_any(),
        )
    }) != (anon_0_thrd_success as i32))
    {
        return 1;
    }
    ({ mtx_lock_12((m_22.with(|v| v.as_pointer()))) });
    ready_24.with(|rc| *rc.borrow_mut() = 1);
    ({ cnd_broadcast_17((c_23.with(|v| v.as_pointer()))) });
    ({ mtx_unlock_13((m_22.with(|v| v.as_pointer()))) });
    ({ thrd_join_10({ (*h.borrow()) }, (r.as_pointer())) });
    printf!(
        b"%d %d %d\n",
        (*r.borrow()),
        t_26.with(|rc| *rc.borrow()),
        d_28.with(|rc| *rc.borrow())
    );
    ({ thrd_yield_9() });
    ({
        thrd_sleep_8(
            {
                ({
                    (*__literal0.borrow_mut()) = ({
                        let mut __record: libcc2rs::Timespec = Default::default();
                        __record.tv_nsec = 1000_i64;
                        __record
                    });
                    (__literal0.as_pointer())
                })
            },
            Ptr::<libcc2rs::Timespec>::null(),
        )
    });
    ({ mtx_destroy_14((m_22.with(|v| v.as_pointer()))) });
    ({ cnd_destroy_19((c_23.with(|v| v.as_pointer()))) });
    printf!(
        b"%d\n",
        ((({ thrd_equal_6(({ thrd_current_7() }), ({ thrd_current_7() }),) }) != 0) as i32)
    );
    return 0;
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {
    let _ = m_22.with(|_| ());
    let _ = c_23.with(|_| ());
    let _ = ready_24.with(|_| ());
    let _ = of_25.with(|_| ());
    let _ = key_27.with(|_| ());
    let _ = d_28.with(|_| ());
}
