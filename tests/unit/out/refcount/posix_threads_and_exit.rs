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
pub fn before_0() {
    printf!(b"before\n");
    libcc2rs::c_fflush((libcc2rs::c_stdout()));
}
pub fn before2_1() {
    printf!(b"before2\n");
    libcc2rs::c_fflush((libcc2rs::c_stdout()));
}
pub fn parent_2() {
    printf!(b"parent\n");
    libcc2rs::c_fflush((libcc2rs::c_stdout()));
}
pub fn child_3() {
    libcc2rs::cpp2rust_quick_exit((4));
}
pub fn bye_4() {
    printf!(b"bye\n");
}
pub fn bye2_5() {
    printf!(b"bye2\n");
    libcc2rs::c_fflush((libcc2rs::c_stdout()));
}
pub fn work_6(mut arg: AnyPtr) -> AnyPtr {
    let name: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..16).map(|_| 0_i8).collect::<Box<[i8]>>()));
    libcc2rs::c_pthread_setname_np(
        (libcc2rs::thread_id()),
        (Ptr::<i8>::from_string_literal(b"helper")),
    );
    libcc2rs::c_pthread_getname_np(
        (libcc2rs::thread_id()),
        (name.decay()),
        (::std::mem::size_of::<[i8; 16]>()),
    );
    printf!(
        b"%s %d\n",
        name.decay(),
        (arg.reinterpret_cast::<i32>().read())
    );
    ();
    return (AnyPtr::default());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let attr: Value<PthreadAttr> = Rc::new(RefCell::new(Default::default()));
    let size: Value<usize> = Rc::new(RefCell::new(0_usize));
    {
        (attr.as_pointer()).write(Default::default());
        0
    };
    printf!(
        b"%d ",
        libcc2rs::c_pthread_attr_setstacksize((attr.as_pointer()), ((1 << 20) as usize))
    );
    libcc2rs::c_pthread_attr_getstacksize((attr.as_pointer()), (size.as_pointer()));
    printf!(
        b"%zu %d\n",
        { (*size.borrow()) },
        ((libcc2rs::c_pthread_attr_setstacksize((attr.as_pointer()), (1_usize)) != 0) as i32)
    );
    let old: Value<i32> = Rc::new(RefCell::new(0_i32));
    let x: Value<i32> = Rc::new(RefCell::new(5));
    libcc2rs::c_pthread_setcancel((1_i32), (old.as_pointer()), false);
    printf!(b"%d ", (((*old.borrow()) == (0_i32)) as i32));
    libcc2rs::c_pthread_setcancel(({ (*old.borrow()) }), (old.as_pointer()), false);
    printf!(b"%d\n", (((*old.borrow()) == (1_i32)) as i32));
    let t: Value<u64> = Rc::new(RefCell::new(0_u64));
    libcc2rs::c_pthread_create(
        (t.as_pointer()),
        (attr.as_pointer()),
        (FnPtr::<fn(AnyPtr) -> AnyPtr>::new(work_6)),
        ((x.as_pointer()).to_any()),
    );
    libcc2rs::c_pthread_join(({ (*t.borrow()) }), (Ptr::<AnyPtr>::null()));
    let name: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..16).map(|_| 0_i8).collect::<Box<[i8]>>()));
    libcc2rs::c_pthread_setname_np(
        (libcc2rs::thread_id()),
        (Ptr::<i8>::from_string_literal(b"main-thread")),
    );
    libcc2rs::c_pthread_getname_np(
        (libcc2rs::thread_id()),
        (name.decay()),
        (::std::mem::size_of::<[i8; 16]>()),
    );
    printf!(
        b"%s %d\n",
        name.decay(),
        ((libcc2rs::c_pthread_setname_np(
            (libcc2rs::thread_id()),
            (Ptr::<i8>::from_string_literal(b"a name that is too long"))
        ) != 0) as i32)
    );
    let mut f: Ptr<CFile> = libcc2rs::c_tmpfile();
    let a: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(b"abc\0")));
    let b: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(b"defg\0")));
    let c: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_i8; 8])));
    let v: Value<Box<[libcc2rs::Iovec]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        ({
            let mut __record: libcc2rs::Iovec = Default::default();
            __record.iov_base = (a.decay()).to_any();
            __record.iov_len = 3_usize;
            __record
        }),
        ({
            let mut __record: libcc2rs::Iovec = Default::default();
            __record.iov_base = (b.decay()).to_any();
            __record.iov_len = 4_usize;
            __record
        }),
    ])));
    printf!(
        b"%zd ",
        libcc2rs::c_pwritev(
            ((f).with(|__f| __f.fd)),
            (v.decay()),
            (2),
            (2 as ::libc::off_t)
        )
    );
    let r: Value<libcc2rs::Iovec> = Rc::new(RefCell::new(
        ({
            let mut __record: libcc2rs::Iovec = Default::default();
            __record.iov_base = (c.decay()).to_any();
            __record.iov_len = 5_usize;
            __record
        }),
    ));
    printf!(
        b"%zd %s\n",
        libcc2rs::c_preadv(
            ((f).with(|__f| __f.fd)),
            (r.as_pointer()),
            (1),
            (3 as ::libc::off_t)
        ),
        c.decay()
    );
    libcc2rs::c_fclose(((f).clone()));
    libcc2rs::c_pthread_atfork(
        (FnPtr::<fn()>::new(before_0)),
        (FnPtr::<fn()>::new(parent_2)),
        (FnPtr::<fn()>::null()),
    );
    libcc2rs::c_pthread_atfork(
        (FnPtr::<fn()>::new(before2_1)),
        (FnPtr::<fn()>::null()),
        (FnPtr::<fn()>::new(child_3)),
    );
    libcc2rs::c_fflush((libcc2rs::c_stdout()));
    let mut p: i32 = libcc2rs::c_fork();
    let status: Value<i32> = Rc::new(RefCell::new(0_i32));
    libcc2rs::c_waitpid((p), (status.as_pointer()), (0));
    printf!(b"%d\n", (((*status.borrow()) & 65280) >> 8));
    libcc2rs::c_at_quick_exit((FnPtr::<fn()>::new(bye2_5)));
    libcc2rs::c_at_quick_exit((FnPtr::<fn()>::new(bye_4)));
    libcc2rs::c_quick_exit((0));
    0
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
