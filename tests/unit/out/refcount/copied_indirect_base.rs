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
pub struct Off {
    #[offset(0)]
    pub v: u32,
    #[offset(4)]
    #[byte_size(2)]
    #[array_len(2)]
    pub w: Box<[u8]>,
}
impl Off {
    pub fn operator_assign_1(this: LvalueRef<Self>, mut x: u32) -> LvalueRef<Off> {
        let this = this.as_pointer();
        field!(this, v).write(x);
        array_elem!(this, w, 1).write(x as u8);
        return LvalueRef::bind((this).clone());
    }
    pub fn to_u32(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.const_cast();
        return (field!(this, v).read()).wrapping_add((array_elem!(this, w, 1).read()) as u32);
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Off {
    fn default() -> Self {
        {
            Off {
                v: 0_u32,
                w: Box::<[_]>::from([1_u8, 2_u8]),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Num {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Off,
}
impl Num {
    pub fn twice(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.const_cast();
        return (2_u32).wrapping_mul(field!(field!(this, __base), v).read());
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Num {
    fn default() -> Self {
        {
            Num {
                __base: <Off>::default(),
            }
        }
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct To_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Num,
}
impl To_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn operator_assign_4(this: LvalueRef<Self>, mut x: u32) -> LvalueRef<To_int_> {
        let this = this.as_pointer();
        field!(field!(field!(this, __base), __base), v).write(x);
        return LvalueRef::bind((this).clone());
    }
}
impl Default for To_int_ {
    fn default() -> Self {
        {
            To_int_ {
                __base: <Num>::default(),
            }
        }
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct To_char_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Num,
}
impl To_char_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn operator_assign_4(this: LvalueRef<Self>, mut x: u32) -> LvalueRef<To_char_> {
        let this = this.as_pointer();
        field!(field!(field!(this, __base), __base), v).write(x);
        return LvalueRef::bind((this).clone());
    }
}
impl Default for To_char_ {
    fn default() -> Self {
        {
            To_char_ {
                __base: <Num>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(20)]
pub struct Rec {
    #[offset(0)]
    pub tag: i32,
    #[offset(4)]
    #[byte_size(8)]
    pub a: To_int_,
    #[offset(12)]
    #[byte_size(8)]
    pub b: To_char_,
}
impl Rec {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Rec>>) {
        let o = o.const_cast();
        field!(this, tag).write(3);
        field!(this, a).write(<To_int_>::default());
        field!(this, b).write(<To_char_>::default());
        Rec::copy_assign(
            LvalueRef::bind((this).clone()),
            LvalueRef::bind((o).clone()),
        );
    }
    pub fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<Rec>>) {
        let this = this.as_pointer();
        let o = o.const_cast();
        field!(this, tag).write(field!(o, tag).read());
        let x: Value<Off> = Rc::new(RefCell::new(
            field!(field!(field!(o, a), __base), __base).cloned(),
        ));
        To_int_::operator_assign_4(LvalueRef::bind(field_ptr!(this, a)), {
            Off::to_u32(LvalueRef::bind(x.as_pointer()))
        });
        (*x.borrow_mut()) = field!(field!(field!(o, b), __base), __base).cloned();
        To_char_::operator_assign_4(LvalueRef::bind(field_ptr!(this, b)), {
            Off::to_u32(LvalueRef::bind(x.as_pointer()))
        });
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
                tag: 3,
                a: <To_int_>::default(),
                b: <To_char_>::default(),
            }
        }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let r: Value<Rec> = Rc::new(RefCell::new(<Rec>::default()));
    To_int_::operator_assign_4(LvalueRef::bind(field_ptr!(r.as_pointer(), a)), 5_u32);
    To_char_::operator_assign_4(LvalueRef::bind(field_ptr!(r.as_pointer(), b)), 6_u32);
    object!(s, Rec::constructor_2(LvalueRef::bind(r.as_pointer())));
    printf!(b"%u %u\n", { (*s.borrow()).a.__base.__base.v }, {
        Num::twice(LvalueRef::bind(field_ptr!(
            field_ptr!(s.as_pointer(), b),
            __base
        )))
    });
    let t: Value<To_int_> = Rc::new(RefCell::new(<To_int_>::default()));
    To_int_::operator_assign_4(LvalueRef::bind(t.as_pointer()), 7_u32);
    let mut o: Off = { (*t.borrow()).__base.__base.clone() };
    o = { (*t.borrow()).__base.__base.clone() };
    let mut p: Ptr<Rec> = s.as_pointer();
    let mut q: Off = field!(field!(field!(p, b), __base), __base).cloned();
    let mut list: [Off; 2] = [
        { (*t.borrow()).__base.__base.clone() },
        field!(field!(field!(p, a), __base), __base).cloned(),
    ];
    printf!(
        b"%u %u %u %u\n",
        o.v,
        q.v,
        list[(0) as usize].v,
        list[(1) as usize].v
    );
    0
}
pub fn __cpp2rust_init_globals() {}
