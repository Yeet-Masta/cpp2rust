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
#[byte_size(8)]
pub struct I_int__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<i32>,
}
impl I_int__true_ {
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.p.clone()));
    }
    pub fn operator_inc(this: LvalueRef<Self>) -> LvalueRef<I_int__true_> {
        let this = this.as_pointer();
        field!(this, p).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct I_int__false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<i32>,
}
pub fn operator_eq_0(a: LvalueRef<Const<I_int__true_>>, b: LvalueRef<Const<I_int__true_>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.p.clone()) } == { b.with(|__s| __s.p.clone()) });
}
pub fn operator_eq_1(
    a: LvalueRef<Const<I_int__false_>>,
    b: LvalueRef<Const<I_int__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.p.clone()) } == { b.with(|__s| __s.p.clone()) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(12)]
pub struct R {
    #[offset(0)]
    #[byte_size(12)]
    #[array_len(3)]
    pub a: Box<[i32]>,
}
impl R {
    pub fn begin(this: LvalueRef<Const<Self>>) -> I_int__true_ {
        let this = this.const_cast();
        return I_int__true_ {
            p: array_field_ptr!(this, a),
        };
    }
    pub fn end(this: LvalueRef<Const<Self>>) -> I_int__true_ {
        let this = this.const_cast();
        return I_int__true_ {
            p: array_field_ptr!(this, a).offset((3) as isize),
        };
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let r: Value<R> = Rc::new(RefCell::new(R {
        a: Box::<[_]>::from([1, 2, 3]),
    }));
    {
        let __begin1: Value<I_int__true_> = Rc::new(RefCell::new(
            ({ R::begin(LvalueRef::bind(r.as_pointer())) }),
        ));
        let __end1: Value<I_int__true_> =
            Rc::new(RefCell::new(({ R::end(LvalueRef::bind(r.as_pointer())) })));
        'loop_: while !({
            operator_eq_0(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let mut x: i32 =
                    (({ I_int__true_::operator_deref(LvalueRef::bind(__begin1.as_pointer())) })
                        .const_cast()
                        .read());
                printf!(b"%d ", x);
            }
            I_int__true_::operator_inc(LvalueRef::bind(__begin1.as_pointer()));
        }
    }
    let i: Value<I_int__false_> = Rc::new(RefCell::new(I_int__false_ {
        p: array_field_ptr!(r.as_pointer(), a),
    }));
    {
        temporary!(__tmp_0: Value<I_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<I_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<I_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<I_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d %d\n",
            ((!({
                temporary!(
                    __tmp_0 = Rc::new(RefCell::new(({ R::end(LvalueRef::bind(r.as_pointer()),) })))
                );
                operator_eq_1(
                    LvalueRef::bind(i.as_pointer()),
                    LvalueRef::bind(__tmp_0.as_pointer()),
                )
            })) as i32),
            (({
                temporary!(
                    __tmp_1 = Rc::new(RefCell::new(
                        ({ R::begin(LvalueRef::bind(r.as_pointer()),) })
                    ))
                );
                operator_eq_1(
                    LvalueRef::bind(i.as_pointer()),
                    LvalueRef::bind(__tmp_1.as_pointer()),
                )
            }) as i32),
            ((!({
                temporary!(
                    __tmp_2 = Rc::new(RefCell::new(
                        ({ R::begin(LvalueRef::bind(r.as_pointer()),) })
                    ))
                );
                temporary!(
                    __tmp_3 = Rc::new(RefCell::new(
                        ({ R::begin(LvalueRef::bind(r.as_pointer()),) })
                    ))
                );
                operator_eq_0(
                    LvalueRef::bind(__tmp_2.as_pointer()),
                    LvalueRef::bind(__tmp_3.as_pointer()),
                )
            })) as i32)
        )
    };
    return 0;
}
pub fn __cpp2rust_init_globals() {}
