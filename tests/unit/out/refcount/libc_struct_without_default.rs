extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(56)]
pub struct msghdr {
    #[offset(0)]
    #[byte_size(8)]
    pub msg_name: AnyPtr,
    #[offset(8)]
    pub msg_namelen: libc::socklen_t,
    #[offset(16)]
    #[byte_size(8)]
    pub msg_iov: Ptr<libcc2rs::Iovec>,
    #[offset(24)]
    pub msg_iovlen: usize,
    #[offset(32)]
    #[byte_size(8)]
    pub msg_control: AnyPtr,
    #[offset(40)]
    pub msg_controllen: usize,
    #[offset(48)]
    pub msg_flags: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct cmsghdr {
    #[offset(0)]
    pub cmsg_len: usize,
    #[offset(8)]
    pub cmsg_level: i32,
    #[offset(12)]
    pub cmsg_type: i32,
    #[offset(16)]
    #[byte_size(0)]
    #[array_len(0)]
    pub __cmsg_data: Box<[u8]>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(64)]
pub struct mmsghdr {
    #[offset(0)]
    #[byte_size(56)]
    pub msg_hdr: msghdr,
    #[offset(56)]
    pub msg_len: u32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct UserDefined {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(1)]
    pub a: Box<[i32]>,
    #[offset(8)]
    #[byte_size(24)]
    pub v: CxxVector<i32>,
}
impl UserDefined {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<UserDefined>) {
        let _a0 = _a0.as_pointer();
        {
            (field_ptr!(this, a)).write((0..1).map(|_| ZeroInitialization::zero_init()).collect());
            let __p: Ptr<i32> = (field_ptr!(this, a)).decay();
            for __i in 0..1 {
                Constructor::construct(
                    __p.offset(__i),
                    ((field_ref!(_a0, a).decay()).offset(__i).bind_rvalue(),),
                );
            }
        };
        CxxVector::construct((field_ptr!(this, v)), ((field_ptr!(_a0, v)).bind_rvalue(),));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, a).write(Box::<[i32]>::from(std::array::from_fn::<_, 1, _>(|_| {
            0_i32
        })));
        CxxVector::construct((field_ptr!(this, v)), ());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct FieldIsLibcType {
    #[offset(0)]
    #[byte_size(16)]
    pub addr: libcc2rs::Sockaddr,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let p: Value<libcc2rs::Pollfd> = Rc::new(RefCell::new(Default::default()));
    (*p.borrow_mut()).fd = -1_i32;
    (*p.borrow_mut()).events = 0_i16;
    (*p.borrow_mut()).revents = 2_i16;
    assert!(({ (*p.borrow()).fd } == -1_i32));
    assert!((({ (*p.borrow()).events } as i32) == 0));
    assert!((({ (*p.borrow()).revents } as i32) == 2));
    let ia: Value<libcc2rs::InAddr> = Rc::new(RefCell::new(Default::default()));
    (*ia.borrow_mut()).s_addr = (1 as ::libc::in_addr_t);
    assert!(({ (*ia.borrow()).s_addr } == (1 as ::libc::in_addr_t)));
    let t: Value<libcc2rs::Tm> = Rc::new(RefCell::new(Default::default()));
    (*t.borrow_mut()).tm_year = 124;
    (*t.borrow_mut()).tm_mon = 5;
    (*t.borrow_mut()).tm_mday = 15;
    assert!(({ (*t.borrow()).tm_year } == 124));
    assert!(({ (*t.borrow()).tm_mon } == 5));
    assert!(({ (*t.borrow()).tm_mday } == 15));
    let st: Value<libcc2rs::Stat> = Rc::new(RefCell::new(Default::default()));
    (*st.borrow_mut()).st_size = (1024 as ::libc::off_t);
    assert!(({ (*st.borrow()).st_size } == (1024 as ::libc::off_t)));
    object!(ud, UserDefined::constructor_1());
    elem!(field_ref!(ud.as_pointer(), a).decay(), 0_usize).write(3);
    assert!(((elem!(field_ref!(ud.as_pointer(), a).decay(), 0_usize).read()) == 3));
    assert!(({ (((*ud.borrow()).v).size() == 0_usize) }));
    let mut filt: FieldIsLibcType = <FieldIsLibcType>::default();
    filt.addr.sa_family = 2_u16;
    assert!(((filt.addr.sa_family as i32) == 2));
    return 0;
}
libcc2rs::foreign_struct!(cmsghdr);
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
