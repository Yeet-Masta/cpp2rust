extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static evals_0: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct Str {
    #[offset(0)]
    #[byte_size(32)]
    pub s: Vec<i8>,
}
impl Str {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<i8>) {
        field!(this, s).write({
            let mut __bytes = (p).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !(((*this.upgrade().deref()).s).len() <= 1);
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Str>) {
        let _a0 = _a0.as_pointer();
        field!(this, s).write(field!(_a0, s).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
pub fn get_2(__return: Ptr<Str>, mut p: Ptr<i8>) {
    (*evals_0.with(Value::clone).borrow_mut()).prefix_inc();
    Str::constructor_1(__return.clone(), (p).clone());
    return;
}
pub fn ref_3(s: LvalueRef<Str>) -> LvalueRef<Str> {
    let s = s.as_pointer();
    (*evals_0.with(Value::clone).borrow_mut()).prefix_inc();
    return LvalueRef::bind((s).clone());
}
pub fn env_4(mut d: Ptr<i8>) -> Ptr<i8> {
    (*evals_0.with(Value::clone).borrow_mut()).prefix_inc();
    return if (d.read()) != 0 {
        (d).clone()
    } else {
        Ptr::<i8>::null()
    };
}
pub fn num_5(mut n: i32) -> i32 {
    (*evals_0.with(Value::clone).borrow_mut()).prefix_inc();
    return n;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, Str::constructor_1(Ptr::<i8>::from_string_literal(b"a")));
    object!(e, Str::constructor_1(Ptr::<i8>::from_string_literal(b"")));
    let r: Value<Str> = Rc::new(RefCell::new({
        temporary!(__tmp_1: Value<Str > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __tmp_0 = temporary!(__tmp_1, {
                get_2(__tmp_1.as_pointer(), Ptr::<i8>::from_string_literal(b"x"))
            });
            if { Str::to_bool(LvalueRef::bind((__tmp_0).clone())) } {
                {
                    let __v: Value<Str> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    Str::constructor_4(__v.as_pointer(), RvalueRef::bind((__tmp_0).clone()));
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            } else {
                {
                    let __v: Value<Str> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    {
                        get_2(__v.as_pointer(), Ptr::<i8>::from_string_literal(b"y"))
                    };
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            }
        }
    }));
    let _dtor_r = DestroyGuard::new(&r);
    printf!(
        b"%s %d\n",
        field_ref!(r.as_pointer(), s).decay(),
        evals_0.with(|rc| *rc.borrow())
    );
    {
        temporary!(__tmp_4: Value<Str > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<Str > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_2 = Rc::new(RefCell::new({
                    let __tmp_3 = temporary!(__tmp_4, {
                        get_2(__tmp_4.as_pointer(), Ptr::<i8>::from_string_literal(b""))
                    });
                    if { Str::to_bool(LvalueRef::bind((__tmp_3).clone())) } {
                        {
                            let __v: Value<Str> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            Str::constructor_4(
                                __v.as_pointer(),
                                RvalueRef::bind((__tmp_3).clone()),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        }
                    } else {
                        {
                            let __v: Value<Str> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            {
                                get_2(__v.as_pointer(), Ptr::<i8>::from_string_literal(b"y"))
                            };
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        }
                    }
                }))
            );
            assign!(r = RvalueRef(__tmp_2))
        }
    };
    printf!(
        b"%s %d\n",
        field_ref!(r.as_pointer(), s).decay(),
        evals_0.with(|rc| *rc.borrow())
    );
    let l: Ptr<Str> = {
        let __tmp_5 = ({ ref_3(LvalueRef::bind(e.as_pointer())) }).as_pointer();
        if { Str::to_bool(LvalueRef::bind((__tmp_5).clone())) } {
            (__tmp_5).clone()
        } else {
            ({ ref_3(LvalueRef::bind(a.as_pointer())) }).as_pointer()
        }
    };
    {
        let __s = (Ptr::<i8>::from_string_literal(b"!")).to_c_bytes();
        field!(l, s).with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));
    };
    printf!(
        b"%s %d\n",
        field_ref!(a.as_pointer(), s).decay(),
        evals_0.with(|rc| *rc.borrow())
    );
    match (field_ref!(
        {
            let __tmp_7 = ({ ref_3(LvalueRef::bind(a.as_pointer())) }).as_pointer();
            if { Str::to_bool(LvalueRef::bind((__tmp_7).clone())) } {
                (__tmp_7).clone()
            } else {
                ({ ref_3(LvalueRef::bind(e.as_pointer())) }).as_pointer()
            }
        },
        s
    )
    .as_pointer(),)
    {
        (__tmp_6,) => {
            let __s = (Ptr::<i8>::from_string_literal(b"set")).to_c_bytes();
            __tmp_6.with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));
        }
    };
    printf!(
        b"%s %d\n",
        field_ref!(a.as_pointer(), s).decay(),
        evals_0.with(|rc| *rc.borrow())
    );
    printf!(
        b"%s %s\n",
        {
            let __tmp_8 = { env_4(Ptr::<i8>::from_string_literal(b"home")) };
            if !(__tmp_8.clone()).is_null() {
                __tmp_8.clone()
            } else {
                Ptr::<i8>::from_string_literal(b"none")
            }
        },
        {
            let __tmp_9 = { env_4(Ptr::<i8>::from_string_literal(b"")) };
            if !(__tmp_9.clone()).is_null() {
                __tmp_9.clone()
            } else {
                Ptr::<i8>::from_string_literal(b"none")
            }
        }
    );
    printf!(
        b"%d %d %d\n",
        {
            let __tmp_10 = { num_5(0) };
            if __tmp_10 != 0 { __tmp_10 } else { 5 }
        },
        {
            let __tmp_11 = { num_5(3) };
            if __tmp_11 != 0 { __tmp_11 } else { 5 }
        },
        evals_0.with(|rc| *rc.borrow())
    );
    temporary!(__tmp_12: Value<Str > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
    let c: Ptr<Str> = temporary!(
        __tmp_12 = Rc::new(RefCell::new({
            let __tmp_13 = ({ ref_3(LvalueRef::bind(e.as_pointer())) }).as_pointer();
            if { Str::to_bool(LvalueRef::bind((__tmp_13).clone())) } {
                (*__tmp_13.upgrade().deref()).clone()
            } else {
                {
                    let __v: Value<Str> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    {
                        get_2(__v.as_pointer(), Ptr::<i8>::from_string_literal(b"temp"))
                    };
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            }
        }))
    );
    printf!(b"%s\n", field_ref!(c, s).decay());
    object!(mut v, CxxVector<i32>, |v| CxxVector::construct(
        v,
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1, 2,])))).decay(),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let mut p: Ptr<i32> = Ptr::<i32>::null();
    printf!(
        b"%d\n",
        (if !(p).is_null() {
            (p).clone()
        } else {
            (v).element(1_usize)
        })
        .read()
    );
    0
}
pub fn allocator_allocate_6(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_7(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_construct_8(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: Ptr<i32>,
    args: LvalueRef<Const<i32>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_9(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: Ptr<i32>,
    args: RvalueRef<i32>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_destroy_10(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn __cpp2rust_init_globals() {
    let _ = evals_0.with(|_| ());
}
