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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Mix_P_ {}
impl Mix_P_ {
    pub fn thiz(this: LvalueRef<Const<Self>>) -> Ptr<P> {
        let this = this.const_cast();
        return (this)
            .derived_ptr::<Both_P_>(offset_of_field!(Both_P_, __base))
            .derived_ptr::<P>(offset_of_field!(P, __base));
    }
    pub fn a(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!({ Mix_P_::thiz(LvalueRef::bind(this.clone()),) }, x).read();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Mix_Q_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Next_P_ {}
impl Next_P_ {
    pub fn thiz(this: LvalueRef<Self>) -> Ptr<P> {
        let this = this.as_pointer();
        return (this)
            .derived_ptr::<Both_P_>(offset_of_field!(Both_P_, __base_1))
            .derived_ptr::<P>(offset_of_field!(P, __base));
    }
    pub fn inc(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!({ Next_P_::thiz(LvalueRef::bind(this.clone()),) }, x)
            .with_mut(|__v| __v.postfix_inc());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Next_Q_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Both_P_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: Mix_P_,
    #[offset(0)]
    #[byte_size(1)]
    pub __base_1: Next_P_,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Both_Q_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: Mix_Q_,
    #[offset(0)]
    #[byte_size(1)]
    pub __base_1: Next_Q_,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct P {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: Both_P_,
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
impl P {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for P {
    fn default() -> Self {
        {
            P {
                __base: <Both_P_>::default(),
                x: 3,
                y: 4,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Q {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: Both_Q_,
    #[offset(0)]
    #[byte_size(8)]
    pub __base_1: P,
    #[offset(8)]
    pub z: i64,
}
impl Q {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Q {
    fn default() -> Self {
        {
            Q {
                __base: <Both_Q_>::default(),
                __base_1: <P>::default(),
                z: 5_i64,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(1)]
pub struct EU {
    #[offset(0)]
    #[byte_size(1)]
    #[array_len(1)]
    __bytes: Box<[u8]>,
}
impl EU {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct HasEU {
    #[offset(0)]
    #[byte_size(1)]
    pub e: EU,
    #[offset(4)]
    pub k: i32,
}
impl HasEU {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for HasEU {
    fn default() -> Self {
        {
            HasEU {
                e: <EU>::default(),
                k: 9,
            }
        }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let p: Value<P> = Rc::new(RefCell::new(<P>::default()));
    {
        Next_P_::inc(LvalueRef::bind(field_ptr!(
            field_ptr!(p.as_pointer(), __base),
            __base_1
        )))
    };
    {
        Next_P_::inc(LvalueRef::bind(field_ptr!(
            field_ptr!(p.as_pointer(), __base),
            __base_1
        )))
    };
    printf!(
        b"%d %d %d\n",
        {
            Mix_P_::a(LvalueRef::bind(field_ptr!(
                field_ptr!(p.as_pointer(), __base),
                __base
            )))
        },
        ((p.as_pointer()).to_any()
            == ((field_ptr!(field_ptr!(p.as_pointer(), __base), __base_1))
                .reinterpret_cast::<Next_P_>())
            .to_any()) as i32,
        ((p.as_pointer()).to_any()
            == ((field_ptr!(field_ptr!(p.as_pointer(), __base), __base))
                .reinterpret_cast::<Mix_P_>())
            .to_any()) as i32
    );
    let b: Ptr<Both_P_> = field_ptr!(p.as_pointer(), __base);
    let n: Ptr<Next_P_> = field_ptr!(b, __base_1);
    {
        Next_P_::inc(LvalueRef::bind((n).clone()))
    };
    let m: Ptr<Mix_P_> = field_ptr!(b, __base);
    printf!(
        b"%d %zu\n",
        { Mix_P_::a(LvalueRef::bind((m).clone()),) },
        8usize
    );
    let q: Value<Q> = Rc::new(RefCell::new(<Q>::default()));
    {
        Next_P_::inc(LvalueRef::bind(field_ptr!(
            field_ptr!(field_ptr!(q.as_pointer(), __base_1), __base),
            __base_1
        )))
    };
    printf!(
        b"%d %ld %zu %d\n",
        {
            Mix_P_::a(LvalueRef::bind(field_ptr!(
                field_ptr!(field_ptr!(q.as_pointer(), __base_1), __base),
                __base
            )))
        },
        { (*q.borrow()).z },
        16usize,
        ((q.as_pointer()).to_any()
            == ((field_ptr!(q.as_pointer(), __base_1)).reinterpret_cast::<P>()).to_any())
            as i32
    );
    let u: Value<EU> = Rc::new(RefCell::new(<EU>::default()));
    let v: Value<EU> = Rc::new(RefCell::new((*u.borrow()).clone()));
    let mut h: HasEU = <HasEU>::default();
    printf!(b"%d %zu %zu\n", h.k, 1usize, 8usize);
    0
}
pub fn __cpp2rust_init_globals() {}
