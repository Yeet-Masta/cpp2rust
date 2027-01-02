extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn __invoke_0(f: LvalueRef<F>) -> i32 {
    let f = f.as_pointer();
    {
        return { F::operator_call_1(LvalueRef::bind((f).clone())) };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_1(f: LvalueRef<Const<F>>) -> i32 {
    let f = f.const_cast();
    {
        return { F::operator_call_2(LvalueRef::bind((f).clone())) };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_2(f: RvalueRef<F>) -> i32 {
    let f = f.as_pointer();
    {
        return { F::operator_call_3(RvalueRef::bind((f).clone())) };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_3(f: RvalueRef<Const<F>>) -> i32 {
    let f = f.const_cast();
    {
        return { F::operator_call_4(RvalueRef::bind((f).clone())) };
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_equal_to_void_ {}
impl std_equal_to_void_ {
    pub fn operator_call_1_int_ptr_void_ptrref(
        this: LvalueRef<Const<Self>>,
        a: RvalueRef<Ptr<i32>>,
        b: LvalueRef<AnyPtr>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.as_pointer();
        let b = b.as_pointer();
        return { (a.read()).to_any() } == { b.read() };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_void_ {}
impl std_less_void_ {
    pub fn operator_call_1_void_ptrref_int_ptr(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<AnyPtr>,
        b: RvalueRef<Ptr<i32>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.as_pointer();
        let b = b.as_pointer();
        return { a.read() } < { (b.read()).to_any() };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_const_void_ptr_ {}
impl std_less_const_void_ptr_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<AnyPtr>>,
        b: LvalueRef<Const<AnyPtr>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return { a.read() } < { b.read() };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_equal_to {}
impl std_ranges_equal_to {
    pub fn operator_call_1_int_ptr_void_ptrref(
        this: LvalueRef<Const<Self>>,
        t_: RvalueRef<Ptr<i32>>,
        u_: LvalueRef<AnyPtr>,
    ) -> bool {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        let u_ = u_.as_pointer();
        return { (t_.read()).to_any() } == { u_.read() };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_less {}
impl std_ranges_less {
    pub fn operator_call_1_int__ref_arr3arr_void_ptrref(
        this: LvalueRef<Const<Self>>,
        t_: Ptr<i32>,
        u_: LvalueRef<AnyPtr>,
    ) -> bool {
        let this = this.const_cast();
        let u_ = u_.as_pointer();
        {
            {}
            let mut x_: u64 = (t_).to_any().to_int() as u64;
            let mut y_: u64 = (u_.read()).to_int() as u64;
            return x_ < y_;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_1_int_ptr_void_ptr(
        this: LvalueRef<Const<Self>>,
        t_: RvalueRef<Ptr<i32>>,
        u_: RvalueRef<AnyPtr>,
    ) -> bool {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        let u_ = u_.as_pointer();
        {
            {}
            let mut x_: u64 = (t_.read()).to_any().to_int() as u64;
            let mut y_: u64 = (u_.read()).to_int() as u64;
            return x_ < y_;
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_greater_equal {}
impl std_ranges_greater_equal {
    pub fn operator_call_1_int_ptr_void_ptr(
        this: LvalueRef<Const<Self>>,
        t_: RvalueRef<Ptr<i32>>,
        u_: RvalueRef<AnyPtr>,
    ) -> bool {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        let u_ = u_.as_pointer();
        return {
            temporary!(__tmp_0: Value<std_ranges_less > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                std_ranges_less::operator_call_1_int_ptr_void_ptr(
                    LvalueRef::bind(temporary!(
                        __tmp_0 = Rc::new(RefCell::new(<std_ranges_less>::default()))
                    )),
                    RvalueRef::bind((t_).clone()),
                    RvalueRef::bind((u_).clone()),
                )
            })
        };
    }
}
thread_local!(
    pub static in_place_index_4: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_integer_sequence_unsigned_long_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_allocator_arg_t {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_elements_tag {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple__ {}
impl std_tuple__ {
    pub fn swap(this: LvalueRef<Self>, _a0: LvalueRef<std_tuple__>) {
        let this = this.as_pointer();
        let _a0 = _a0.as_pointer();
    }
}
impl std___cpp2rust_partial_true__F_ {
    pub fn constructor_1_1(this: Ptr<Self>, mut _a0: std___cpp2rust_elements_tag, f: RvalueRef<F>) {
        let f = f.as_pointer();
        field!(this, __f).write(*f.upgrade().deref());
        field!(this, __bound).write(<std_tuple__>::default());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_partial_true__F____invocable_std___cpp2rust_partial_true__F__ref_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_partial_true__F____invocable_const_std___cpp2rust_partial_true__F__ref_ {
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_partial_true__F____invocable_std___cpp2rust_partial_true__F__ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_partial_true__F____invocable_const_std___cpp2rust_partial_true__F__ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(2)]
pub struct std___cpp2rust_partial_true__F_ {
    #[offset(0)]
    #[byte_size(1)]
    __f: F,
    #[offset(1)]
    #[byte_size(1)]
    __bound: std_tuple__,
}
impl std___cpp2rust_partial_true__F_ {
    fn __call_1_class_std___cpp2rust_partial_true__struct_F__ref(
        self_: LvalueRef<std___cpp2rust_partial_true__F_>,
        mut _a1: std_integer_sequence_unsigned_long_,
    ) -> i32 {
        let self_ = self_.as_pointer();
        {
            return { invoke_5(LvalueRef::bind(field_ptr!(self_, __f))) };
        }
        panic!("ub: non-void function does not return a value")
    }
    fn __call_1_const_class_std___cpp2rust_partial_true__struct_F__ref(
        self_: LvalueRef<Const<std___cpp2rust_partial_true__F_>>,
        mut _a1: std_integer_sequence_unsigned_long_,
    ) -> i32 {
        let self_ = self_.const_cast();
        {
            return { invoke_6(LvalueRef::bind(field_ptr!(self_, __f))) };
        }
        panic!("ub: non-void function does not return a value")
    }
    fn __call_1_class_std___cpp2rust_partial_true__struct_F_(
        self_: RvalueRef<std___cpp2rust_partial_true__F_>,
        mut _a1: std_integer_sequence_unsigned_long_,
    ) -> i32 {
        let self_ = self_.as_pointer();
        {
            return { invoke_7(RvalueRef::bind(field_ptr!(self_, __f))) };
        }
        panic!("ub: non-void function does not return a value")
    }
    fn __call_1_const_class_std___cpp2rust_partial_true__struct_F_(
        self_: RvalueRef<Const<std___cpp2rust_partial_true__F_>>,
        mut _a1: std_integer_sequence_unsigned_long_,
    ) -> i32 {
        let self_ = self_.const_cast();
        {
            return { invoke_8(RvalueRef::bind(field_ptr!(self_, __f))) };
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_3(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return {
            std___cpp2rust_partial_true__F_::__call_1_class_std___cpp2rust_partial_true__struct_F__ref ( LvalueRef ::bind ( (this ).clone() ) , <std_integer_sequence_unsigned_long_ >::default() , )
        };
    }
    pub fn operator_call_5(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return {
            std___cpp2rust_partial_true__F_::__call_1_const_class_std___cpp2rust_partial_true__struct_F__ref ( LvalueRef ::bind ( (this ).clone() ) , <std_integer_sequence_unsigned_long_ >::default() , )
        };
    }
    pub fn operator_call_7(this: RvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return {
            std___cpp2rust_partial_true__F_::__call_1_class_std___cpp2rust_partial_true__struct_F_(
                RvalueRef::bind((this).clone()),
                <std_integer_sequence_unsigned_long_>::default(),
            )
        };
    }
    pub fn operator_call_9(this: RvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return {
            std___cpp2rust_partial_true__F_::__call_1_const_class_std___cpp2rust_partial_true__struct_F_ ( RvalueRef ::bind ( (this ).clone() ) , <std_integer_sequence_unsigned_long_ >::default() , )
        };
    }
}
pub fn bind_front_9(f: RvalueRef<F>) -> std___cpp2rust_partial_true__F_ {
    let f = f.as_pointer();
    return {
        let __v: Value<std___cpp2rust_partial_true__F_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std___cpp2rust_partial_true__F_::constructor_1_1(
            __v.as_pointer(),
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind((f).clone()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct F {}
impl F {
    pub fn operator_call_1(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return 1;
    }
    pub fn operator_call_2(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return 2;
    }
    pub fn operator_call_3(this: RvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return 3;
    }
    pub fn operator_call_4(this: RvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return 4;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct Node {
    #[offset(0)]
    pub v: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<Node>,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])));
    let v: Value<AnyPtr> = Rc::new(RefCell::new((a.decay().offset((1) as isize)).to_any()));
    {
        temporary!(__tmp_9: Value<std_ranges_equal_to > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_10: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_12: Value<std_equal_to_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<std_ranges_less > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_17: Value<std_less_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_18: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_19: Value<std_ranges_greater_equal > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_20: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_21: Value<AnyPtr > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    match (
                        match (
                            match (
                                {
                                    {
                                        let mut __tmp_6 = {
                                            ({ (*v.borrow()).clone() } == {
                                                (a.decay().offset((1) as isize)).to_any()
                                            })
                                        };
                                        libcc2rs::cout()
                                            .with_mut(|__v: &mut Stream| __v.put(__tmp_6));
                                    };
                                    {
                                        let mut __tmp_7 = {
                                            ({ (a.decay().offset(1)).to_any() } == {
                                                (*v.borrow()).clone()
                                            })
                                        };
                                        libcc2rs::cout()
                                            .with_mut(|__v: &mut Stream| __v.put(__tmp_7));
                                        libcc2rs::cout()
                                    }
                                },
                                {
                                    {
                                        temporary!(
                                            __tmp_10 = Rc::new(RefCell::new(
                                                (a.decay().offset(0)).offset((1) as isize)
                                            ))
                                        );
                                        std_ranges_equal_to::operator_call_1_int_ptr_void_ptrref(
                                            LvalueRef::bind(temporary!(
                                                __tmp_9 = Rc::new(RefCell::new(
                                                    <std_ranges_equal_to>::default()
                                                ))
                                            )),
                                            RvalueRef::bind(__tmp_10.as_pointer()),
                                            LvalueRef::bind(v.as_pointer()),
                                        )
                                    }
                                },
                            ) {
                                (__tmp_5, mut __tmp_8) => {
                                    __tmp_5.with_mut(|__v: &mut Stream| __v.put(__tmp_8));
                                    (__tmp_5).clone()
                                }
                            },
                            {
                                {
                                    temporary!(
                                        __tmp_13 =
                                            Rc::new(RefCell::new(a.decay().offset((2) as isize)))
                                    );
                                    std_equal_to_void_::operator_call_1_int_ptr_void_ptrref(
                                        LvalueRef::bind(temporary!(
                                            __tmp_12 = Rc::new(RefCell::new(
                                                <std_equal_to_void_>::default()
                                            ))
                                        )),
                                        RvalueRef::bind(__tmp_13.as_pointer()),
                                        LvalueRef::bind(v.as_pointer()),
                                    )
                                }
                            },
                        ) {
                            (__tmp_4, mut __tmp_11) => {
                                __tmp_4.with_mut(|__v: &mut Stream| __v.put(__tmp_11));
                                (__tmp_4).clone()
                            }
                        },
                        {
                            {
                                std_ranges_less::operator_call_1_int__ref_arr3arr_void_ptrref(
                                    LvalueRef::bind(temporary!(
                                        __tmp_15 =
                                            Rc::new(RefCell::new(<std_ranges_less>::default()))
                                    )),
                                    a.decay(),
                                    LvalueRef::bind(v.as_pointer()),
                                )
                            }
                        },
                    ) {
                        (__tmp_3, mut __tmp_14) => {
                            __tmp_3.with_mut(|__v: &mut Stream| __v.put(__tmp_14));
                            (__tmp_3).clone()
                        }
                    },
                    {
                        {
                            temporary!(
                                __tmp_18 = Rc::new(RefCell::new(a.decay().offset((2) as isize)))
                            );
                            std_less_void_::operator_call_1_void_ptrref_int_ptr(
                                LvalueRef::bind(temporary!(
                                    __tmp_17 = Rc::new(RefCell::new(<std_less_void_>::default()))
                                )),
                                LvalueRef::bind(v.as_pointer()),
                                RvalueRef::bind(__tmp_18.as_pointer()),
                            )
                        }
                    },
                ) {
                    (__tmp_2, mut __tmp_16) => {
                        __tmp_2.with_mut(|__v: &mut Stream| __v.put(__tmp_16));
                        (__tmp_2).clone()
                    }
                },
            ) {
                (__tmp_1,) => {
                    __tmp_1.with_mut(|__v: &mut Stream| {
                        __v.put({
                            temporary!(
                                __tmp_20 = Rc::new(RefCell::new(a.decay().offset((1) as isize)))
                            );
                            temporary!(
                                __tmp_21 = Rc::new(RefCell::new(
                                    (a.decay().offset((1) as isize)).to_any()
                                ))
                            );
                            std_ranges_greater_equal::operator_call_1_int_ptr_void_ptr(
                                LvalueRef::bind(temporary!(
                                    __tmp_19 = Rc::new(RefCell::new(
                                        <std_ranges_greater_equal>::default()
                                    ))
                                )),
                                RvalueRef::bind(__tmp_20.as_pointer()),
                                RvalueRef::bind(__tmp_21.as_pointer()),
                            )
                        })
                    });
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    let cv: Value<AnyPtr> = Rc::new(RefCell::new((a.decay().offset(2)).to_any()));
    {
        temporary!(__tmp_24: Value<std_less_const_void_ptr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| {
                            __v.put({ ({ (*cv.borrow()).clone() } == { (*v.borrow()).clone() }) })
                        });
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| {
                            __v.put({ ({ (*cv.borrow()).clone() } > { (*v.borrow()).clone() }) })
                        });
                        libcc2rs::cout()
                    }
                },
                {
                    {
                        std_less_const_void_ptr_::operator_call(
                            LvalueRef::bind(temporary!(
                                __tmp_24 =
                                    Rc::new(RefCell::new(<std_less_const_void_ptr_>::default()))
                            )),
                            LvalueRef::bind(v.as_pointer()),
                            LvalueRef::bind(cv.as_pointer()),
                        )
                    }
                },
            ) {
                (__tmp_22, mut __tmp_23) => {
                    __tmp_22.with_mut(|__v: &mut Stream| __v.put(__tmp_23));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    let p: Value<(Value<i32>, Value<Vec<i8>>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(1)),
        Rc::new(RefCell::new({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
            __bytes.push(0);
            __bytes
        })),
    )));
    let _dtor_p = DestroyGuard::new(&p);
    {
        {
            let mut __tmp_25 = {
                ((*p.borrow()).0.as_pointer()) == ({ (*p.borrow()).get_value::<0>().as_pointer() })
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_25));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    let g: Value<std___cpp2rust_partial_true__F_> = Rc::new(RefCell::new({
        temporary!(__tmp_26: Value<F > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_26 = Rc::new(RefCell::new(<F>::default())));
            bind_front_9(RvalueRef::bind(__tmp_26.as_pointer()))
        }
    }));
    let cg: Value<std___cpp2rust_partial_true__F_> = Rc::new(RefCell::new(*g.borrow()));
    {
        match (
            match (
                match (
                    {
                        let mut __tmp_30 = {
                            {
                                std___cpp2rust_partial_true__F_::operator_call_3(LvalueRef::bind(
                                    g.as_pointer(),
                                ))
                            }
                        };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_30));
                        libcc2rs::cout()
                    },
                    {
                        {
                            std___cpp2rust_partial_true__F_::operator_call_5(LvalueRef::bind(
                                cg.as_pointer(),
                            ))
                        }
                    },
                ) {
                    (__tmp_29, mut __tmp_31) => {
                        __tmp_29.with_mut(|__v: &mut Stream| __v.put(__tmp_31));
                        (__tmp_29).clone()
                    }
                },
                {
                    {
                        std___cpp2rust_partial_true__F_::operator_call_7(RvalueRef::bind(
                            g.as_pointer(),
                        ))
                    }
                },
            ) {
                (__tmp_28, mut __tmp_32) => {
                    __tmp_28.with_mut(|__v: &mut Stream| __v.put(__tmp_32));
                    (__tmp_28).clone()
                }
            },
            {
                {
                    std___cpp2rust_partial_true__F_::operator_call_9(RvalueRef::bind(
                        cg.as_pointer(),
                    ))
                }
            },
        ) {
            (__tmp_27, mut __tmp_33) => {
                __tmp_27.with_mut(|__v: &mut Stream| __v.put(__tmp_33));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    object!(
        mut items,
        CxxVector<(Value<Ptr<Node>>, Value<i32>)>,
        |items| CxxVector::construct(items, ())
    );
    let n1: Value<Node> = Rc::new(RefCell::new(Node {
        v: 1,
        next: Ptr::<Node>::null(),
    }));
    let n2: Value<Node> = Rc::new(RefCell::new(Node {
        v: 2,
        next: (n1.as_pointer()),
    }));
    CxxVector::emplace_back(
        &mut items,
        (
            <RvalueRef<Ptr<Node>>>::bind((Rc::new(RefCell::new(n1.as_pointer()))).as_pointer()),
            <RvalueRef<i32>>::bind((Rc::new(RefCell::new(1))).as_pointer()),
        ),
    );
    CxxVector::emplace_back(
        &mut items,
        (
            <RvalueRef<Ptr<Node>>>::bind((Rc::new(RefCell::new(n2.as_pointer()))).as_pointer()),
            <RvalueRef<i32>>::bind((Rc::new(RefCell::new(2))).as_pointer()),
        ),
    );
    {
        let __begin1: Value<RandomAccessIterator<(Value<Ptr<Node>>, Value<i32>)>> =
            Rc::new(RefCell::new((items).begin()));
        let __end1: Value<RandomAccessIterator<(Value<Ptr<Node>>, Value<i32>)>> =
            Rc::new(RefCell::new((items).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let __decomp_10: Ptr<(Value<Ptr<Node>>, Value<i32>)> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            let node: Ptr<Ptr<Node>> = {
                (*__decomp_10.upgrade().deref())
                    .get_value::<0>()
                    .as_pointer()
            };
            let k: Ptr<i32> = {
                (*__decomp_10.upgrade().deref())
                    .get_value::<1>()
                    .as_pointer()
            };
            {
                {
                    {
                        let mut __tmp_34 = { field!(node.read(), v).read() };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_34));
                    };
                    {
                        let mut __tmp_35 = { k.read() };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_35));
                    }
                };
                {
                    let mut __tmp_36 = { (field!(node.read(), next).cloned()).is_null() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_36));
                }
            };
        }
    }
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
    };
    0
}
pub fn invoke_5(f: LvalueRef<F>) -> i32 {
    let f = f.as_pointer();
    return { __invoke_0(LvalueRef::bind((f).clone())) };
}
pub fn invoke_6(f: LvalueRef<Const<F>>) -> i32 {
    let f = f.const_cast();
    return { __invoke_1(LvalueRef::bind((f).clone())) };
}
pub fn invoke_7(f: RvalueRef<F>) -> i32 {
    let f = f.as_pointer();
    return { __invoke_2(RvalueRef::bind((f).clone())) };
}
pub fn invoke_8(f: RvalueRef<Const<F>>) -> i32 {
    let f = f.const_cast();
    return { __invoke_3(RvalueRef::bind((f).clone())) };
}
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Value<Ptr<Node>>, Value<i32>)>,
        (RvalueRef<Ptr<Node>>, RvalueRef<i32>),
        OrphanRuleMarker,
    > for (Value<Ptr<Node>>, Value<i32>)
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Value<Ptr<Node>>, Value<i32>)>>,
        p: Ptr<(Value<Ptr<Node>>, Value<i32>)>,
        __args: (RvalueRef<Ptr<Node>>, RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_pointer();
        let args_2 = args_2.as_pointer();
        let args_3 = args_3.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<(Value<Ptr<Node>>, Value<i32>)>();
            (__p.clone()).write((
                Rc::new(RefCell::new(args_2.read())),
                Rc::new(RefCell::new(args_3.read())),
            ));
            __p
        });
    }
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
    let _ = in_place_index_4.with(|_| ());
}
