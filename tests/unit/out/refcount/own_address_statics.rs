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
        return if field!(this, p).cloned() == this {
            field!(this, v).read()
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
thread_local!(
    static __static_tmp_0: Value<Self_> = {
        let __v: Value<Self_> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Self_::constructor_1(__v.as_pointer());
        __v
    };
    pub static ext_1: Ptr<Self_> = __static_tmp_0.with(Value::as_pointer);
);
thread_local!(
    static __static_tmp_1: Value<Self_> = {
        let __v: Value<Self_> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Self_::constructor_1(__v.as_pointer());
        __v
    };
    pub static h_2: Value<Holder> = Rc::new(RefCell::new(Holder {
        r: __static_tmp_1.with(Value::as_pointer),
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
thread_local!(
    pub static a_4: Value<Loop> = Rc::new(RefCell::new(Loop {
        next: (b_3.with(|v| v.as_pointer())),
        v: 1,
    }));
);
thread_local!(
    pub static b_3: Value<Loop> = <Value<Loop> as ZeroInitialization>::zero_init();
);
fn __init_b_3() {
    {
        (field_ptr!(b_3.with(Value::clone).as_pointer(), next)).write(a_4.with(|v| v.as_pointer()));
        (field_ptr!(b_3.with(Value::clone).as_pointer(), v)).write(2);
    };
}
thread_local!(
    pub static self_5: Value<i32> = Rc::new(RefCell::new(
        ((::std::mem::size_of::<i32>() as usize).wrapping_add(1_usize)) as i32,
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
thread_local!(
    pub static si_6: Value<SI> = <Value<SI> as ZeroInitialization>::zero_init();
);
fn __init_si_6() {
    {
        (field_ptr!(si_6.with(Value::clone).as_pointer(), me)).write(si_6.with(|v| v.as_pointer()));
    };
}
thread_local!(
    pub static vp_7: Value<AnyPtr> = <Value<AnyPtr> as ZeroInitialization>::zero_init();
);
fn __init_vp_7() {
    (vp_7.with(Value::clone).as_pointer()).write((vp_7.with(|v| v.as_pointer())).to_any());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    printf!(
        b"%d %d %d %d %d %d\n",
        { Self_::get(LvalueRef::bind((ext_1.with(Ptr::clone)).clone()),) },
        {
            Self_::get(LvalueRef::bind(
                ({ (*h_2.with(Value::clone).borrow()).r.clone() }).clone(),
            ))
        },
        field!({ (*a_4.with(Value::clone).borrow()).next.clone() }, v).read(),
        field!({ (*b_3.with(Value::clone).borrow()).next.clone() }, v).read(),
        self_5.with(|rc| *rc.borrow()),
        ({ { (*si_6.with(Value::clone).borrow()).me.clone() } } == {
            si_6.with(|v| v.as_pointer())
        }) as i32
    );
    printf!(
        b"%d\n",
        ((*vp_7.with(Value::clone).borrow()) == (vp_7.with(|v| v.as_pointer())).to_any()) as i32
    );
    printf!(b"%zu\n", 4_usize);
    printf!(
        b"%d\n",
        ({ { (*lsi_8.with(Value::clone).borrow()).me.clone() } } == {
            lsi_8.with(|v| v.as_pointer())
        }) as i32
    );
    return 0;
}
thread_local!(
    static lsi_8: Value<SI> = <Value<SI> as ZeroInitialization>::zero_init();
);
fn __init_lsi_8() {
    {
        (field_ptr!(lsi_8.with(Value::clone).as_pointer(), me))
            .write(lsi_8.with(|v| v.as_pointer()));
    };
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
    __init_b_3();
    __init_si_6();
    __init_vp_7();
    __init_lsi_8();
    let _ = in_place_index_0.with(|_| ());
    let _ = ext_1.with(|_| ());
    let _ = h_2.with(|_| ());
    let _ = a_4.with(|_| ());
    let _ = b_3.with(|_| ());
    let _ = self_5.with(|_| ());
    let _ = si_6.with(|_| ());
    let _ = vp_7.with(|_| ());
}
