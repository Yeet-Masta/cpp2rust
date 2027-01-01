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
pub struct F {}
impl F {
    pub fn operator_call_1(this: LvalueRef<Const<Self>>, p: LvalueRef<Const<Ptr<i32>>>) -> i32 {
        let this = this.const_cast();
        let p = p.const_cast();
        return (p.read()).read();
    }
    pub fn operator_call_2(
        this: LvalueRef<Const<Self>>,
        p: LvalueRef<Const<Ptr<i32>>>,
        mut k: i32,
    ) -> i32 {
        let this = this.const_cast();
        let p = p.const_cast();
        return { (p.read()).read() } + { k };
    }
}
pub fn fwd_0(ds: RvalueRef<Ptr<i32>>) -> i32 {
    let ds = ds.as_pointer();
    return {
        temporary!(__tmp_0: Value<F > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            F::operator_call_1(
                LvalueRef::bind(temporary!(__tmp_0 = Rc::new(RefCell::new(<F>::default())))),
                LvalueRef::bind((ds).clone()),
            )
        }
    };
}
pub fn fwd_1(ds_0: RvalueRef<Ptr<i32>>, ds_1: RvalueRef<i32>) -> i32 {
    let ds_0 = ds_0.as_pointer();
    let ds_1 = ds_1.as_pointer();
    return {
        temporary!(__tmp_1: Value<F > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            F::operator_call_2(
                LvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(<F>::default())))),
                LvalueRef::bind((ds_0).clone()),
                ds_1.read(),
            )
        }
    };
}
pub fn fwd_2(ds: RvalueRef<Ptr<i32>>) -> i32 {
    let ds = ds.as_pointer();
    return {
        temporary!(__tmp_2: Value<F > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            F::operator_call_1(
                LvalueRef::bind(temporary!(__tmp_2 = Rc::new(RefCell::new(<F>::default())))),
                LvalueRef::bind((ds).clone()),
            )
        }
    };
}
pub fn fwd_3(ds: LvalueRef<Ptr<i32>>) -> i32 {
    let ds = ds.as_pointer();
    return {
        temporary!(__tmp_3: Value<F > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            F::operator_call_1(
                LvalueRef::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(<F>::default())))),
                LvalueRef::bind((ds).clone()),
            )
        }
    };
}
pub fn fwd_4(ds: LvalueRef<Ptr<i32>>) -> i32 {
    let ds = ds.as_pointer();
    return {
        temporary!(__tmp_4: Value<F > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            F::operator_call_1(
                LvalueRef::bind(temporary!(__tmp_4 = Rc::new(RefCell::new(<F>::default())))),
                LvalueRef::bind((ds).clone()),
            )
        }
    };
}
pub fn fwd_5(ds_0: LvalueRef<Const<Ptr<i32>>>, ds_1: RvalueRef<i32>) -> i32 {
    let ds_0 = ds_0.const_cast();
    let ds_1 = ds_1.as_pointer();
    return {
        temporary!(__tmp_5: Value<F > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            F::operator_call_2(
                LvalueRef::bind(temporary!(__tmp_5 = Rc::new(RefCell::new(<F>::default())))),
                LvalueRef::bind((ds_0).clone()),
                ds_1.read(),
            )
        }
    };
}
pub fn get_6(p: LvalueRef<Const<Ptr<i32>>>) -> i32 {
    let p = p.const_cast();
    return (p.read()).read();
}
pub fn fwd2_7(ds: RvalueRef<Ptr<i32>>) -> i32 {
    let ds = ds.as_pointer();
    return { get_6(LvalueRef::bind((ds).clone())) };
}
pub fn fwd2_8(ds: LvalueRef<Ptr<i32>>) -> i32 {
    let ds = ds.as_pointer();
    return { get_6(LvalueRef::bind((ds).clone())) };
}
pub fn fwd2_9(ds: LvalueRef<Ptr<i32>>) -> i32 {
    let ds = ds.as_pointer();
    return { get_6(LvalueRef::bind((ds).clone())) };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Off_int__int_ {
    #[offset(0)]
    pub o: i32,
}
impl Off_int__int_ {
    pub fn impl_(
        this: LvalueRef<Const<Self>>,
        b: LvalueRef<Const<Ptr<i32>>>,
    ) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        let b = b.const_cast();
        return LvalueRef::bind((b.read()).offset((field!(this, o).read()) as isize));
    }
    pub fn call_2_const_int_ptr(
        this: LvalueRef<Const<Self>>,
        ds: RvalueRef<Ptr<i32>>,
    ) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        let ds = ds.as_pointer();
        return LvalueRef::bind(
            ({
                Off_int__int_::impl_(LvalueRef::bind(this.clone()), LvalueRef::bind((ds).clone()))
            })
            .const_cast(),
        );
    }
    pub fn call_2_const_int_ptrref(
        this: LvalueRef<Const<Self>>,
        ds: LvalueRef<Ptr<i32>>,
    ) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        let ds = ds.as_pointer();
        return LvalueRef::bind(
            ({
                Off_int__int_::impl_(LvalueRef::bind(this.clone()), LvalueRef::bind((ds).clone()))
            })
            .const_cast(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(12)]
pub struct S {
    #[offset(0)]
    #[byte_size(12)]
    #[array_len(3)]
    pub v: Box<[i32]>,
}
impl S {
    pub fn at(
        this: LvalueRef<Const<Self>>,
        o: LvalueRef<Const<Off_int__int_>>,
    ) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        let o = o.const_cast();
        let p: Value<Ptr<i32>> = Rc::new(RefCell::new(array_field_ptr!(this, v)));
        return LvalueRef::bind(
            if {
                temporary!(__tmp_6: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                (({
                    temporary!(
                        __tmp_6 = Rc::new(RefCell::new(
                            array_field_ptr!(this, v).reinterpret_cast::<i32>()
                        ))
                    );
                    Off_int__int_::call_2_const_int_ptr(
                        LvalueRef::bind((o).clone()),
                        RvalueRef::bind(__tmp_6.as_pointer()),
                    )
                })
                .const_cast()
                .read())
                    < 0
            } {
                (*p.borrow()).clone()
            } else {
                ({
                    Off_int__int_::call_2_const_int_ptrref(
                        LvalueRef::bind((o).clone()),
                        LvalueRef::bind(p.as_pointer()),
                    )
                })
                .const_cast()
            },
        );
    }
    pub fn thru(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        temporary!(__tmp_7: Value<Ptr< S > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let s: Ptr<Ptr<S>> = temporary!(__tmp_7 = Rc::new(RefCell::new((this).clone())));
        return {
            temporary!(__tmp_8: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_9: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_10: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                {
                    temporary!(
                        __tmp_8 = Rc::new(RefCell::new(
                            array_field_ptr!(s.read(), v).offset((1) as isize)
                        ))
                    );
                    fwd_0(RvalueRef::bind(__tmp_8.as_pointer()))
                }
            } + {
                {
                    temporary!(
                        __tmp_9 = Rc::new(RefCell::new(
                            array_field_ptr!(s.read(), v).offset((2) as isize)
                        ))
                    );
                    temporary!(__tmp_10 = Rc::new(RefCell::new(10)));
                    fwd_1(
                        RvalueRef::bind(__tmp_9.as_pointer()),
                        RvalueRef::bind(__tmp_10.as_pointer()),
                    )
                }
            })
        };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for S {
    fn default() -> Self {
        {
            S {
                v: Box::<[_]>::from([4, 5, 6]),
            }
        }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<i32> = Rc::new(RefCell::new(1));
    let b: Value<i32> = Rc::new(RefCell::new(2));
    let p: Value<Ptr<i32>> = Rc::new(RefCell::new(b.as_pointer()));
    let q: Value<Ptr<i32>> = Rc::new(RefCell::new(a.as_pointer()));
    let r: Value<Ptr<i32>> = Rc::new(RefCell::new(a.as_pointer()));
    {
        temporary!(__tmp_11: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_12: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d %d %d\n",
            {
                temporary!(__tmp_11 = Rc::new(RefCell::new(a.as_pointer())));
                fwd_2(RvalueRef::bind(__tmp_11.as_pointer()))
            },
            { fwd_3(LvalueRef::bind(p.as_pointer()),) },
            { fwd_4(LvalueRef::bind(q.as_pointer()),) },
            {
                temporary!(__tmp_12 = Rc::new(RefCell::new(3)));
                fwd_5(
                    LvalueRef::bind(r.as_pointer()),
                    RvalueRef::bind(__tmp_12.as_pointer()),
                )
            }
        )
    };
    {
        temporary!(__tmp_13: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d %d\n",
            {
                temporary!(__tmp_13 = Rc::new(RefCell::new(b.as_pointer())));
                fwd2_7(RvalueRef::bind(__tmp_13.as_pointer()))
            },
            { fwd2_8(LvalueRef::bind(p.as_pointer()),) },
            { fwd2_9(LvalueRef::bind(q.as_pointer()),) }
        )
    };
    let s: Value<S> = Rc::new(RefCell::new(<S>::default()));
    {
        temporary!(__tmp_14: Value<Off_int__int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d\n",
            ({
                temporary!(__tmp_14 = Rc::new(RefCell::new(Off_int__int_ { o: 2 })));
                S::at(
                    LvalueRef::bind(s.as_pointer()),
                    LvalueRef::bind(__tmp_14.as_pointer()),
                )
            })
            .const_cast()
            .read(),
            { S::thru(LvalueRef::bind(s.as_pointer()),) }
        )
    };
    0
}
pub fn __cpp2rust_init_globals() {}
