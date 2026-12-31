extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct anon_0 {
    #[offset(0)]
    pub __low: u32,
    #[offset(4)]
    pub __high: u32,
}
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct __atomic_wide_counter {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl __atomic_wide_counter {
    pub fn __value64(this: Ptr<Self>) -> Ptr<u64> {
        this.reinterpret_cast()
    }
    pub fn __value32(this: Ptr<Self>) -> Ptr<anon_0> {
        this.reinterpret_cast()
    }
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct __pthread_internal_list {
    #[offset(0)]
    #[byte_size(8)]
    pub __prev: Ptr<__pthread_internal_list>,
    #[offset(8)]
    #[byte_size(8)]
    pub __next: Ptr<__pthread_internal_list>,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(40)]
pub struct __pthread_mutex_s {
    #[offset(0)]
    pub __lock: i32,
    #[offset(4)]
    pub __count: u32,
    #[offset(8)]
    pub __owner: i32,
    #[offset(12)]
    pub __nusers: u32,
    #[offset(16)]
    pub __kind: i32,
    #[offset(20)]
    pub __spins: i16,
    #[offset(22)]
    pub __elision: i16,
    #[offset(24)]
    #[byte_size(16)]
    pub __list: __pthread_internal_list,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(48)]
pub struct __pthread_cond_s {
    #[offset(0)]
    #[byte_size(8)]
    pub __wseq: __atomic_wide_counter,
    #[offset(8)]
    #[byte_size(8)]
    pub __g1_start: __atomic_wide_counter,
    #[offset(16)]
    #[byte_size(8)]
    #[array_len(2)]
    pub __g_refs: Box<[u32]>,
    #[offset(24)]
    #[byte_size(8)]
    #[array_len(2)]
    pub __g_size: Box<[u32]>,
    #[offset(32)]
    pub __g1_orig_size: u32,
    #[offset(36)]
    pub __wrefs: u32,
    #[offset(40)]
    #[byte_size(8)]
    #[array_len(2)]
    pub __g_signals: Box<[u32]>,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(24)]
pub struct __cpp2rust_cleanup {
    #[offset(0)]
    #[byte_size(8)]
    pub __function: FnPtr<fn(AnyPtr)>,
    #[offset(8)]
    #[byte_size(8)]
    pub __arg: AnyPtr,
    #[offset(16)]
    pub __executes: i32,
}
pub fn __cpp2rust_clean_up_1(mut cleanup: Ptr<__cpp2rust_cleanup>) {
    if (cleanup.with(|__s| __s.__executes) != 0) {
        ({
            cleanup
                .with(|__s| __s.__function.clone())
                .call(cleanup.with(|__s| __s.__arg.clone()))
        });
    }
}
libcc2rs::shared_static!(
    pub static order_2: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..8).map(|_| 0_i32).collect::<Box<[i32]>>()));
);
libcc2rs::shared_static!(
    pub static used_3: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn add_4(mut p: AnyPtr) {
    (*order_2.with(Value::clone).borrow_mut())
        [((*used_3.with(Value::clone).borrow_mut()).postfix_inc()) as usize] =
        (p.reinterpret_cast::<i32>().read());
}
libcc2rs::shared_static!(
    pub static one_5: Value<i32> = Rc::new(RefCell::new(1));
);
libcc2rs::shared_static!(
    pub static two_6: Value<i32> = Rc::new(RefCell::new(2));
);
libcc2rs::shared_static!(
    pub static three_7: Value<i32> = Rc::new(RefCell::new(3));
);
libcc2rs::shared_static!(
    pub static fds_8: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..2).map(|_| 0_i32).collect::<Box<[i32]>>()));
);
pub fn reader_9(mut arg: AnyPtr) -> AnyPtr {
    let c: Value<i8> = Rc::new(RefCell::new(0_i8));
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let __cleanup: Value<__cpp2rust_cleanup> = Rc::new(RefCell::new(__cpp2rust_cleanup {
            __function: (FnPtr::<fn(AnyPtr)>::new(add_4)),
            __arg: (one_5.with(|v| v.as_pointer())).to_any(),
            __executes: 1,
        }));
        let _dtor___cleanup = {
            let __address = (__cleanup.as_pointer());
            ScopeGuard::new(move || {
                __cpp2rust_clean_up_1(__address.clone());
            })
        };
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            let __cleanup: Value<__cpp2rust_cleanup> = Rc::new(RefCell::new(__cpp2rust_cleanup {
                __function: (FnPtr::<fn(AnyPtr)>::new(add_4)),
                __arg: (two_6.with(|v| v.as_pointer())).to_any(),
                __executes: 1,
            }));
            let _dtor___cleanup = {
                let __address = (__cleanup.as_pointer());
                ScopeGuard::new(move || {
                    __cpp2rust_clean_up_1(__address.clone());
                })
            };
            libcc2rs::c_read(
                ({
                    let __idx0 = (0) as usize;
                    fds_8.with(|rc| rc.borrow()[__idx0])
                }),
                ((c.as_pointer()).to_any()),
                (1_usize),
            );
            ({ add_4((three_7.with(|v| v.as_pointer())).to_any()) });
            (*__cleanup.borrow_mut()).__executes = (1);
        }
        (*__cleanup.borrow_mut()).__executes = (1);
    }
    return arg;
}
pub fn exiter_10(mut arg: AnyPtr) -> AnyPtr {
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let __cleanup: Value<__cpp2rust_cleanup> = Rc::new(RefCell::new(__cpp2rust_cleanup {
            __function: (FnPtr::<fn(AnyPtr)>::new(add_4)),
            __arg: (one_5.with(|v| v.as_pointer())).to_any(),
            __executes: 1,
        }));
        let _dtor___cleanup = {
            let __address = (__cleanup.as_pointer());
            ScopeGuard::new(move || {
                __cpp2rust_clean_up_1(__address.clone());
            })
        };
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            let __cleanup: Value<__cpp2rust_cleanup> = Rc::new(RefCell::new(__cpp2rust_cleanup {
                __function: (FnPtr::<fn(AnyPtr)>::new(add_4)),
                __arg: (two_6.with(|v| v.as_pointer())).to_any(),
                __executes: 1,
            }));
            let _dtor___cleanup = {
                let __address = (__cleanup.as_pointer());
                ScopeGuard::new(move || {
                    __cpp2rust_clean_up_1(__address.clone());
                })
            };
            (*__cleanup.borrow_mut()).__executes = (0);
        }
        if !(arg).is_null() {
            libcc2rs::c_pthread_exit(((three_7.with(|v| v.as_pointer())).to_any()));
        }
        (*__cleanup.borrow_mut()).__executes = (1);
    }
    return (two_6.with(|v| v.as_pointer())).to_any();
}
libcc2rs::shared_static!(
    pub static m_11: Value<PthreadMutex> = Rc::new(RefCell::new(Default::default()));
);
libcc2rs::shared_static!(
    pub static cv_12: Value<PthreadCond> = Rc::new(RefCell::new(Default::default()));
);
libcc2rs::shared_static!(
    pub static waiting_13: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn unlock_14(mut p: AnyPtr) {
    libcc2rs::c_pthread_mutex_unlock((p.reinterpret_cast::<PthreadMutex>()));
}
pub fn waiter_15(mut arg: AnyPtr) -> AnyPtr {
    libcc2rs::c_pthread_mutex_lock((m_11.with(|v| v.as_pointer())));
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let __cleanup: Value<__cpp2rust_cleanup> = Rc::new(RefCell::new(__cpp2rust_cleanup {
            __function: (FnPtr::<fn(AnyPtr)>::new(unlock_14)),
            __arg: (m_11.with(|v| v.as_pointer())).to_any(),
            __executes: 1,
        }));
        let _dtor___cleanup = {
            let __address = (__cleanup.as_pointer());
            ScopeGuard::new(move || {
                __cpp2rust_clean_up_1(__address.clone());
            })
        };
        waiting_13.with(|rc| *rc.borrow_mut() = 1);
        'loop_: while true {
            libcc2rs::c_pthread_cond_wait(
                (cv_12.with(|v| v.as_pointer())),
                (m_11.with(|v| v.as_pointer())),
            );
        }
        (*__cleanup.borrow_mut()).__executes = (1);
    }
    return arg;
}
libcc2rs::shared_static!(
    pub static stop_16: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn spinner_17(mut arg: AnyPtr) -> AnyPtr {
    let old: Value<i32> = Rc::new(RefCell::new(0_i32));
    libcc2rs::c_pthread_setcancel((1_i32), (old.as_pointer()), false);
    'loop_: while !(::libcc2rs::VolatileAccess::new().get({ stop_16.with(|rc| *rc.borrow()) }) != 0)
    {
        libcc2rs::c_usleep((500_u32));
    }
    ({ add_4((two_6.with(|v| v.as_pointer())).to_any()) });
    libcc2rs::c_pthread_setcancel(({ (*old.borrow()) }), (Ptr::<i32>::null()), false);
    libcc2rs::end_if_cancelled();
    ({ add_4((three_7.with(|v| v.as_pointer())).to_any()) });
    return arg;
}
pub fn show_18(mut name: Ptr<i8>, mut result: AnyPtr) {
    printf!(
        b"%s %s:",
        (name).clone(),
        if (result == (<AnyPtr>::from_int((-1_i32) as usize))) {
            Ptr::<i8>::from_string_literal(b"cancelled")
        } else {
            if !(result).is_null() {
                Ptr::<i8>::from_string_literal(b"value")
            } else {
                Ptr::<i8>::from_string_literal(b"null")
            }
        }
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i < used_3.with(|rc| *rc.borrow())) {
            'for_body: {
                printf!(
                    b" %d",
                    ({
                        let __idx0 = (i) as usize;
                        order_2.with(|rc| rc.borrow()[__idx0])
                    })
                );
            }
            i.prefix_inc();
        }
    }
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => 0,
            false => -1,
        }
    };
    used_3.with(|rc| *rc.borrow_mut() = 0);
}
libcc2rs::shared_static!(
    pub static handled_19: Value<i32> = Rc::new(RefCell::new(0_i32));
);
libcc2rs::shared_static!(
    pub static handled_by_20: Value<u64> = Rc::new(RefCell::new(0_u64));
);
pub fn h_21(mut s: i32) {
    {
        let __rhs = ::std::hint::black_box(s);
        let __access = ::libcc2rs::VolatileAccess::new();
        handled_19.with(|rc| *rc.borrow_mut() = __rhs)
    };
    handled_by_20.with(|rc| *rc.borrow_mut() = libcc2rs::thread_id());
}
pub fn sleeper_22(mut arg: AnyPtr) -> AnyPtr {
    'loop_: while !(::libcc2rs::VolatileAccess::new().get({ handled_19.with(|rc| *rc.borrow()) })
        != 0)
    {
        libcc2rs::c_usleep((500_u32));
    }
    return arg;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let t: Value<u64> = Rc::new(RefCell::new(0_u64));
    let r: Value<AnyPtr> = Rc::new(RefCell::new(AnyPtr::default()));
    match nix::unistd::pipe() {
        Ok((__r, __w)) => {
            (fds_8.with(|v| v.decay())).write(FdRegistry::register(__r));
            elem!((fds_8.with(|v| v.decay())), 1).write(FdRegistry::register(__w));
            0
        }
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
    libcc2rs::c_pthread_create(
        (t.as_pointer()),
        (Ptr::<PthreadAttr>::null()),
        (FnPtr::<fn(AnyPtr) -> AnyPtr>::new(reader_9)),
        (AnyPtr::default()),
    );
    libcc2rs::c_usleep((10000_u32));
    printf!(b"%d\n", libcc2rs::c_pthread_cancel(({ (*t.borrow()) })));
    libcc2rs::c_pthread_join(({ (*t.borrow()) }), (r.as_pointer()));
    ({
        show_18(Ptr::<i8>::from_string_literal(b"read"), {
            (*r.borrow()).clone()
        })
    });
    libcc2rs::c_pthread_create(
        (t.as_pointer()),
        (Ptr::<PthreadAttr>::null()),
        (FnPtr::<fn(AnyPtr) -> AnyPtr>::new(exiter_10)),
        ((one_5.with(|v| v.as_pointer())).to_any()),
    );
    libcc2rs::c_pthread_join(({ (*t.borrow()) }), (r.as_pointer()));
    ({
        show_18(Ptr::<i8>::from_string_literal(b"exit"), {
            (*r.borrow()).clone()
        })
    });
    libcc2rs::c_pthread_create(
        (t.as_pointer()),
        (Ptr::<PthreadAttr>::null()),
        (FnPtr::<fn(AnyPtr) -> AnyPtr>::new(exiter_10)),
        (AnyPtr::default()),
    );
    libcc2rs::c_pthread_join(({ (*t.borrow()) }), (r.as_pointer()));
    ({
        show_18(Ptr::<i8>::from_string_literal(b"return"), {
            (*r.borrow()).clone()
        })
    });
    libcc2rs::c_pthread_create(
        (t.as_pointer()),
        (Ptr::<PthreadAttr>::null()),
        (FnPtr::<fn(AnyPtr) -> AnyPtr>::new(waiter_15)),
        (AnyPtr::default()),
    );
    'loop_: while true {
        libcc2rs::c_pthread_mutex_lock((m_11.with(|v| v.as_pointer())));
        let mut w: i32 = waiting_13.with(|rc| *rc.borrow());
        libcc2rs::c_pthread_mutex_unlock((m_11.with(|v| v.as_pointer())));
        if (w != 0) {
            break;
        }
        libcc2rs::c_usleep((500_u32));
    }
    libcc2rs::c_pthread_cancel(({ (*t.borrow()) }));
    libcc2rs::c_pthread_join(({ (*t.borrow()) }), (r.as_pointer()));
    ({
        show_18(Ptr::<i8>::from_string_literal(b"wait"), {
            (*r.borrow()).clone()
        })
    });
    printf!(
        b"%d\n",
        libcc2rs::c_pthread_mutex_trylock((m_11.with(|v| v.as_pointer())))
    );
    libcc2rs::c_pthread_create(
        (t.as_pointer()),
        (Ptr::<PthreadAttr>::null()),
        (FnPtr::<fn(AnyPtr) -> AnyPtr>::new(spinner_17)),
        (AnyPtr::default()),
    );
    libcc2rs::c_pthread_cancel(({ (*t.borrow()) }));
    libcc2rs::c_usleep((3000_u32));
    {
        let __access = ::libcc2rs::VolatileAccess::new();
        stop_16.with(|rc| *rc.borrow_mut() = 1)
    };
    libcc2rs::c_pthread_join(({ (*t.borrow()) }), (r.as_pointer()));
    ({
        show_18(Ptr::<i8>::from_string_literal(b"disabled"), {
            (*r.borrow()).clone()
        })
    });
    libcc2rs::set_signal_handler((10), (FnPtr::<fn(i32)>::new(h_21)));
    libcc2rs::c_pthread_create(
        (t.as_pointer()),
        (Ptr::<PthreadAttr>::null()),
        (FnPtr::<fn(AnyPtr) -> AnyPtr>::new(sleeper_22)),
        (AnyPtr::default()),
    );
    printf!(b"%d\n", libcc2rs::c_pthread_kill(({ (*t.borrow()) }), (0)));
    printf!(b"%d\n", libcc2rs::c_pthread_kill(({ (*t.borrow()) }), (10)));
    libcc2rs::c_pthread_join(({ (*t.borrow()) }), (r.as_pointer()));
    printf!(
        b"%d %d\n",
        ((::libcc2rs::VolatileAccess::new().get({ handled_19.with(|rc| *rc.borrow()) }) == 10)
            as i32),
        ((((handled_by_20.with(|rc| *rc.borrow())) == ({ (*t.borrow()) })) as i32 != 0) as i32)
    );
    return 0;
}
libcc2rs::foreign_struct!(__pthread_cond_s);
libcc2rs::foreign_struct!(__atomic_wide_counter);
libcc2rs::foreign_struct!(anon_0);
pub fn __cpp2rust_init_globals() {
    let _ = order_2.with(|_| ());
    let _ = used_3.with(|_| ());
    let _ = one_5.with(|_| ());
    let _ = two_6.with(|_| ());
    let _ = three_7.with(|_| ());
    let _ = fds_8.with(|_| ());
    let _ = m_11.with(|_| ());
    let _ = cv_12.with(|_| ());
    let _ = waiting_13.with(|_| ());
    let _ = stop_16.with(|_| ());
    let _ = handled_19.with(|_| ());
    let _ = handled_by_20.with(|_| ());
}
