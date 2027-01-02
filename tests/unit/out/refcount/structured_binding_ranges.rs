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
pub struct std_in_place_t {}
thread_local!(
    pub static in_place_index_0: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_identity {}
impl std_identity {
    pub fn operator_call_1_int_ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<i32>,
    ) -> LvalueRef<i32> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        return LvalueRef::bind((t_).clone());
    }
    pub fn operator_call_1_int(this: LvalueRef<Const<Self>>, t_: RvalueRef<i32>) -> RvalueRef<i32> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        return RvalueRef::bind((t_).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_equal_to {}
impl std_ranges_equal_to {
    pub fn operator_call_1_int_int_ref(
        this: LvalueRef<Const<Self>>,
        t_: RvalueRef<i32>,
        u_: LvalueRef<i32>,
    ) -> bool {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        let u_ = u_.as_pointer();
        return { t_.read() } == { u_.read() };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_unreachable_sentinel_t {}
thread_local!(
    pub static enable_borrowed_range_1: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__Begin {}
impl std_ranges___access__Begin {
    fn _S_noexcept_1_class_std_ranges_iota_view_int__int__ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_single_view_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_iota_view_int__int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_iota_view_int__int_>,
    ) -> std_ranges_iota_view_int__int___Iterator {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return { std_ranges_iota_view_int__int_::begin(LvalueRef::bind((t_).clone())) };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ >,
    ) -> std_ranges_iota_view_int__int___Iterator {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_single_view_int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_single_view_int_>,
    ) -> Ptr<i32> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return { std_ranges_single_view_int_::begin_5(LvalueRef::bind((t_).clone())) };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__End {}
impl std_ranges___access__End {
    fn _S_noexcept_1_class_std_ranges_iota_view_int__int__ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_single_view_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_iota_view_int__int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_iota_view_int__int_>,
    ) -> std_ranges_iota_view_int__int___Iterator {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return { std_ranges_iota_view_int__int_::end_9(LvalueRef::bind((t_).clone())) };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ >,
    ) -> std_ranges_iota_view_int__int___Iterator {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::end ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_single_view_int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_single_view_int_>,
    ) -> Ptr<i32> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return { std_ranges_single_view_int_::end_7(LvalueRef::bind((t_).clone())) };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__Size {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__Empty {}
thread_local!(
    pub static begin_2: Value<std_ranges___access__Begin> =
        Rc::new(RefCell::new(<std_ranges___access__Begin>::default()));
);
thread_local!(
    pub static end_3: Value<std_ranges___access__End> =
        Rc::new(RefCell::new(<std_ranges___access__End>::default()));
);
thread_local!(
    pub static size_4: Value<std_ranges___access__Size> =
        Rc::new(RefCell::new(<std_ranges___access__Size>::default()));
);
thread_local!(
    pub static empty_5: Value<std_ranges___access__Empty> =
        Rc::new(RefCell::new(<std_ranges___access__Empty>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_iota_view_int__int__ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_single_view_int__ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___advance_fn {}
thread_local!(
    pub static advance_6: Value<std_ranges___advance_fn> =
        Rc::new(RefCell::new(<std_ranges___advance_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___prev_fn {}
thread_local!(
    pub static prev_7: Value<std_ranges___prev_fn> =
        Rc::new(RefCell::new(<std_ranges___prev_fn>::default()));
);
pub fn __invoke_8(f: LvalueRef<std_identity>, args: RvalueRef<i32>) -> RvalueRef<i32> {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return RvalueRef::bind(
            ({
                std_identity::operator_call_1_int(
                    LvalueRef::bind((f).clone()),
                    RvalueRef::bind((args).clone()),
                )
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_9(f: LvalueRef<std_identity>, args: LvalueRef<i32>) -> LvalueRef<i32> {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return LvalueRef::bind(
            ({
                std_identity::operator_call_1_int_ref(
                    LvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_10(
    f: LvalueRef<std_ranges_equal_to>,
    args_1: RvalueRef<i32>,
    args_2: LvalueRef<i32>,
) -> bool {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            std_ranges_equal_to::operator_call_1_int_int_ref(
                LvalueRef::bind((f).clone()),
                RvalueRef::bind((args_1).clone()),
                LvalueRef::bind((args_2).clone()),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub type std_ranges_subrange_kind = bool;
pub const std_ranges_subrange_kind_unsized: std_ranges_subrange_kind = false;
pub const std_ranges_subrange_kind_sized: std_ranges_subrange_kind = true;
impl std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ { pub  fn constructor_2_1(this: Ptr<Self>, mut i_: std_ranges_iota_view_int__int___Iterator , mut s_: std_ranges_iota_view_int__int___Iterator , ) { field!(this, __base).write(<std_ranges_view_interface_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ >::default() ); field!(this, _M_begin).write(i_ ); field!(this, _M_end).write(s_ ); std_ranges_subrange_std_ranges_iota_view_int__int___Iterator___Size_unsigned_long__false_::constructor_1(field_ptr!(this, _M_size), 0_u64 ) ;
} }
thread_local!(
    static _S_store_size_11: Value<bool> = Rc::new(RefCell::new(
        (((true) as std_ranges_subrange_kind) == std_ranges_subrange_kind_sized) && (!(true)),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges_subrange_std_ranges_iota_view_int__int___Iterator___Size_unsigned_long__false_
{}
impl std_ranges_subrange_std_ranges_iota_view_int__int___Iterator___Size_unsigned_long__false_ {
    pub fn constructor_1(this: Ptr<Self>, mut _a0: u64) {}
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ , #[offset(0)] #[byte_size(4)] _M_begin : std_ranges_iota_view_int__int___Iterator , #[offset(4)] #[byte_size(4)] _M_end : std_ranges_iota_view_int__int___Iterator , #[offset(0)] #[byte_size(1)] _M_size : std_ranges_subrange_std_ranges_iota_view_int__int___Iterator___Size_unsigned_long__false_ , }
impl std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, __base).write(<std_ranges_view_interface_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ >::default() ); field!(this, _M_begin).write(<std_ranges_iota_view_int__int___Iterator >::default() ); field!(this, _M_end).write(<std_ranges_iota_view_int__int___Iterator >::default() ); std_ranges_subrange_std_ranges_iota_view_int__int___Iterator___Size_unsigned_long__false_::constructor_1(field_ptr!(this, _M_size), 0_u64 ) ;
} pub fn begin_8 ( this: LvalueRef<Const<Self>> , ) -> std_ranges_iota_view_int__int___Iterator { let this = this.const_cast(); return field!(this , _M_begin).read() ;
} pub fn end ( this: LvalueRef<Const<Self>> , ) -> std_ranges_iota_view_int__int___Iterator { let this = this.const_cast(); return field!(this , _M_end).read() ;
} }
pub fn get_12(
    r_: RvalueRef<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ >,
) -> std_ranges_iota_view_int__int___Iterator {
    let r_ = r_.as_pointer();
    {
        return {
            std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind((r_ ).clone()) , )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn get_13(
    r_: RvalueRef<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ >,
) -> std_ranges_iota_view_int__int___Iterator {
    let r_ = r_.as_pointer();
    {
        return {
            std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::end ( LvalueRef::bind((r_ ).clone()) , )
        };
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___search_fn {}
impl std_ranges___search_fn {
    pub fn operator_call_1_struct_std_ranges_iota_view_int__int___Iterator_struct_std_ranges_iota_view_int__int___Iterator_int_ptr_int_ptr_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( this: LvalueRef<Const<Self>> , first1_ : std_ranges_iota_view_int__int___Iterator , last1_ : std_ranges_iota_view_int__int___Iterator , mut first2_ : Ptr< i32 > , mut last2_ : Ptr< i32 > , pred_ : std_ranges_equal_to , proj1_ : std_identity , proj2_ : std_identity , ) -> std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_{
        let this = this.const_cast();
        let first1_: Value<std_ranges_iota_view_int__int___Iterator> =
            Rc::new(RefCell::new(first1_));
        let last1_: Value<std_ranges_iota_view_int__int___Iterator> = Rc::new(RefCell::new(last1_));
        let pred_: Value<std_ranges_equal_to> = Rc::new(RefCell::new(pred_));
        let proj1_: Value<std_identity> = Rc::new(RefCell::new(proj1_));
        let proj2_: Value<std_identity> = Rc::new(RefCell::new(proj2_));
        if ({
            operator_eq_14(
                LvalueRef::bind(first1_.as_pointer()),
                LvalueRef::bind(last1_.as_pointer()),
            )
        }) || ({ (first2_).clone() } == { (last2_).clone() })
        {
            return {
                let __v: Value<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::constructor_2_1(__v.as_pointer(), {  *first1_.borrow()   }, {  *first1_.borrow()   }) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        }
        'loop_: while true {
            'loop_: while true {
                if {
                    operator_eq_14(
                        LvalueRef::bind(first1_.as_pointer()),
                        LvalueRef::bind(last1_.as_pointer()),
                    )
                } {
                    return {
                        let __v: Value<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::constructor_2_1(__v.as_pointer(), {  *first1_.borrow()   }, {  *first1_.borrow()   }) ;
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    };
                }
                if {
                    temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        __invoke_10 ( LvalueRef ::bind ( pred_ .as_pointer() ) , RvalueRef ::bind ( (  { temporary!(__tmp_0 = Rc::new(RefCell::new(  { std_ranges_iota_view_int__int___Iterator :: operator_deref ( LvalueRef::bind(first1_ .as_pointer() ) , ) }   ))); __invoke_8 ( LvalueRef ::bind ( proj1_ .as_pointer() ) , RvalueRef ::bind ( __tmp_0.as_pointer() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { __invoke_9 ( LvalueRef ::bind ( proj2_ .as_pointer() ) , LvalueRef ::bind ( (first2_ ).clone() ) , ) }   ).as_pointer() ) , )
                    }
                } {
                    break;
                }
                std_ranges_iota_view_int__int___Iterator::operator_inc_5(LvalueRef::bind(
                    first1_.as_pointer(),
                ));
            }
            let cur1_: Value<std_ranges_iota_view_int__int___Iterator> =
                Rc::new(RefCell::new(*first1_.borrow()));
            let mut cur2_: Ptr<i32> = (first2_).clone();
            'loop_: while true {
                if { (*cur2_.prefix_inc()).clone() } == { (last2_).clone() } {
                    return {
                        let __v: Value<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::constructor_2_1(__v.as_pointer(), {  *first1_.borrow()   }, {  *(  { std_ranges_iota_view_int__int___Iterator :: operator_inc_5 ( LvalueRef::bind(cur1_ .as_pointer() ) , ) }   ).as_pointer().upgrade().deref()   }) ;
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    };
                }
                if {
                    operator_eq_14(
                        LvalueRef::bind(
                            ({
                                std_ranges_iota_view_int__int___Iterator::operator_inc_5(
                                    LvalueRef::bind(cur1_.as_pointer()),
                                )
                            })
                            .as_pointer(),
                        ),
                        LvalueRef::bind(last1_.as_pointer()),
                    )
                } {
                    return {
                        let __v: Value<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::constructor_2_1(__v.as_pointer(), {  *cur1_.borrow()   }, {  *cur1_.borrow()   }) ;
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    };
                }
                if {
                    temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    !(({
                        __invoke_10 ( LvalueRef ::bind ( pred_ .as_pointer() ) , RvalueRef ::bind ( (  { temporary!(__tmp_1 = Rc::new(RefCell::new(  { std_ranges_iota_view_int__int___Iterator :: operator_deref ( LvalueRef::bind(cur1_ .as_pointer() ) , ) }   ))); __invoke_8 ( LvalueRef ::bind ( proj1_ .as_pointer() ) , RvalueRef ::bind ( __tmp_1.as_pointer() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { __invoke_9 ( LvalueRef ::bind ( proj2_ .as_pointer() ) , LvalueRef ::bind ( (cur2_ ).clone() ) , ) }   ).as_pointer() ) , )
                    }) as bool)
                } {
                    std_ranges_iota_view_int__int___Iterator::operator_inc_5(LvalueRef::bind(
                        first1_.as_pointer(),
                    ));
                    break;
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__class_std_ranges_single_view_int__ref_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( this: LvalueRef<Const<Self>> , r1_: RvalueRef<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ >, r2_: LvalueRef<std_ranges_single_view_int_ >, mut pred_ : std_ranges_equal_to , mut proj1_ : std_identity , mut proj2_ : std_identity , ) -> std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_{
        let this = this.const_cast();
        let r1_ = r1_.as_pointer();
        let r2_ = r2_.as_pointer();
        return {
            std_ranges___search_fn :: operator_call_1_struct_std_ranges_iota_view_int__int___Iterator_struct_std_ranges_iota_view_int__int___Iterator_int_ptr_int_ptr_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( LvalueRef::bind((  this   ).clone()) ,   { std_ranges___access__Begin :: operator_call_2_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__ref ( LvalueRef::bind(begin_2.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r1_ ).clone() ) , ) }   ,   { std_ranges___access__End :: operator_call_2_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__ref ( LvalueRef::bind(end_3.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r1_ ).clone() ) , ) }   ,   { std_ranges___access__Begin :: operator_call_2_class_std_ranges_single_view_int__ref ( LvalueRef::bind(begin_2.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r2_ ).clone() ) , ) }   ,   { std_ranges___access__End :: operator_call_2_class_std_ranges_single_view_int__ref ( LvalueRef::bind(end_3.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r2_ ).clone() ) , ) }   , pred_ , proj1_ , proj2_ , )
        };
    }
}
thread_local!(
    pub static search_15: Value<std_ranges___search_fn> =
        Rc::new(RefCell::new(<std_ranges___search_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std_ranges___detail___box_int_ {
    #[offset(0)]
    _M_value: i32,
}
impl std_ranges___detail___box_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, t_: RvalueRef<i32>) {
        let t_ = t_.as_pointer();
        field!(this, _M_value).write(t_.read());
    }
    pub fn operator_arrow_16(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return field_ptr!(this, _M_value);
    }
}
impl Default for std_ranges___detail___box_int_ {
    fn default() -> Self {
        { std_ranges___detail___box_int_ { _M_value: 0_i32 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std_ranges_single_view_int_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_view_interface_std_ranges_single_view_int__,
    #[offset(0)]
    #[byte_size(4)]
    _M_value: std_ranges___detail___box_int_,
}
impl std_ranges_single_view_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, t_: RvalueRef<i32>) {
        let t_ = t_.as_pointer();
        field!(this, __base)
            .write(<std_ranges_view_interface_std_ranges_single_view_int__>::default());
        std_ranges___detail___box_int_::constructor_3(
            field_ptr!(this, _M_value),
            RvalueRef::bind((t_).clone()),
        );
    }
    pub fn begin_5(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return { std_ranges_single_view_int_::data_10(LvalueRef::bind(this.clone())) };
    }
    pub fn end_7(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return ({ std_ranges_single_view_int_::data_10(LvalueRef::bind(this.clone())) })
            .offset((1) as isize);
    }
    pub fn data_10(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return {
            std_ranges___detail___box_int_::operator_arrow_16(LvalueRef::bind(field_ptr!(
                this, _M_value
            )))
        };
    }
}
impl Default for std_ranges_single_view_int_ {
    fn default() -> Self {
        {
            std_ranges_single_view_int_ {
                __base: <std_ranges_view_interface_std_ranges_single_view_int__>::default(),
                _M_value: <std_ranges___detail___box_int_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___detail___iota_view_iter_cat_int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std_ranges_iota_view_int__int___Sentinel {
    #[offset(0)]
    _M_bound: i32,
}
impl std_ranges_iota_view_int__int___Sentinel {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std_ranges_iota_view_int__int___Sentinel {
    fn default() -> Self {
        { std_ranges_iota_view_int__int___Sentinel { _M_bound: 0_i32 } }
    }
}
pub fn operator_eq_14(
    x_: LvalueRef<Const<std_ranges_iota_view_int__int___Iterator>>,
    y_: LvalueRef<Const<std_ranges_iota_view_int__int___Iterator>>,
) -> bool {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return { field!(x_, _M_value).read() } == { field!(y_, _M_value).read() };
}
pub fn operator_cmp_16(
    x_: LvalueRef<Const<std_ranges_iota_view_int__int___Iterator>>,
    y_: LvalueRef<Const<std_ranges_iota_view_int__int___Iterator>>,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &(field!(x_, _M_value).read()),
        &(field!(y_, _M_value).read()),
    ));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std_ranges_iota_view_int__int___Iterator {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges___detail___iota_view_iter_cat_int_,
    #[offset(0)]
    _M_value: i32,
}
impl std_ranges_iota_view_int__int___Iterator {
    fn _S_iter_concept() -> RandomAccessIteratorTag {
        {
            return RandomAccessIteratorTag;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut value_: i32) {
        field!(this, __base).write(<std_ranges___detail___iota_view_iter_cat_int_>::default());
        field!(this, _M_value).write(value_);
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, _M_value).read();
    }
    pub fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ranges_iota_view_int__int___Iterator> {
        let this = this.as_pointer();
        field!(this, _M_value).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std_ranges_iota_view_int__int___Iterator {
    type DifferenceType = i64;
    type ValueType = i32;
    type Pointer = ();
    type Reference = i32;
    type IteratorCategory = InputIteratorTag;
}
impl Default for std_ranges_iota_view_int__int___Iterator {
    fn default() -> Self {
        {
            std_ranges_iota_view_int__int___Iterator {
                __base: <std_ranges___detail___iota_view_iter_cat_int_>::default(),
                _M_value: 0_i32,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_iota_view_int__int_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_view_interface_std_ranges_iota_view_int__int__,
    #[offset(0)]
    _M_value: i32,
    #[offset(4)]
    _M_bound: i32,
}
impl std_ranges_iota_view_int__int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, mut value_: i32, mut bound_: i32) {
        field!(this, __base)
            .write(<std_ranges_view_interface_std_ranges_iota_view_int__int__>::default());
        field!(this, _M_value).write(value_);
        field!(this, _M_bound).write(bound_);
        {
            let mut __do_while = true;
            'loop_: while __do_while || (false) {
                __do_while = false;
                {}
            }
        }
    }
    pub fn begin(this: LvalueRef<Const<Self>>) -> std_ranges_iota_view_int__int___Iterator {
        let this = this.const_cast();
        return {
            let __v: Value<std_ranges_iota_view_int__int___Iterator> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_iota_view_int__int___Iterator::constructor_2(
                __v.as_pointer(),
                field!(this, _M_value).read(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end_9(this: LvalueRef<Const<Self>>) -> std_ranges_iota_view_int__int___Iterator {
        let this = this.const_cast();
        return {
            let __v: Value<std_ranges_iota_view_int__int___Iterator> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_iota_view_int__int___Iterator::constructor_2(
                __v.as_pointer(),
                field!(this, _M_bound).read(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
impl Default for std_ranges_iota_view_int__int_ {
    fn default() -> Self {
        {
            std_ranges_iota_view_int__int_ {
                __base: <std_ranges_view_interface_std_ranges_iota_view_int__int__>::default(),
                _M_value: 0_i32,
                _M_bound: 0_i32,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views__Single {}
impl std_ranges_views__Single {
    pub fn operator_call_1_int(
        this: LvalueRef<Const<Self>>,
        e_: RvalueRef<i32>,
    ) -> std_ranges_single_view_int_ {
        let this = this.const_cast();
        let e_ = e_.as_pointer();
        return {
            let __v: Value<std_ranges_single_view_int_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_single_view_int_::constructor_3(
                __v.as_pointer(),
                RvalueRef::bind((e_).clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
thread_local!(
    pub static single_17: Value<std_ranges_views__Single> =
        Rc::new(RefCell::new(<std_ranges_views__Single>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views__Iota {}
impl std_ranges_views__Iota {
    pub fn operator_call_2_int_int(
        this: LvalueRef<Const<Self>>,
        e_: RvalueRef<i32>,
        f_: RvalueRef<i32>,
    ) -> std_ranges_iota_view_int__int_ {
        let this = this.const_cast();
        let e_ = e_.as_pointer();
        let f_ = f_.as_pointer();
        return {
            let __v: Value<std_ranges_iota_view_int__int_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_iota_view_int__int_::constructor_3(__v.as_pointer(), e_.read(), f_.read());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
thread_local!(
    pub static iota_18: Value<std_ranges_views__Iota> =
        Rc::new(RefCell::new(<std_ranges_views__Iota>::default()));
);
thread_local!(
    pub static elements_19: Value<std_ranges_views__Elements_0_> =
        Rc::new(RefCell::new(<std_ranges_views__Elements_0_>::default()));
);
thread_local!(
    pub static elements_20: Value<std_ranges_views__Elements_1_> =
        Rc::new(RefCell::new(<std_ranges_views__Elements_1_>::default()));
);
pub fn find_next_21(
    base: LvalueRef<std_ranges_iota_view_int__int_>,
    pattern: LvalueRef<std_ranges_single_view_int_>,
    mut it: std_ranges_iota_view_int__int___Iterator,
) -> i32 {
    let base = base.as_pointer();
    let pattern = pattern.as_pointer();
    let __decomp_22 : Value<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new({ temporary!(__tmp_2: Value<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { let __object = search_15.with(|v| v.as_pointer()) ; temporary!(__tmp_2, std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::constructor_2_1(__tmp_2.as_pointer(), it ,   { std_ranges___access__End :: operator_call_2_class_std_ranges_iota_view_int__int__ref ( LvalueRef::bind(end_3.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (base ).clone() ) , ) }   ) ); std_ranges___search_fn :: operator_call_2_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__class_std_ranges_single_view_int__ref_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_2.as_pointer() ) , LvalueRef ::bind ( (pattern ).clone() ) , <std_ranges_equal_to >::default() , <std_identity >::default() , <std_identity >::default() , ) }   } )) ;
    let b: Value<std_ranges_iota_view_int__int___Iterator> = Rc::new(RefCell::new({
        get_12(RvalueRef::bind(__decomp_22.as_pointer()))
    }));
    let mut e: std_ranges_iota_view_int__int___Iterator =
        { get_13(RvalueRef::bind(__decomp_22.as_pointer())) };
    return {
        std_ranges_iota_view_int__int___Iterator::operator_deref(LvalueRef::bind(b.as_pointer()))
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let r: Value<std_ranges_iota_view_int__int_> = Rc::new(RefCell::new({
        temporary!(__tmp_3: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_4: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_3 = Rc::new(RefCell::new(0)));
            temporary!(__tmp_4 = Rc::new(RefCell::new(5)));
            std_ranges_views__Iota::operator_call_2_int_int(
                LvalueRef::bind(iota_18.with(|v| v.as_pointer())),
                RvalueRef::bind(__tmp_3.as_pointer()),
                RvalueRef::bind(__tmp_4.as_pointer()),
            )
        }
    }));
    let p: Value<std_ranges_single_view_int_> = Rc::new(RefCell::new({
        temporary!(__tmp_5: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_5 = Rc::new(RefCell::new(3)));
            std_ranges_views__Single::operator_call_1_int(
                LvalueRef::bind(single_17.with(|v| v.as_pointer())),
                RvalueRef::bind(__tmp_5.as_pointer()),
            )
        }
    }));
    printf!(b"%d\n", {
        find_next_21(
            LvalueRef::bind(r.as_pointer()),
            LvalueRef::bind(p.as_pointer()),
            {
                std_ranges___access__Begin::operator_call_2_class_std_ranges_iota_view_int__int__ref(
                    LvalueRef::bind(begin_2.with(|v| v.as_pointer())),
                    LvalueRef::bind(r.as_pointer()),
                )
            },
        )
    });
    0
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
pub struct std_ranges_views__Elements_0_;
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
pub struct std_ranges_views__Elements_1_;
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
    let _ = enable_borrowed_range_1.with(|_| ());
    let _ = begin_2.with(|_| ());
    let _ = end_3.with(|_| ());
    let _ = size_4.with(|_| ());
    let _ = empty_5.with(|_| ());
    let _ = advance_6.with(|_| ());
    let _ = prev_7.with(|_| ());
    let _ = _S_store_size_11.with(|_| ());
    let _ = search_15.with(|_| ());
    let _ = single_17.with(|_| ());
    let _ = iota_18.with(|_| ());
    let _ = elements_19.with(|_| ());
    let _ = elements_20.with(|_| ());
}
