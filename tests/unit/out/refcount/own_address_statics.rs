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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Self_ {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<Self_>,
    #[offset(8)]
    pub v: i32,
}
impl Self_ {
    pub fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return if (this.with(|__s| __s.p.clone()) == this) {
            this.with(|__s| __s.v)
        } else {
            -1_i32
        };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, p).write((this).clone());
        field!(this, v).write(3);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct CD {
    #[offset(0)]
    pub c: i8,
    #[offset(4)]
    pub d: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Holder {
    #[offset(0)]
    #[byte_size(8)]
    pub r: Ptr<Self_>,
}
libcc2rs::shared_static!(
    static __tmp_0: Value<Self_> = {
        let __v: Value<Self_> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Self_::constructor_1(__v.as_pointer());
        __v
    };
    pub static ext_0: Ptr<Self_> = __tmp_0.with(Value::as_pointer);
);
libcc2rs::shared_static!(
    static __tmp_1: Value<Self_> = {
        let __v: Value<Self_> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Self_::constructor_1(__v.as_pointer());
        __v
    };
    pub static h_1: Value<Holder> = Rc::new(RefCell::new(Holder {
        r: __tmp_1.with(Value::as_pointer),
    }));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct Loop {
    #[offset(0)]
    #[byte_size(8)]
    pub next: Ptr<Loop>,
    #[offset(8)]
    pub v: i32,
}
libcc2rs::shared_static!(
    pub static a_3: Value<Loop> = Rc::new(RefCell::new(Loop {
        next: (b_2.with(|v| v.as_pointer())),
        v: 1,
    }));
);
libcc2rs::shared_static!(
    pub static b_2: Value<Loop> = <Value<Loop> as ZeroInitialization>::zero_init();
);
fn __init_b_2() {
    {
        (field_ptr!((b_2.with(Value::clone).as_pointer()), next))
            .write((a_3.with(|v| v.as_pointer())));
        (field_ptr!((b_2.with(Value::clone).as_pointer()), v)).write(2);
    };
}
libcc2rs::shared_static!(
    pub static self_4: Value<i32> = Rc::new(RefCell::new(
        (((::std::mem::size_of::<i32>() as usize).wrapping_add(1_usize)) as i32),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct SI {
    #[offset(0)]
    #[byte_size(8)]
    pub me: Ptr<SI>,
}
libcc2rs::shared_static!(
    pub static si_5: Value<SI> = <Value<SI> as ZeroInitialization>::zero_init();
);
fn __init_si_5() {
    {
        (field_ptr!((si_5.with(Value::clone).as_pointer()), me))
            .write((si_5.with(|v| v.as_pointer())));
    };
}
libcc2rs::shared_static!(
    pub static vp_6: Value<AnyPtr> = <Value<AnyPtr> as ZeroInitialization>::zero_init();
);
fn __init_vp_6() {
    (vp_6.with(Value::clone).as_pointer()).write((vp_6.with(|v| v.as_pointer())).to_any());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    printf!(
        b"%d %d %d %d %d %d\n",
        ({ Self_::get(LvalueRef::bind((ext_0.with(Ptr::clone)).clone()),) }),
        ({
            Self_::get(LvalueRef::bind(
                ({ (*h_1.with(Value::clone).borrow()).r.clone() }).clone(),
            ))
        }),
        { (*a_3.with(Value::clone).borrow()).next.clone() }.with(|__s| __s.v),
        { (*b_2.with(Value::clone).borrow()).next.clone() }.with(|__s| __s.v),
        self_4.with(|rc| *rc.borrow()),
        (({ { (*si_5.with(Value::clone).borrow()).me.clone() } } == {
            (si_5.with(|v| v.as_pointer()))
        }) as i32)
    );
    printf!(
        b"%d\n",
        (((*vp_6.with(Value::clone).borrow()) == (vp_6.with(|v| v.as_pointer())).to_any()) as i32)
    );
    printf!(b"%zu\n", 4_usize);
    printf!(
        b"%d\n",
        (({ { (*lsi_7.with(Value::clone).borrow()).me.clone() } } == {
            (lsi_7.with(|v| v.as_pointer()))
        }) as i32)
    );
    return 0;
}
libcc2rs::shared_static!(
    static lsi_7: Value<SI> = <Value<SI> as ZeroInitialization>::zero_init();
);
fn __init_lsi_7() {
    {
        (field_ptr!((lsi_7.with(Value::clone).as_pointer()), me))
            .write((lsi_7.with(|v| v.as_pointer())));
    };
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {
    __init_b_2();
    __init_si_5();
    __init_vp_6();
    __init_lsi_7();
    let _ = ext_0.with(|_| ());
    let _ = h_1.with(|_| ());
    let _ = a_3.with(|_| ());
    let _ = b_2.with(|_| ());
    let _ = self_4.with(|_| ());
    let _ = si_5.with(|_| ());
    let _ = vp_6.with(|_| ());
}
