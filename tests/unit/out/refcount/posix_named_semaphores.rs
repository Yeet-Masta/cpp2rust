extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(64)]
pub struct mq_attr {
    #[offset(0)]
    pub mq_flags: i64,
    #[offset(8)]
    pub mq_maxmsg: i64,
    #[offset(16)]
    pub mq_msgsize: i64,
    #[offset(24)]
    pub mq_curmsgs: i64,
    #[offset(32)]
    #[byte_size(32)]
    #[array_len(4)]
    pub __pad: Box<[i64]>,
}
libcc2rs::shared_static!(
    pub static shared_0: Value<Ptr<Semaphore>> = Rc::new(RefCell::new(Ptr::<Semaphore>::null()));
);
pub fn post_1(mut arg: AnyPtr) -> AnyPtr {
    libcc2rs::c_sem_post(({ (*shared_0.with(Value::clone).borrow()).clone() }));
    return arg;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let name: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..64).map(|_| 0_i8).collect::<Box<[i8]>>()));
    {
        let mut __tmp_0 = { name.decay() };
        let __b = (Ptr::<i8>::from_string_literal(b"/cpp2rust-sem-%d")).with_c_bytes(|__fmt| {
            libcc2rs::format_c(
                __fmt,
                &Box::<[VaArg]>::from([((::std::process::id() as i32) as i32).into()]),
            )
        });
        if (::std::mem::size_of::<[i8; 64]>()) > 0 {
            let __n = ::std::cmp::min(__b.len(), (::std::mem::size_of::<[i8; 64]>()) - 1);
            (__tmp_0).write_c_bytes(&__b[..__n]);
            elem!((__tmp_0), __n).write(0);
        }
        __b.len() as i32
    };
    let __rhs = libcc2rs::c_sem_open(
        (name.decay()),
        (::libc::O_CREAT | ::libc::O_EXCL),
        &Box::<[VaArg]>::from([(384).into(), (1).into()]),
    );
    shared_0.with(|rc| *rc.borrow_mut() = __rhs);
    printf!(
        b"%d\n",
        ((!((*shared_0.with(Value::clone).borrow()).is_null())) as i32)
    );
    printf!(
        b"%d %d\n",
        (((libcc2rs::c_sem_open(
            (name.decay()),
            (::libc::O_CREAT | ::libc::O_EXCL),
            &Box::<[VaArg]>::from([(384).into(), (1).into(),])
        ))
        .is_null()) as i32),
        (((libcc2rs::cpp2rust_errno().read()) == libc::EEXIST) as i32)
    );
    let value: Value<i32> = Rc::new(RefCell::new(0_i32));
    libcc2rs::c_sem_getvalue(
        ({ (*shared_0.with(Value::clone).borrow()).clone() }),
        (value.as_pointer()),
    );
    printf!(b"%d\n", (*value.borrow()));
    libcc2rs::c_sem_wait(({ (*shared_0.with(Value::clone).borrow()).clone() }));
    printf!(
        b"%d %d\n",
        libcc2rs::c_sem_trywait(({ (*shared_0.with(Value::clone).borrow()).clone() })),
        (((libcc2rs::cpp2rust_errno().read()) == libc::EAGAIN) as i32)
    );
    let t: Value<u64> = Rc::new(RefCell::new(0_u64));
    libcc2rs::c_pthread_create(
        (t.as_pointer()),
        (Ptr::<PthreadAttr>::null()),
        (FnPtr::<fn(AnyPtr) -> AnyPtr>::new(post_1)),
        (AnyPtr::default()),
    );
    libcc2rs::c_sem_wait(({ (*shared_0.with(Value::clone).borrow()).clone() }));
    libcc2rs::c_pthread_join(({ (*t.borrow()) }), (Ptr::<AnyPtr>::null()));
    let until: Value<libcc2rs::Timespec> = Rc::new(RefCell::new(Default::default()));
    {
        let mut __tmp_1 = { (until.as_pointer()) };
        match nix::time::clock_gettime(nix::time::ClockId::from_raw((libc::CLOCK_REALTIME))) {
            Ok(__ts) => {
                (__tmp_1).with_mut(|__t| {
                    __t.tv_sec = __ts.tv_sec() as i64;
                    __t.tv_nsec = __ts.tv_nsec() as i64;
                });
                0
            }
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        }
    };
    (*until.borrow_mut()).tv_nsec += 1000000_i64;
    if ({ (*until.borrow()).tv_nsec } >= 1000000000_i64) {
        (*until.borrow_mut()).tv_nsec -= 1000000000_i64;
        (*until.borrow_mut()).tv_sec.postfix_inc();
    }
    printf!(
        b"%d %d\n",
        libcc2rs::c_sem_timedwait(
            ({ (*shared_0.with(Value::clone).borrow()).clone() }),
            (until.as_pointer())
        ),
        (((libcc2rs::cpp2rust_errno().read()) == libc::ETIMEDOUT) as i32)
    );
    printf!(
        b"%d\n",
        libcc2rs::c_sem_close(({ (*shared_0.with(Value::clone).borrow()).clone() }))
    );
    printf!(b"%d\n", libcc2rs::c_sem_unlink((name.decay())));
    printf!(
        b"%d %d\n",
        libcc2rs::c_sem_unlink((name.decay())),
        (((libcc2rs::cpp2rust_errno().read()) == libc::ENOENT) as i32)
    );
    {
        let mut __tmp_2 = { name.decay() };
        let __b = (Ptr::<i8>::from_string_literal(b"/cpp2rust-mq-%d")).with_c_bytes(|__fmt| {
            libcc2rs::format_c(
                __fmt,
                &Box::<[VaArg]>::from([((::std::process::id() as i32) as i32).into()]),
            )
        });
        if (::std::mem::size_of::<[i8; 64]>()) > 0 {
            let __n = ::std::cmp::min(__b.len(), (::std::mem::size_of::<[i8; 64]>()) - 1);
            (__tmp_2).write_c_bytes(&__b[..__n]);
            elem!((__tmp_2), __n).write(0);
        }
        __b.len() as i32
    };
    let attr: Value<mq_attr> = Rc::new(RefCell::new(mq_attr {
        mq_flags: 0_i64,
        mq_maxmsg: 4_i64,
        mq_msgsize: 32_i64,
        mq_curmsgs: 0_i64,
        __pad: Box::<[_]>::from([0; 4]),
    }));
    let mut q: i32 = libcc2rs::c_mq_open(
        (name.decay()),
        ((::libc::O_CREAT | ::libc::O_RDWR) | ::libc::O_NONBLOCK),
        &Box::<[VaArg]>::from([(384).into(), (attr.as_pointer()).into()]),
    );
    if (q == (-1_i32 as i32)) {
        libcc2rs::c_perror((Ptr::<i8>::from_string_literal(b"mq_open")));
        return 1;
    }
    printf!(
        b"%d %d\n",
        ({ mq_send_foreign(q, Ptr::<i8>::from_string_literal(b"low"), 4_usize, 1_u32,) }),
        ({ mq_send_foreign(q, Ptr::<i8>::from_string_literal(b"high"), 5_usize, 9_u32,) })
    );
    let now: Value<mq_attr> = <Value<mq_attr>>::default();
    ({ mq_getattr_foreign(q, (now.as_pointer())) });
    printf!(
        b"%ld %ld %ld %d\n",
        { (*now.borrow()).mq_maxmsg },
        { (*now.borrow()).mq_msgsize },
        { (*now.borrow()).mq_curmsgs },
        ((({ (*now.borrow()).mq_flags } & 2048_i64) != 0_i64) as i32)
    );
    let buffer: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..32).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let priority: Value<u32> = Rc::new(RefCell::new(0_u32));
    let mut n: isize = ({
        mq_receive_foreign(
            q,
            buffer.decay(),
            ::std::mem::size_of::<[i8; 32]>(),
            (priority.as_pointer()),
        )
    });
    printf!(b"%zd %s %u\n", n, buffer.decay(), (*priority.borrow()));
    n = ({
        mq_receive_foreign(
            q,
            buffer.decay(),
            ::std::mem::size_of::<[i8; 32]>(),
            (priority.as_pointer()),
        )
    });
    printf!(b"%zd %s %u\n", n, buffer.decay(), (*priority.borrow()));
    n = ({
        mq_receive_foreign(
            q,
            buffer.decay(),
            ::std::mem::size_of::<[i8; 32]>(),
            Ptr::<u32>::null(),
        )
    });
    printf!(
        b"%zd %d\n",
        n,
        (((libcc2rs::cpp2rust_errno().read()) == libc::EAGAIN) as i32)
    );
    printf!(
        b"%d %d\n",
        ({ mq_close_foreign(q,) }),
        ({ mq_unlink_foreign(name.decay(),) })
    );
    return 0;
}
libcc2rs::foreign_struct!(mq_attr);
::libcc2rs::foreign_function!(mq_send_foreign = mq_send(a0: i32 , a1: Ptr< i8 > , a2: usize , a3: u32 , ) -> i32 );
::libcc2rs::foreign_function!(mq_getattr_foreign = mq_getattr(a0: i32 , a1: Ptr< mq_attr > , ) -> i32 );
::libcc2rs::foreign_function!(mq_receive_foreign = mq_receive(a0: i32 , a1: Ptr< i8 > , a2: usize , a3: Ptr< u32 > , ) -> isize );
::libcc2rs::foreign_function!(mq_close_foreign = mq_close(a0: i32 , ) -> i32 );
::libcc2rs::foreign_function!(mq_unlink_foreign = mq_unlink(a0: Ptr< i8 > [libcc2rs::ForeignExtent::String], ) -> i32 );
pub fn __cpp2rust_init_globals() {
    let _ = shared_0.with(|_| ());
}
