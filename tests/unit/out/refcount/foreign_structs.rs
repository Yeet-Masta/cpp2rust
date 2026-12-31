extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct epoll_data {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl epoll_data {
    pub fn ptr(this: Ptr<Self>) -> Ptr<AnyPtr> {
        this.reinterpret_cast()
    }
    pub fn fd(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn u32(this: Ptr<Self>) -> Ptr<u32> {
        this.reinterpret_cast()
    }
    pub fn u64(this: Ptr<Self>) -> Ptr<u64> {
        this.reinterpret_cast()
    }
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(12)]
pub struct epoll_event {
    #[offset(0)]
    pub events: u32,
    #[offset(4)]
    #[byte_size(8)]
    pub data: epoll_data,
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct rlimit {
    #[offset(0)]
    pub rlim_cur: u64,
    #[offset(8)]
    pub rlim_max: u64,
}
#[derive(VaArg, FnPtrArg, Trivial, Record, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_0 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_0 {
    pub fn ru_maxrss(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
    pub fn __ru_maxrss_word(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
}
#[derive(VaArg, FnPtrArg, Trivial, Record, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_1 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_1 {
    pub fn ru_ixrss(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
    pub fn __ru_ixrss_word(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
}
#[derive(VaArg, FnPtrArg, Trivial, Record, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_2 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_2 {
    pub fn ru_idrss(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
    pub fn __ru_idrss_word(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
}
#[derive(VaArg, FnPtrArg, Trivial, Record, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_3 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_3 {
    pub fn ru_isrss(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
    pub fn __ru_isrss_word(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
}
#[derive(VaArg, FnPtrArg, Trivial, Record, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_4 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_4 {
    pub fn ru_minflt(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
    pub fn __ru_minflt_word(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
}
#[derive(VaArg, FnPtrArg, Trivial, Record, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_5 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_5 {
    pub fn ru_majflt(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
    pub fn __ru_majflt_word(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
}
#[derive(VaArg, FnPtrArg, Trivial, Record, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_6 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_6 {
    pub fn ru_nswap(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
    pub fn __ru_nswap_word(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
}
#[derive(VaArg, FnPtrArg, Trivial, Record, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_7 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_7 {
    pub fn ru_inblock(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
    pub fn __ru_inblock_word(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
}
#[derive(VaArg, FnPtrArg, Trivial, Record, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_8 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_8 {
    pub fn ru_oublock(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
    pub fn __ru_oublock_word(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
}
#[derive(VaArg, FnPtrArg, Trivial, Record, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_9 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_9 {
    pub fn ru_msgsnd(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
    pub fn __ru_msgsnd_word(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
}
#[derive(VaArg, FnPtrArg, Trivial, Record, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_10 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_10 {
    pub fn ru_msgrcv(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
    pub fn __ru_msgrcv_word(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
}
#[derive(VaArg, FnPtrArg, Trivial, Record, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_11 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_11 {
    pub fn ru_nsignals(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
    pub fn __ru_nsignals_word(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
}
#[derive(VaArg, FnPtrArg, Trivial, Record, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_12 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_12 {
    pub fn ru_nvcsw(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
    pub fn __ru_nvcsw_word(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
}
#[derive(VaArg, FnPtrArg, Trivial, Record, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_13 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_13 {
    pub fn ru_nivcsw(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
    pub fn __ru_nivcsw_word(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(144)]
pub struct rusage {
    #[offset(0)]
    #[byte_size(16)]
    pub ru_utime: libcc2rs::Timeval,
    #[offset(16)]
    #[byte_size(16)]
    pub ru_stime: libcc2rs::Timeval,
    #[offset(32)]
    #[byte_size(8)]
    pub anon_0: anon_0,
    #[offset(40)]
    #[byte_size(8)]
    pub anon_1: anon_1,
    #[offset(48)]
    #[byte_size(8)]
    pub anon_2: anon_2,
    #[offset(56)]
    #[byte_size(8)]
    pub anon_3: anon_3,
    #[offset(64)]
    #[byte_size(8)]
    pub anon_4: anon_4,
    #[offset(72)]
    #[byte_size(8)]
    pub anon_5: anon_5,
    #[offset(80)]
    #[byte_size(8)]
    pub anon_6: anon_6,
    #[offset(88)]
    #[byte_size(8)]
    pub anon_7: anon_7,
    #[offset(96)]
    #[byte_size(8)]
    pub anon_8: anon_8,
    #[offset(104)]
    #[byte_size(8)]
    pub anon_9: anon_9,
    #[offset(112)]
    #[byte_size(8)]
    pub anon_10: anon_10,
    #[offset(120)]
    #[byte_size(8)]
    pub anon_11: anon_11,
    #[offset(128)]
    #[byte_size(8)]
    pub anon_12: anon_12,
    #[offset(136)]
    #[byte_size(8)]
    pub anon_13: anon_13,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(112)]
pub struct sysinfo {
    #[offset(0)]
    pub uptime: i64,
    #[offset(8)]
    #[byte_size(24)]
    #[array_len(3)]
    pub loads: Box<[u64]>,
    #[offset(32)]
    pub totalram: u64,
    #[offset(40)]
    pub freeram: u64,
    #[offset(48)]
    pub sharedram: u64,
    #[offset(56)]
    pub bufferram: u64,
    #[offset(64)]
    pub totalswap: u64,
    #[offset(72)]
    pub freeswap: u64,
    #[offset(80)]
    pub procs: u16,
    #[offset(82)]
    pub pad: u16,
    #[offset(88)]
    pub totalhigh: u64,
    #[offset(96)]
    pub freehigh: u64,
    #[offset(104)]
    pub mem_unit: u32,
    #[offset(108)]
    #[byte_size(0)]
    #[array_len(0)]
    pub _f: Box<[i8]>,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct itimerval {
    #[offset(0)]
    #[byte_size(16)]
    pub it_interval: libcc2rs::Timeval,
    #[offset(16)]
    #[byte_size(16)]
    pub it_value: libcc2rs::Timeval,
}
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
pub fn seconds_14(t: libcc2rs::Timeval) -> f64 {
    let t: Value<libcc2rs::Timeval> = Rc::new(RefCell::new(t));
    return (({ (*t.borrow()).tv_sec } as f64) + (({ (*t.borrow()).tv_usec } as f64) / 1e+06_f64));
}
pub fn usage_15() -> rusage {
    let u: Value<rusage> = <Value<rusage>>::default();
    {
        let mut __tmp_0 = { (u.as_pointer()).to_any() };
        (__tmp_0).memset((0) as u8, (144usize));
        ((__tmp_0).clone())
    };
    if (({ getrusage_foreign((0_i32), (u.as_pointer())) }) != 0) {
        libcc2rs::c_perror((Ptr::<i8>::from_string_literal(b"getrusage")));
    }
    return (*u.borrow()).clone();
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let u: Value<rusage> = Rc::new(RefCell::new(({ usage_15() })));
    printf!(
        b"%d %d %zu\n",
        (((anon_0::ru_maxrss(field_ptr!(u.as_pointer(), anon_0)).read()) > 0_i64) as i32),
        ((({ seconds_14({ (*u.borrow()).ru_utime.clone() },) }) >= 0_f64) as i32),
        144usize
    );
    let mut h: Ptr<rusage> = libcc2rs::c_malloc((144usize)).reinterpret_cast::<rusage>();
    h.write({ (*u.borrow()).clone() });
    anon_0::ru_maxrss(field_ptr!(h, anon_0)).write(5_i64);
    printf!(
        b"%ld %d\n",
        (anon_0::ru_maxrss(field_ptr!(h, anon_0)).read()),
        (((anon_0::ru_maxrss(field_ptr!(u.as_pointer(), anon_0)).read()) != 5_i64) as i32)
    );
    libcc2rs::c_free(((h).to_any()));
    let l: Value<rlimit> = Rc::new(RefCell::new(rlimit {
        rlim_cur: 0_u64,
        rlim_max: 0_u64,
    }));
    printf!(
        b"%d %d\n",
        ({ getrlimit_foreign((7_u32), (l.as_pointer()),) }),
        (({ (*l.borrow()).rlim_cur } > 0_u64) as i32)
    );
    let t: Value<itimerval> = Rc::new(RefCell::new(itimerval {
        it_interval: Default::default(),
        it_value: ({
            let mut __record: libcc2rs::Timeval = Default::default();
            __record.tv_sec = (100 as ::libc::time_t);
            __record
        }),
    }));
    let old: Value<itimerval> = <Value<itimerval>>::default();
    printf!(
        b"%d\n",
        ({ setitimer_foreign((0_u32), (t.as_pointer()), Ptr::<itimerval>::null(),) })
    );
    printf!(
        b"%d %d\n",
        ({ getitimer_foreign((0_u32), (old.as_pointer()),) }),
        (({ (*old.borrow()).it_value.tv_sec } > (90 as ::libc::time_t)) as i32)
    );
    {
        let mut __tmp_1 = { (t.as_pointer()).to_any() };
        (__tmp_1).memset((0) as u8, (32usize));
        ((__tmp_1).clone())
    };
    ({ setitimer_foreign((0_u32), (t.as_pointer()), (old.as_pointer())) });
    printf!(
        b"%d\n",
        (({ (*old.borrow()).it_value.tv_sec } > (90 as ::libc::time_t)) as i32)
    );
    let si: Value<sysinfo> = <Value<sysinfo>>::default();
    printf!(
        b"%d %d\n",
        ({ sysinfo_foreign((si.as_pointer()),) }),
        (({ (*si.borrow()).uptime } > 0_i64) as i32)
    );
    let sv: Value<libcc2rs::Statvfs> = Rc::new(RefCell::new(Default::default()));
    printf!(
        b"%d %d\n",
        libcc2rs::c_statvfs((Ptr::<i8>::from_string_literal(b"/")), (sv.as_pointer())),
        (({ (*sv.borrow()).f_bsize } > 0_u64) as i32)
    );
    let mut fd: i32 = libcc2rs::c_timerfd_create((libc::CLOCK_MONOTONIC), (0));
    let it: Value<itimerspec> = Rc::new(RefCell::new(itimerspec {
        it_interval: Default::default(),
        it_value: ({
            let mut __record: libcc2rs::Timespec = Default::default();
            __record.tv_nsec = 1000_i64;
            __record
        }),
    }));
    printf!(
        b"%d\n",
        ({ timerfd_settime_foreign(fd, 0, (it.as_pointer()), Ptr::<itimerspec>::null(),) })
    );
    let n: Value<u64> = Rc::new(RefCell::new(0_u64));
    printf!(
        b"%zd %d\n",
        {
            let mut __tmp_2 = { (n.as_pointer()).to_any() };
            match FdRegistry::with_fd((fd), |__fd| {
                (__tmp_2)
                    .reinterpret_cast::<u8>()
                    .with_slice_mut((8_usize), |__buf| nix::unistd::read(__fd, __buf))
            }) {
                Ok(__n) => __n as isize,
                Err(__e) => {
                    libcc2rs::cpp2rust_errno().write(__e as i32);
                    -1
                }
            }
        },
        ((*n.borrow()) as i32)
    );
    let mut ep: i32 = libcc2rs::c_epoll_create1((0));
    let ev: Value<epoll_event> = Rc::new(RefCell::new(epoll_event {
        events: (1_u32),
        data: {
            let __u: Value<epoll_data> =
                Rc::new(RefCell::new(<epoll_data as ZeroInitialization>::zero_init()));
            epoll_data::fd(__u.as_pointer()).write(42);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        },
    }));
    let p: Value<Box<[i32]>> = Rc::new(RefCell::new((0..2).map(|_| 0_i32).collect::<Box<[i32]>>()));
    if ({
        let mut __tmp_3 = { p.decay() };
        match nix::unistd::pipe() {
            Ok((__r, __w)) => {
                (__tmp_3).write(FdRegistry::register(__r));
                elem!((__tmp_3), 1).write(FdRegistry::register(__w));
                0
            }
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        }
    } != 0)
    {
        return 1;
    }
    printf!(
        b"%d\n",
        ({ epoll_ctl_foreign(ep, 1, { (*p.borrow())[(0) as usize] }, (ev.as_pointer()),) })
    );
    if (match FdRegistry::with_fd(({ (*p.borrow())[(1) as usize] }), |__fd| {
        ((Ptr::<i8>::from_string_literal(b"x")).to_any())
            .reinterpret_cast::<u8>()
            .with_slice((1_usize), |__buf| nix::unistd::write(__fd, __buf))
    }) {
        Ok(__n) => __n as isize,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    } != 1_isize)
    {
        return 1;
    }
    let got: Value<Box<[epoll_event]>> = Rc::new(RefCell::new(
        (0..4)
            .map(|_| <epoll_event>::default())
            .collect::<Box<[epoll_event]>>(),
    ));
    let mut k: i32 = ({ epoll_wait_foreign(ep, got.decay(), 4, 1000) });
    printf!(
        b"%d %d %d\n",
        k,
        (epoll_data::fd(field_ptr!(got.decay().offset(0), data)).read()),
        (({ (*got.borrow())[(0) as usize].events } == (1_u32)) as i32)
    );
    printf!(
        b"%d\n",
        ({
            epoll_ctl_foreign(
                ep,
                2,
                { (*p.borrow())[(0) as usize] },
                Ptr::<epoll_event>::null(),
            )
        })
    );
    printf!(
        b"%d %d\n",
        ({
            epoll_ctl_foreign(
                ep,
                2,
                { (*p.borrow())[(0) as usize] },
                Ptr::<epoll_event>::null(),
            )
        }),
        (((libcc2rs::cpp2rust_errno().read()) == libc::ENOENT) as i32)
    );
    FdRegistry::close((fd));
    FdRegistry::close((ep));
    FdRegistry::close(({ (*p.borrow())[(0) as usize] }));
    FdRegistry::close(({ (*p.borrow())[(1) as usize] }));
    return 0;
}
libcc2rs::foreign_struct!(rusage);
libcc2rs::foreign_struct!(anon_0);
libcc2rs::foreign_struct!(anon_1);
libcc2rs::foreign_struct!(anon_2);
libcc2rs::foreign_struct!(anon_3);
libcc2rs::foreign_struct!(anon_4);
libcc2rs::foreign_struct!(anon_5);
libcc2rs::foreign_struct!(anon_6);
libcc2rs::foreign_struct!(anon_7);
libcc2rs::foreign_struct!(anon_8);
libcc2rs::foreign_struct!(anon_9);
libcc2rs::foreign_struct!(anon_10);
libcc2rs::foreign_struct!(anon_11);
libcc2rs::foreign_struct!(anon_12);
libcc2rs::foreign_struct!(anon_13);
libcc2rs::foreign_struct!(rlimit);
libcc2rs::foreign_struct!(itimerval);
libcc2rs::foreign_struct!(sysinfo);
libcc2rs::foreign_struct!(itimerspec);
libcc2rs::foreign_struct!(epoll_event);
libcc2rs::foreign_struct!(epoll_data);
::libcc2rs::foreign_function!(getrusage_foreign = getrusage(a0: i32 , a1: Ptr< rusage > , ) -> i32 );
::libcc2rs::foreign_function!(getrlimit_foreign = getrlimit(a0: u32 , a1: Ptr< rlimit > , ) -> i32 );
::libcc2rs::foreign_function!(setitimer_foreign = setitimer(a0: u32 , a1: Ptr< itimerval > , a2: Ptr< itimerval > , ) -> i32 );
::libcc2rs::foreign_function!(getitimer_foreign = getitimer(a0: u32 , a1: Ptr< itimerval > , ) -> i32 );
::libcc2rs::foreign_function!(sysinfo_foreign = sysinfo(a0: Ptr< sysinfo > , ) -> i32 );
::libcc2rs::foreign_function!(timerfd_settime_foreign = timerfd_settime(a0: i32 , a1: i32 , a2: Ptr< itimerspec > , a3: Ptr< itimerspec > , ) -> i32 );
::libcc2rs::foreign_function!(epoll_ctl_foreign = epoll_ctl(a0: i32 , a1: i32 , a2: i32 , a3: Ptr< epoll_event > , ) -> i32 );
::libcc2rs::foreign_function!(epoll_wait_foreign = epoll_wait(a0: i32 , a1: Ptr< epoll_event > , a2: i32 , a3: i32 , ) -> i32 );
pub fn __cpp2rust_init_globals() {}
