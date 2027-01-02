extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static in_place_index_0: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
pub fn next_1() -> i32 {
    return *(*counter_2.with(Value::clone).borrow_mut()).prefix_inc();
}
thread_local!(
    static counter_2: Value<i32> = Rc::new(RefCell::new(0));
);
pub fn marker_3(mut tag: u8) -> u8 {
    return (((tag as i32) << 3) | 2) as u8;
}
thread_local!(
    pub static signature_4: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        { marker_3(1_u8) },
        4_u8,
        ('B' as i8) as u8,
    ])));
);
thread_local!(
    pub static single_5: Value<u8> = Rc::new(RefCell::new({ marker_3(2_u8) }));
);
thread_local!(
    pub static from_call_6: Value<i32> = Rc::new(RefCell::new({ next_1() }));
);
thread_local!(
    pub static depends_on_call_7: Value<i32> =
        Rc::new(RefCell::new(from_call_6.with(|rc| *rc.borrow()) + 1));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Ctor {
    #[offset(0)]
    pub v: i32,
}
impl Ctor {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut x: i32) {
        field!(this, v).write(x);
    }
}
impl Default for Ctor {
    fn default() -> Self {
        { Ctor { v: ({ next_1() }) } }
    }
}
thread_local!(
    pub static default_ctor_8: Value<Ctor> = Rc::new(RefCell::new(<Ctor>::default()));
);
thread_local!(
    pub static arg_ctor_9: Value<Ctor> = Rc::new(RefCell::new({
        let __v: Value<Ctor> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Ctor::constructor_2(__v.as_pointer(), 7);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
thread_local!(
    pub static str_10: Value<Vec<i8>> = {
        let __static: Value<Vec<i8>> = Rc::new(RefCell::new({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"abc")).to_c_bytes();
            __bytes.push(0);
            __bytes
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                str_10.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    pub static inline_member_12: Value<Ctor> = Rc::new(RefCell::new({
        let __v: Value<Ctor> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Ctor::constructor_2(__v.as_pointer(), 5);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Holder {}
thread_local!(
    pub static member_11: Value<i32> = Rc::new(RefCell::new({ next_1() }));
);
pub fn local_static_13() -> i32 {
    let _ = once_14.with(|_| ());
    let _ = local_ctor_15.with(|_| ());
    return once_14.with(|rc| *rc.borrow()) + { local_ctor_15.with(|rc| *rc.borrow()).v };
}
thread_local!(
    static once_14: Value<i32> = Rc::new(RefCell::new({ next_1() }));
);
thread_local!(
    static local_ctor_15: Value<Ctor> = Rc::new(RefCell::new({
        let __v: Value<Ctor> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Ctor::constructor_2(__v.as_pointer(), 3);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Singleton {
    #[offset(0)]
    pub hits: i32,
}
impl Singleton {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn instance() -> LvalueRef<Singleton> {
        let _ = s_16.with(|_| ());
        return LvalueRef::bind(s_16.with(|v| v.as_pointer()));
    }
}
impl Default for Singleton {
    fn default() -> Self {
        { Singleton { hits: 0 } }
    }
}
thread_local!(
    static s_16: Value<Singleton> = Rc::new(RefCell::new(<Singleton>::default()));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    assert!(
        (({
            let __idx0 = (0) as usize;
            signature_4.with(|rc| rc.borrow()[__idx0])
        }) as i32)
            == 10
    );
    assert!(
        (({
            let __idx0 = (1) as usize;
            signature_4.with(|rc| rc.borrow()[__idx0])
        }) as i32)
            == 4
    );
    assert!((single_5.with(|rc| *rc.borrow()) as i32) == 18);
    assert!(from_call_6.with(|rc| *rc.borrow()) == 1);
    assert!(depends_on_call_7.with(|rc| *rc.borrow()) == 2);
    assert!({ default_ctor_8.with(|rc| *rc.borrow()).v } == 2);
    assert!({ arg_ctor_9.with(|rc| *rc.borrow()).v } == 7);
    assert!({
        (Ptr::<i8>::from_string_literal(b"abc")).with_c_str(|__s| {
            (*str_10.with(Value::clone).borrow())[..(*str_10.with(Value::clone).borrow())
                .len()
                .saturating_sub(1)]
                == *__s
        })
    });
    assert!(member_11.with(|rc| *rc.borrow()) == 3);
    assert!({ inline_member_12.with(|rc| *rc.borrow()).v } == 5);
    assert!(({ local_static_13() }) == 7);
    assert!(({ local_static_13() }) == 7);
    field!(({ Singleton::instance() }).as_pointer(), hits).with_mut(|__v| __v.postfix_inc());
    field!(({ Singleton::instance() }).as_pointer(), hits).with_mut(|__v| __v.postfix_inc());
    assert!(field!(({ Singleton::instance() }).as_pointer(), hits).read() == 2);
    assert!(
        (({ Singleton::instance() }).as_pointer()) == (({ Singleton::instance() }).as_pointer())
    );
    return 0;
}
#[derive(
    Clone,
    Copy,
    Default,
    ByteRepr,
    VaArg,
    FnPtrArg,
    ZeroInitialization,
    Destructible,
    TriviallyDestructible,
)]
#[byte_size(1)]
pub struct std_in_place_index_t_0_;
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
    let _ = signature_4.with(|_| ());
    let _ = single_5.with(|_| ());
    let _ = from_call_6.with(|_| ());
    let _ = depends_on_call_7.with(|_| ());
    let _ = default_ctor_8.with(|_| ());
    let _ = arg_ctor_9.with(|_| ());
    let _ = str_10.with(|_| ());
    let _ = inline_member_12.with(|_| ());
    let _ = member_11.with(|_| ());
}
