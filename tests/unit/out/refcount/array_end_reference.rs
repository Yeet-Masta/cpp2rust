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
#[byte_size(16)]
pub struct V {
    #[offset(0)]
    #[byte_size(16)]
    #[array_len(4)]
    pub v: Box<[i32]>,
}
impl V {
    pub fn operator_index_1(this: LvalueRef<Self>, mut i: u32) -> LvalueRef<i32> {
        let this = this.as_pointer();
        return LvalueRef::bind(array_field_ptr!(this, v).offset((i) as isize));
    }
    pub fn operator_index_2(this: LvalueRef<Const<Self>>, mut i: u32) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(array_field_ptr!(this, v).offset((i) as isize));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for V {
    fn default() -> Self {
        {
            V {
                v: Box::<[_]>::from([1, 2, 3, 4]),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct M {
    #[offset(0)]
    #[byte_size(24)]
    #[array_len(2, 3)]
    pub m: Box<[Box<[i32]>]>,
}
impl M {
    pub fn row(this: LvalueRef<Self>, mut i: u32) -> Ptr<i32> {
        let this = this.as_pointer();
        return array_field_ptr!(this, m).offset(i).decay();
    }
    pub fn at(this: LvalueRef<Const<Self>>, mut i: u32, mut j: u32) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(array_field_ptr!(this, m).offset(i).decay().offset(j));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for M {
    fn default() -> Self {
        {
            M {
                m: Box::<[_]>::from([Box::<[_]>::from([1, 2, 3]), Box::<[_]>::from([4, 5, 6])]),
            }
        }
    }
}
pub fn sum_0(v: LvalueRef<Const<V>>) -> i32 {
    let v = v.const_cast();
    let mut s: i32 = 0;
    let mut i: u32 = 0_u32;
    {
        let mut p: Ptr<i32> =
            ({ V::operator_index_2(LvalueRef::bind((v).clone()), i) }).const_cast();
        'loop_: while i < 4_u32 {
            'for_body: {
                s += p.read();
            }
            p = ({ V::operator_index_2(LvalueRef::bind((v).clone()), *i.prefix_inc()) })
                .const_cast();
        }
    }
    return s;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let v: Value<V> = Rc::new(RefCell::new(<V>::default()));
    ({ V::operator_index_1(LvalueRef::bind(v.as_pointer()), 1_u32) })
        .as_pointer()
        .write(20);
    printf!(
        b"%d %d\n",
        { sum_0(LvalueRef::bind(v.as_pointer()),) },
        (((({ V::operator_index_1(LvalueRef::bind(v.as_pointer()), 4_u32,) }).as_pointer())
            - (({ V::operator_index_1(LvalueRef::bind(v.as_pointer()), 0_u32,) }).as_pointer()))
            as i64) as i32
    );
    let a: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([7, 8, 9])));
    let mut e: Ptr<i32> = a.decay().offset(3);
    let first: Ptr<i32> = a.decay().offset(0);
    let last: Ptr<i32> = a.decay().offset(3);
    first.write(70);
    printf!(
        b"%d %d\n",
        (((e).clone() - a.decay()) as i64) as i32,
        (((last).clone() - (first).clone()) as i64) as i32
    );
    let m: Value<M> = Rc::new(RefCell::new(<M>::default()));
    elem!({ M::row(LvalueRef::bind(m.as_pointer()), 1_u32,) }, 2).write(60);
    printf!(
        b"%d %d %d\n",
        ({ M::at(LvalueRef::bind(m.as_pointer()), 1_u32, 2_u32,) })
            .const_cast()
            .read(),
        ({ M::at(LvalueRef::bind(m.as_pointer()), 0_u32, 1_u32,) })
            .const_cast()
            .read(),
        (((({ M::at(LvalueRef::bind(m.as_pointer()), 1_u32, 3_u32,) }).const_cast())
            - (({ M::at(LvalueRef::bind(m.as_pointer()), 1_u32, 0_u32,) }).const_cast()))
            as i64) as i32
    );
    0
}
pub fn __cpp2rust_init_globals() {}
