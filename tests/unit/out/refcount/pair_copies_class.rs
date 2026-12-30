extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, MoveAssignable)]
#[byte_size(8)]
pub struct K {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<i32>,
}
impl K {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut v: i32) {
        field!(this, p).write(Ptr::alloc(v));
    }
    pub fn constructor_3(this: Ptr<Self>, o: LvalueRef<Const<K>>) {
        let o = o.const_cast();
        field!(this, p).write(Ptr::alloc((o.with(|__s| __s.p.clone()).read())));
    }
    pub fn constructor_4(this: Ptr<Self>, o: RvalueRef<K>) {
        let o = o.as_pointer();
        field!(this, p).write(o.with(|__s| __s.p.clone()));
        field!(o, p).write(Ptr::<i32>::null());
    }
    pub fn operator_lt(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<K>>) -> bool {
        let this = this.const_cast();
        let o = o.const_cast();
        return ({ (this.with(|__s| __s.p.clone()).read()) } < {
            (o.with(|__s| __s.p.clone()).read())
        });
    }
}
impl CopyAssignable for K {
    fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<K>>) -> LvalueRef<K> {
        let this = this.as_pointer();
        let o = o.const_cast();
        this.with(|__s| __s.p.clone())
            .write((o.with(|__s| __s.p.clone()).read()));
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible for K {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        this.with(|__s| __s.p.clone()).delete();
    }
}
impl Default for K {
    fn default() -> Self {
        { K { p: Ptr::alloc(0) } }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let m: Value<Map<K, (Value<K>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_m = DestroyGuard::new(&m);
    object!(a, K::constructor_2(1));
    match (a.as_pointer(),) {
        (__tmp_0,) => ({ (*m.borrow_mut()).subscript((__tmp_0).bind_lvalue_const(), || 0_i32) }),
    }
    .write(4);
    {
        temporary!(__tmp_2: Value<K > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(
            __tmp_2,
            K::constructor_2(__tmp_2.as_pointer(), 2)
        ),)
        {
            (__tmp_1,) => ({ (*m.borrow_mut()).subscript_move((__tmp_1), || 0_i32) }),
        }
        .write(5)
    };
    let q: Value<(Value<K>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(
            ({
                let __v: Value<K> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                K::constructor_3(__v.as_pointer(), LvalueRef::bind(a.as_pointer()));
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }),
        )),
        Rc::new(RefCell::new((3))),
    )));
    let _dtor_q = DestroyGuard::new(&q);
    let r: Value<(Value<K>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(
            ({
                let __v: Value<K> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                K::constructor_3(__v.as_pointer(), LvalueRef::bind(a.as_pointer()));
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }),
        )),
        Rc::new(RefCell::new((3))),
    )));
    let _dtor_r = DestroyGuard::new(&r);
    {
        temporary!(__tmp_5: Value<K > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d %d %d\n",
            (match (a.as_pointer(),) {
                (__tmp_3,) => {
                    ({ (*m.borrow_mut()).subscript((__tmp_3).bind_lvalue_const(), || 0_i32) })
                }
            }
            .read()),
            (match (temporary!(
                __tmp_5,
                K::constructor_2(__tmp_5.as_pointer(), 2)
            ),)
            {
                (__tmp_4,) => {
                    ({ (*m.borrow_mut()).subscript_move((__tmp_4), || 0_i32) })
                }
            }
            .read()),
            ({ (*(*q.borrow()).0.borrow()).p.clone() }.read()),
            ({ (*(*r.borrow()).0.borrow()).p.clone() }.read())
        )
    };
    0
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for K {
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(
            ({ Self::operator_lt(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for K {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        K::constructor_3(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for K {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        K::constructor_4(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
pub fn __cpp2rust_init_globals() {}
