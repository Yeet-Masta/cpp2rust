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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Self_ {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<Self_>,
}
impl Self_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn id(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return ({ field!(this, p).cloned() } == { self_0.with(|v| v.as_pointer()) }) as i32;
    }
}
impl Default for Self_ {
    fn default() -> Self {
        {
            Self_ {
                p: (self_0.with(|v| v.as_pointer())),
            }
        }
    }
}
thread_local!(
    pub static self_0: Value<Self_> = <Value<Self_> as ZeroInitialization>::zero_init();
);
fn __init_self_0() {
    (self_0.with(Value::clone).as_pointer()).write(<Self_>::default());
}
thread_local!(
    pub static other_1: Value<Self_> = Rc::new(RefCell::new(<Self_>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct Ring {
    #[offset(0)]
    #[byte_size(8)]
    pub next: Ptr<Ring>,
    #[offset(8)]
    #[byte_size(8)]
    pub prev: Ptr<Ring>,
    #[offset(16)]
    pub n: i32,
}
impl Ring {
    pub fn constructor_1(this: Ptr<Self>, mut n: i32) {
        field!(this, next).write((this).clone());
        field!(this, prev).write((this).clone());
        field!(this, n).write(n);
    }
    pub fn add(this: LvalueRef<Self>, r: LvalueRef<Ring>) {
        let this = this.as_pointer();
        let r = r.as_pointer();
        field!(r, next).write(field!(this, next).cloned());
        field!(r, prev).write((this).clone());
        field!(field!(this, next).cloned(), prev).write((r).clone());
        field!(this, next).write((r).clone());
    }
}
thread_local!(
    pub static head_2: Value<Ring> = <Value<Ring> as ZeroInitialization>::zero_init();
);
fn __init_head_2() {
    Ring::constructor_1(head_2.with(Value::clone).as_pointer(), 0);
}
thread_local!(
    pub static tail_3: Value<Ring> = <Value<Ring> as ZeroInitialization>::zero_init();
);
fn __init_tail_3() {
    Ring::constructor_1(tail_3.with(Value::clone).as_pointer(), 9);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Holder {}
thread_local!(
    pub static ring_4: Value<Ring> = <Value<Ring> as ZeroInitialization>::zero_init();
);
fn __init_ring_4() {
    Ring::constructor_1(ring_4.with(Value::clone).as_pointer(), 3);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Link {
    #[offset(0)]
    #[byte_size(8)]
    pub to: Ptr<Link>,
}
thread_local!(
    pub static a_6: Value<Link> = Rc::new(RefCell::new(Link {
        to: (b_5.with(|v| v.as_pointer())),
    }));
);
thread_local!(
    pub static b_5: Value<Link> = <Value<Link> as ZeroInitialization>::zero_init();
);
fn __init_b_5() {
    {
        (field_ptr!(b_5.with(Value::clone).as_pointer(), to)).write(a_6.with(|v| v.as_pointer()));
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    printf!(
        b"%d %d %d\n",
        { Self_::id(LvalueRef::bind(self_0.with(|v| v.as_pointer())),) },
        { Self_::id(LvalueRef::bind(other_1.with(|v| v.as_pointer())),) },
        ({ { (*other_1.with(Value::clone).borrow()).p.clone() } } == {
            self_0.with(|v| v.as_pointer())
        }) as i32
    );
    object!(x, Ring::constructor_1(1));
    object!(y, Ring::constructor_1(2));
    {
        Ring::add(
            LvalueRef::bind(head_2.with(|v| v.as_pointer())),
            LvalueRef::bind(x.as_pointer()),
        )
    };
    {
        Ring::add(
            LvalueRef::bind(head_2.with(|v| v.as_pointer())),
            LvalueRef::bind(y.as_pointer()),
        )
    };
    {
        let mut r: Ptr<Ring> = { (*head_2.with(Value::clone).borrow()).next.clone() };
        'loop_: while { (r).clone() } != { head_2.with(|v| v.as_pointer()) } {
            'for_body: {
                printf!(b"%d ", field!(r, n).read());
            }
            r = field!(r, next).cloned();
        }
    }
    printf!(
        b"%d %d %d\n",
        ({ { (*tail_3.with(Value::clone).borrow()).next.clone() } } == {
            tail_3.with(|v| v.as_pointer())
        }) as i32,
        field!({ (*ring_4.with(Value::clone).borrow()).prev.clone() }, n).read(),
        ({ field!({ (*a_6.with(Value::clone).borrow()).to.clone() }, to).cloned() } == {
            a_6.with(|v| v.as_pointer())
        }) as i32
    );
    printf!(
        b"%d\n",
        field!(
            field!(
                { (*local_7.with(Value::clone).borrow()).next.clone() },
                prev
            )
            .cloned(),
            n
        )
        .read()
    );
    0
}
thread_local!(
    static local_7: Value<Ring> = <Value<Ring> as ZeroInitialization>::zero_init();
);
fn __init_local_7() {
    Ring::constructor_1(local_7.with(Value::clone).as_pointer(), 5);
}
pub fn __cpp2rust_init_globals() {
    __init_self_0();
    __init_head_2();
    __init_tail_3();
    __init_ring_4();
    __init_b_5();
    __init_local_7();
    let _ = self_0.with(|_| ());
    let _ = other_1.with(|_| ());
    let _ = head_2.with(|_| ());
    let _ = tail_3.with(|_| ());
    let _ = ring_4.with(|_| ());
    let _ = a_6.with(|_| ());
    let _ = b_5.with(|_| ());
}
