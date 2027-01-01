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
#[byte_size(2)]
pub struct U16 {
    #[offset(0)]
    #[byte_size(2)]
    #[array_len(2)]
    pub v: Box<[u8]>,
}
impl U16 {
    pub fn to_u32(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.const_cast();
        return ((((array_elem!(this, v, 0).read()) as i32) << 8)
            | ((array_elem!(this, v, 1).read()) as i32)) as u32;
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct Rec {
    #[offset(0)]
    #[byte_size(2)]
    pub sel: U16,
    #[offset(2)]
    #[byte_size(2)]
    pub off: U16,
}
impl Rec {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Rec>>) {
        let o = o.const_cast();
        field!(this, sel).write(<U16>::default());
        field!(this, off).write(<U16>::default());
        Rec::copy_assign(
            LvalueRef::bind((this).clone()),
            LvalueRef::bind((o).clone()),
        );
    }
    pub fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<Rec>>) {
        let this = this.as_pointer();
        let o = o.const_cast();
        field!(this, sel).write(field!(o, sel).cloned());
        field!(this, off).write(field!(o, off).cloned());
    }
}
impl CopyAssignable for Rec {
    fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        Rec::copy_assign(this.clone(), LvalueRef::bind(src.const_cast()));
        this
    }
}
impl MoveAssignable for Rec {
    fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        Rec::copy_assign(this.clone(), LvalueRef::bind(src.as_pointer()));
        this
    }
}
impl Default for Rec {
    fn default() -> Self {
        {
            Rec {
                sel: <U16>::default(),
                off: <U16>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct F4 {
    #[offset(0)]
    #[byte_size(2)]
    pub format: U16,
    #[offset(2)]
    #[byte_size(2)]
    pub length: U16,
    #[offset(4)]
    #[byte_size(4)]
    #[array_len(2)]
    pub x: Box<[U16]>,
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct F14 {
    #[offset(0)]
    #[byte_size(2)]
    pub format: U16,
    #[offset(2)]
    #[byte_size(2)]
    pub count: U16,
    #[offset(4)]
    #[byte_size(4)]
    #[array_len(1)]
    pub recs: Box<[Rec]>,
}
impl F14 {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<F14>>) {
        let _a0 = _a0.const_cast();
        field!(this, format).write(field!(_a0, format).cloned());
        field!(this, count).write(field!(_a0, count).cloned());
        for __tmp_0 in 0..1 {
            Rec::constructor_2(
                field_ptr!(this, recs).decay().offset(__tmp_0),
                LvalueRef::bind(array_field_ptr!(_a0, recs).offset(__tmp_0)),
            );
        }
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<F14>) {
        let _a0 = _a0.as_pointer();
        field!(this, format).write({ (*_a0.upgrade().deref()).format.clone() });
        field!(this, count).write({ (*_a0.upgrade().deref()).count.clone() });
        for __tmp_1 in 0..1 {
            Rec::constructor_2(
                field_ptr!(this, recs).decay().offset(__tmp_1),
                LvalueRef::bind(array_field_ptr!(_a0, recs).offset(__tmp_1)),
            );
        }
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for F14 {
    fn default() -> Self {
        {
            F14 {
                format: <U16>::default(),
                count: <U16>::default(),
                recs: (0..1).map(|_| <Rec>::default()).collect::<Box<[Rec]>>(),
            }
        }
    }
}
#[derive(
    TypeTraits,
    VaArg,
    FnPtrArg,
    Destructible,
    TriviallyDestructible,
    CopyAssignable,
    MoveAssignable,
    Record,
    Clone,
    ZeroInitialization,
)]
#[byte_size(8)]
pub struct anon_0 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_0 {
    pub fn format(this: Ptr<Self>) -> Ptr<U16> {
        this.reinterpret_cast()
    }
    pub fn f4(this: Ptr<Self>) -> Ptr<F4> {
        this.reinterpret_cast()
    }
    pub fn f14(this: Ptr<Self>) -> Ptr<F14> {
        this.reinterpret_cast()
    }
}
impl Default for anon_0 {
    fn default() -> Self {
        <anon_0 as ZeroInitialization>::zero_init()
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct Sub {
    #[offset(0)]
    #[byte_size(8)]
    pub u: anon_0,
}
thread_local!(
    pub static data_1: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(
        b"\0\x01\0\x04\0\x08\x01\x02\0\x03\0\x0e\0\x01\0\x07\0\t\0",
    )));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut s: Ptr<Sub> = data_1
        .with(|v| v.decay())
        .offset((2) as isize)
        .reinterpret_cast::<Sub>();
    printf!(
        b"%u %u %u %u\n",
        { U16::to_u32(LvalueRef::bind((anon_0::format(field_ptr!(s, u))).clone()),) },
        {
            U16::to_u32(LvalueRef::bind(field_ptr!(
                anon_0::f4(field_ptr!(s, u)),
                length
            )))
        },
        {
            U16::to_u32(LvalueRef::bind(
                array_field_ptr!(anon_0::f4(field_ptr!(s, u)), x).offset((0) as isize),
            ))
        },
        {
            U16::to_u32(LvalueRef::bind(
                array_field_ptr!(anon_0::f4(field_ptr!(s, u)), x).offset((1) as isize),
            ))
        }
    );
    let mut t: Ptr<Sub> = data_1
        .with(|v| v.decay())
        .offset((10) as isize)
        .reinterpret_cast::<Sub>();
    if ({ U16::to_u32(LvalueRef::bind((anon_0::format(field_ptr!(t, u))).clone())) }) == 14_u32 {
        let mut f: Ptr<F14> = (anon_0::f14(field_ptr!(t, u))).clone();
        printf!(
            b"%u %u %u\n",
            { U16::to_u32(LvalueRef::bind(field_ptr!(f, count)),) },
            {
                U16::to_u32(LvalueRef::bind(field_ptr!(
                    array_field_ptr!(f, recs).offset((0) as isize),
                    sel
                )))
            },
            {
                U16::to_u32(LvalueRef::bind(field_ptr!(
                    array_field_ptr!(f, recs).offset((0) as isize),
                    off
                )))
            }
        );
    }
    object!(
        r,
        Rec::constructor_2(LvalueRef::bind(
            array_field_ptr!(anon_0::f14(field_ptr!(t, u)), recs).offset((0) as isize)
        ))
    );
    printf!(b"%u\n", {
        U16::to_u32(LvalueRef::bind(field_ptr!(r.as_pointer(), off)))
    });
    0
}
pub fn __cpp2rust_init_globals() {
    let _ = data_1.with(|_| ());
}
