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
#[byte_size(2)]
pub struct U16 {
    #[offset(0)]
    #[byte_size(2)]
    #[array_len(2)]
    pub v: Box<[u8]>,
}
impl U16 {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn to_u32(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.const_cast();
        return ((((array_elem!(this, v, 0).read()) as i32) * 256)
            + ((array_elem!(this, v, 1).read()) as i32)) as u32;
    }
    pub fn twice(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.const_cast();
        return (2_u32).wrapping_mul({ U16::to_u32(LvalueRef::bind((this).clone())) });
    }
    pub fn operator_assign_4(this: LvalueRef<Self>, mut i: u32) -> LvalueRef<U16> {
        let this = this.as_pointer();
        array_elem!(this, v, 0).write((i >> 8) as u8);
        array_elem!(this, v, 1).write(i as u8);
        return LvalueRef::bind((this).clone());
    }
}
impl Default for U16 {
    fn default() -> Self {
        {
            U16 {
                v: (0..2).map(|_| 0_u8).collect::<Box<[u8]>>(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(2)]
pub struct Unsized_U16_ {
    #[offset(0)]
    #[byte_size(2)]
    #[array_len(1)]
    pub arrayZ: Box<[U16]>,
}
impl Unsized_U16_ {
    pub fn operator_index(this: LvalueRef<Const<Self>>, mut i: u32) -> LvalueRef<Const<U16>> {
        let this = this.const_cast();
        return LvalueRef::bind(array_field_ptr!(this, arrayZ).offset((i) as isize));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Unsized_U16_ {
    fn default() -> Self {
        {
            Unsized_U16_ {
                arrayZ: (0..1).map(|_| <U16>::default()).collect::<Box<[U16]>>(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Arr_U16__U16_ {
    #[offset(0)]
    #[byte_size(2)]
    pub len: U16,
    #[offset(2)]
    #[byte_size(2)]
    #[array_len(1)]
    pub arrayZ: Box<[U16]>,
}
impl Arr_U16__U16_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Arr_U16__U16_ {
    fn default() -> Self {
        {
            Arr_U16__U16_ {
                len: <U16>::default(),
                arrayZ: (0..1).map(|_| <U16>::default()).collect::<Box<[U16]>>(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Arr_int__int_ {
    #[offset(0)]
    pub len: i32,
    #[offset(4)]
    #[byte_size(4)]
    #[array_len(1)]
    pub arrayZ: Box<[i32]>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Rule {
    #[offset(0)]
    #[byte_size(2)]
    pub count: U16,
    #[offset(2)]
    #[byte_size(2)]
    pub input: Unsized_U16_,
}
impl Rule {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Rule {
    fn default() -> Self {
        {
            Rule {
                count: <U16>::default(),
                input: <Unsized_U16_>::default(),
            }
        }
    }
}
pub fn match_0(r: LvalueRef<Const<Rule>>, f: FnPtr<fn(u32) -> bool>) -> bool {
    let r = r.const_cast();
    let f: Value<FnPtr<fn(u32) -> bool>> = Rc::new(RefCell::new(f));
    let input: Ptr<Unsized_U16_> = field_ptr!(r, input);
    return ({
        (*f.borrow()).call({
            U16::to_u32(LvalueRef::bind(
                array_field_ptr!(input, arrayZ).offset((0) as isize),
            ))
        })
    }) && ((({ U16::to_u32(LvalueRef::bind(field_ptr!(r, count))) }) <= 1_u32)
        || ({
            (*f.borrow()).call({
                U16::to_u32(LvalueRef::bind(
                    array_field_ptr!(input, arrayZ).offset((1) as isize),
                ))
            })
        }))
        && (({
            U16::twice(LvalueRef::bind(
                array_field_ptr!(input, arrayZ).offset((2) as isize),
            ))
        }) == 18_u32);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut m: AnyPtr = libcc2rs::c_malloc(64_usize);
    let mut r: Ptr<Rule> = {
        let __p = (m).reinterpret_cast::<Rule>();
        (__p.clone()).write(<Rule>::default());
        __p
    };
    U16::operator_assign_4(LvalueRef::bind(field_ptr!(r, count)), 3_u32);
    let mut p: Ptr<U16> = array_field_ptr!(field_ptr!(r, input), arrayZ);
    U16::operator_assign_4(LvalueRef::bind(p.offset((0) as isize)), 7_u32);
    U16::operator_assign_4(LvalueRef::bind(p.offset((1) as isize)), 8_u32);
    U16::operator_assign_4(LvalueRef::bind(p.offset((2) as isize)), 9_u32);
    printf!(
        b"%d %u %u\n",
        ({
            match_0(
                LvalueRef::bind((r).clone()),
                FnPtr::<fn(u32) -> bool>::new(|mut v: u32| -> bool {
                    {
                        return v >= 7_u32;
                    }
                }),
            )
        }) as i32,
        {
            U16::to_u32(LvalueRef::bind(
                ({ Unsized_U16_::operator_index(LvalueRef::bind(field_ptr!(r, input)), 2_u32) })
                    .const_cast(),
            ))
        },
        {
            U16::to_u32(LvalueRef::bind(
                array_field_ptr!(field_ptr!(r, input), arrayZ).offset((1) as isize),
            ))
        }
    );
    let mut a: Ptr<Arr_U16__U16_> = {
        let __p = (m).reinterpret_cast::<Arr_U16__U16_>();
        (__p.clone()).write(<Arr_U16__U16_>::default());
        __p
    };
    U16::operator_assign_4(LvalueRef::bind(field_ptr!(a, len)), 2_u32);
    U16::operator_assign_4(
        LvalueRef::bind((array_field_ptr!(a, arrayZ).offset((1) as isize)).offset((0) as isize)),
        5_u32,
    );
    let ca: Ptr<Arr_U16__U16_> = (a).clone();
    printf!(
        b"%u %u\n",
        {
            U16::to_u32(LvalueRef::bind(
                array_field_ptr!(ca, arrayZ).offset((1) as isize),
            ))
        },
        {
            U16::twice(LvalueRef::bind(
                array_field_ptr!(ca, arrayZ).offset((1) as isize),
            ))
        }
    );
    let mut i: Ptr<Arr_int__int_> = {
        let __p = (m).reinterpret_cast::<Arr_int__int_>();
        (__p.clone()).write(<Arr_int__int_>::default());
        __p
    };
    array_elem!(i, arrayZ, 1).write(4);
    array_elem!(i, arrayZ, 2).write(6);
    {
        array_elem!(i, arrayZ, 1).with_mut(|__v| *__v = *__v + 2)
    };
    printf!(
        b"%d\n",
        array_elem!(i, arrayZ, 1).read() + array_elem!(i, arrayZ, 2).read()
    );
    libcc2rs::c_free((m).clone());
    0
}
pub fn __cpp2rust_init_globals() {}
