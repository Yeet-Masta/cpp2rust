#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut in_place_index_0: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__Begin {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__End {
    __empty: EmptyObject,
}
pub static mut begin_1: std::cell::LazyCell<std_ranges___access__Begin> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Begin>::default() });
pub static mut end_2: std::cell::LazyCell<std_ranges___access__End> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__End>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___advance_fn {
    __empty: EmptyObject,
}
pub static mut advance_3: std::cell::LazyCell<std_ranges___advance_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___advance_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___next_fn {
    __empty: EmptyObject,
}
pub static mut next_4: std::cell::LazyCell<std_ranges___next_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___next_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_in_out_result___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_basic_string_char__std_char_traits_char___std_allocator_char___ptr_
{
    pub in_: RandomAccessIterator<Vec<libc::c_char>>,
    pub out: *mut Vec<libc::c_char>,
}
impl std_ranges_in_out_result___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_basic_string_char__std_char_traits_char___std_allocator_char___ptr_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).in_).write(RandomAccessIterator::default() ); (&raw mut (*this).out).write(std::ptr::null_mut() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___copy_fn {
    __empty: EmptyObject,
}
pub static mut copy_5: std::cell::LazyCell<std_ranges___copy_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___copy_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___copy_n_fn {
    __empty: EmptyObject,
}
pub static mut copy_n_6: std::cell::LazyCell<std_ranges___copy_n_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___copy_n_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___fill_n_fn {
    __empty: EmptyObject,
}
pub static mut fill_n_7: std::cell::LazyCell<std_ranges___fill_n_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___fill_n_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_Agg_ {
    __empty: EmptyObject,
}
impl std_default_delete_Agg_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut Agg) {
        let this = this.as_ptr() as *const std_default_delete_Agg_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((::std::mem::size_of::<Agg>()) > (0_usize), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Agg_ptr__std_default_delete_Agg___true_ {
    pub pointer_: *mut Agg,
}
impl std___unique_ptr_data_Agg_ptr__std_default_delete_Agg___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Agg) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Agg) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_Agg_ptr__std_default_delete_Agg___true_;
        let mut deleter: std_default_delete_Agg_ = <std_default_delete_Agg_>::default();
        std_default_delete_Agg_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
impl std_unique_ptr_Agg__std_default_delete_Agg__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Agg) {
        std___unique_ptr_data_Agg_ptr__std_default_delete_Agg___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_unique_ptr_Agg__std_default_delete_Agg__ {
    data_: std___unique_ptr_data_Agg_ptr__std_default_delete_Agg___true_,
}
impl std_unique_ptr_Agg__std_default_delete_Agg__ {
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Agg {
        let this = this.as_ptr() as *const std_unique_ptr_Agg__std_default_delete_Agg__;
        return (*this).data_.pointer_;
    }
}
impl Destructible for std_unique_ptr_Agg__std_default_delete_Agg__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_unique_ptr_Agg__std_default_delete_Agg__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut Agg = (*this).data_.pointer_;
                std___unique_ptr_data_Agg_ptr__std_default_delete_Agg___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
pub unsafe fn make_unique_8(
    __return: *mut std_unique_ptr_Agg__std_default_delete_Agg__,
    args: RvalueRef<Agg>,
) {
    let args = args.as_ptr() as *mut Agg;
    std_unique_ptr_Agg__std_default_delete_Agg__::constructor_3_1(__return, {
        let __p: *mut Agg = Box::leak(Box::new(<Agg>::zero_init()));
        Agg::constructor_3(__p, RvalueRef::bind(args));
        __p
    });
    return;
}
pub unsafe fn __voidify_9(obj_: LvalueRef<Vec<libc::c_char>>) -> *mut ::libc::c_void {
    let obj_ = obj_.as_ptr() as *mut Vec<libc::c_char>;
    return ((obj_) as *const ::libc::c_void).cast_mut();
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___destroy_fn {
    __empty: EmptyObject,
}
impl std_ranges___destroy_fn {
    pub unsafe fn operator_call_1_class_std_basic_string_char__ptr_class_std_basic_string_char__ptr(
        this: LvalueRef<Const<Self>>,
        mut first_: *mut Vec<libc::c_char>,
        mut last_: *mut Vec<libc::c_char>,
    ) -> *mut Vec<libc::c_char> {
        let this = this.as_ptr() as *const std_ranges___destroy_fn;
        {
            'loop_: while (first_) != (last_) {
                'for_body: {
                    std_ranges___destroy_at_fn::operator_call_1_class_std_basic_string_char_(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut destroy_at_10,
                            )),
                        ),
                        first_,
                    );
                }
                first_.prefix_inc();
            }
            return first_;
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut destroy_11: std::cell::LazyCell<std_ranges___destroy_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___destroy_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std_ranges___detail__DestroyGuard_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr_
{
    _M_first: *mut Vec<libc::c_char>,
    _M_cur: *const *mut Vec<libc::c_char>,
}
impl std_ranges___detail__DestroyGuard_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr_ { pub unsafe fn constructor_1(this: *mut Self, iter_: LvalueRef<Const<*mut Vec<libc::c_char> >>, ) { let iter_ =  iter_.as_ptr() as *const *mut Vec<libc::c_char>  ; (&raw mut (*this)._M_first).write(  * iter_   ); (&raw mut (*this)._M_cur).write( iter_   ); } pub unsafe fn release ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_ranges___detail__DestroyGuard_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr_  ; ( * this ) . _M_cur = std::ptr::null() ;
} }
impl Destructible for std_ranges___detail__DestroyGuard_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_ranges___detail__DestroyGuard_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr_  ; if ! ( ( ( * this ) . _M_cur ).is_null() ) {   { let _first_: *mut Vec<libc::c_char>  = ( * this ) . _M_first ; let _last_: *mut Vec<libc::c_char>  =   * ( * this ) . _M_cur   ; std_ranges___destroy_fn :: operator_call_1_class_std_basic_string_char__ptr_class_std_basic_string_char__ptr ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut destroy_11)) ) , _first_ , _last_ , ) }   ;
} } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___uninitialized_default_construct_fn {
    __empty: EmptyObject,
}
impl std_ranges___uninitialized_default_construct_fn {
    pub unsafe fn operator_call_1_class_std_basic_string_char__ptr_class_std_basic_string_char__ptr(
        this: LvalueRef<Const<Self>>,
        mut first_: *mut Vec<libc::c_char>,
        mut last_: *mut Vec<libc::c_char>,
    ) -> *mut Vec<libc::c_char> {
        let this = this.as_ptr() as *const std_ranges___uninitialized_default_construct_fn;
        {
            object!(guard_, std_ranges___detail__DestroyGuard_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr_::constructor_1(LvalueRef::bind(& first_ )));
            'loop_: while (first_) != (last_) {
                'for_body: {
                    {
                        let __p: *mut Vec<libc::c_char> =
                            (__voidify_9(LvalueRef::bind(&mut (*first_)))).cast();
                        (__p).write(vec![0]);
                        __p
                    };
                }
                first_.prefix_inc();
            }
            std_ranges___detail__DestroyGuard_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr_::release ( LvalueRef::bind(&raw mut guard_ ) , ) ;
            return first_;
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut uninitialized_default_construct_12: std::cell::LazyCell<
    std_ranges___uninitialized_default_construct_fn,
> = std::cell::LazyCell::new(|| unsafe {
    <std_ranges___uninitialized_default_construct_fn>::default()
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___uninitialized_copy_fn {
    __empty: EmptyObject,
}
impl std_ranges___uninitialized_copy_fn {
    pub unsafe fn operator_call_1_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______class_std_basic_string_char__ptr_class_std_basic_string_char__ptr ( this: LvalueRef<Const<Self>> , ifirst_ : ParameterObject<RandomAccessIterator<Vec<libc::c_char>> > , ilast_ : ParameterObject<RandomAccessIterator<Vec<libc::c_char>> > , mut ofirst_ : *mut Vec<libc::c_char> , mut olast_ : *mut Vec<libc::c_char> , ) -> std_ranges_in_out_result___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_basic_string_char__std_char_traits_char___std_allocator_char___ptr_{
        let ifirst_ = ifirst_.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
        let ilast_ = ilast_.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
        let this = this.as_ptr() as *const std_ranges___uninitialized_copy_fn;
        {
            object!(guard_, std_ranges___detail__DestroyGuard_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr_::constructor_1(LvalueRef::bind(& ofirst_ )));
            'loop_: while (NotEqualComparable::is_not_equal(
                (ifirst_).bind_lvalue_const(),
                (ilast_).bind_lvalue_const(),
            )) && ((ofirst_) != (olast_))
            {
                'for_body: {
                    {
                        let __p: *mut Vec<libc::c_char> =
                            (__voidify_9(LvalueRef::bind(&mut (*ofirst_)))).cast();
                        (__p).write(
                            (*((Indirection::indirection((ifirst_).bind_lvalue_const())).as_ptr()
                                as *mut Vec<libc::c_char>))
                                .clone(),
                        );
                        __p
                    };
                }
                {
                    ofirst_.prefix_inc();
                    &(PrefixIncrement::prefix_increment((ifirst_).bind_lvalue()).as_ptr())
                };
            }
            std_ranges___detail__DestroyGuard_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr_::release ( LvalueRef::bind(&raw mut guard_ ) , ) ;
            return {
                let mut __v: std_ranges_in_out_result___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_basic_string_char__std_char_traits_char___std_allocator_char___ptr_  = ZeroInitialization::zero_init();
                {
                    Constructor::construct(
                        &raw mut (*&raw mut __v).in_,
                        ((ifirst_).bind_rvalue(),),
                    );
                    (&raw mut (*&raw mut __v).out).write(ofirst_);
                };
                __v
            };
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut uninitialized_copy_13: std::cell::LazyCell<std_ranges___uninitialized_copy_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___uninitialized_copy_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___uninitialized_fill_n_fn {
    __empty: EmptyObject,
}
impl std_ranges___uninitialized_fill_n_fn {
    pub unsafe fn operator_call_1_class_std_basic_string_char__ptr_chararr3arr(
        this: LvalueRef<Const<Self>>,
        mut first_: *mut Vec<libc::c_char>,
        mut n_: isize,
        x_: *const [libc::c_char; 3],
    ) -> *mut Vec<libc::c_char> {
        let this = this.as_ptr() as *const std_ranges___uninitialized_fill_n_fn;
        {
            object!(guard_, std_ranges___detail__DestroyGuard_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr_::constructor_1(LvalueRef::bind(& first_ )));
            'loop_: while (n_) > (0_isize) {
                'for_body: {
                    {
                        let __p: *mut Vec<libc::c_char> =
                            (__voidify_9(LvalueRef::bind(&mut (*first_)))).cast();
                        (__p).write({
                            let mut tmp_0_ = { (*x_).as_ptr() };
                            std::slice::from_raw_parts(
                                tmp_0_,
                                (0..).take_while(|&i| *(tmp_0_).add(i) != 0).count() + 1,
                            )
                            .to_vec()
                        });
                        __p
                    };
                }
                {
                    first_.prefix_inc();
                    &(n_.prefix_dec())
                };
            }
            std_ranges___detail__DestroyGuard_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr_::release ( LvalueRef::bind(&raw mut guard_ ) , ) ;
            return first_;
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut uninitialized_fill_n_14: std::cell::LazyCell<std_ranges___uninitialized_fill_n_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___uninitialized_fill_n_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___construct_at_fn {
    __empty: EmptyObject,
}
impl std_ranges___construct_at_fn {
    pub unsafe fn operator_call_1_class_std_basic_string_char__int_char(
        this: LvalueRef<Const<Self>>,
        mut location_: *mut Vec<libc::c_char>,
        args__1: RvalueRef<i32>,
        args__2: RvalueRef<libc::c_char>,
    ) -> *mut Vec<libc::c_char> {
        let this = this.as_ptr() as *const std_ranges___construct_at_fn;
        let args__1 = args__1.as_ptr() as *mut i32;
        let args__2 = args__2.as_ptr() as *mut libc::c_char;
        return construct_at_15(
            location_,
            RvalueRef::bind(args__1),
            RvalueRef::bind(args__2),
        );
    }
}
pub static mut construct_at_16: std::cell::LazyCell<std_ranges___construct_at_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___construct_at_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___destroy_at_fn {
    __empty: EmptyObject,
}
impl std_ranges___destroy_at_fn {
    pub unsafe fn operator_call_1_class_std_basic_string_char_(
        this: LvalueRef<Const<Self>>,
        mut location_: *mut Vec<libc::c_char>,
    ) {
        let this = this.as_ptr() as *const std_ranges___destroy_at_fn;
        {
            Destructible::destroy(ReferenceBinding::bind_lvalue(location_));
        }
    }
}
pub static mut destroy_at_10: std::cell::LazyCell<std_ranges___destroy_at_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___destroy_at_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___destroy_n_fn {
    __empty: EmptyObject,
}
impl std_ranges___destroy_n_fn {
    pub unsafe fn operator_call_1_class_std_basic_string_char__ptr(
        this: LvalueRef<Const<Self>>,
        mut first_: *mut Vec<libc::c_char>,
        mut n_: isize,
    ) -> *mut Vec<libc::c_char> {
        let this = this.as_ptr() as *const std_ranges___destroy_n_fn;
        {
            'loop_: while (n_) > (0_isize) {
                'for_body: {
                    std_ranges___destroy_at_fn::operator_call_1_class_std_basic_string_char_(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut destroy_at_10,
                            )),
                        ),
                        first_,
                    );
                }
                {
                    first_.prefix_inc();
                    &(n_.prefix_dec())
                };
            }
            return first_;
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut destroy_n_17: std::cell::LazyCell<std_ranges___destroy_n_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___destroy_n_fn>::default() });
pub static mut elements_18: std::cell::LazyCell<std_ranges_views__Elements_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Elements_0_>::default() });
pub static mut elements_19: std::cell::LazyCell<std_ranges_views__Elements_1_> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Elements_1_>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct N {
    pub s: Vec<libc::c_char>,
}
impl N {
    pub unsafe fn constructor_1(this: *mut Self, mut c: *const libc::c_char) {
        (&raw mut (*this).s).write(
            std::slice::from_raw_parts(c, (0..).take_while(|&i| *(c).add(i) != 0).count() + 1)
                .to_vec(),
        );
    }
    pub unsafe fn constructor_2(this: *mut Self) {
        (&raw mut (*this).s).write(
            std::slice::from_raw_parts(
                c"d".as_ptr(),
                (0..).take_while(|&i| *(c"d".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec(),
        );
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<N>) {
        let _a0 = _a0.as_ptr() as *mut N;
        (&raw mut (*this).s).write(std::mem::replace(&mut (*_a0).s, vec![0]));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Agg {
    pub a: i32,
    pub b: Vec<libc::c_char>,
    pub c: i32,
}
impl Agg {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Agg>) {
        let _a0 = _a0.as_ptr() as *mut Agg;
        (&raw mut (*this).a).write((*_a0).a);
        (&raw mut (*this).b).write(std::mem::replace(&mut (*_a0).b, vec![0]));
        (&raw mut (*this).c).write((*_a0).c);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).a).write(0_i32);
        (&raw mut (*this).b).write(
            std::slice::from_raw_parts(
                c"dflt".as_ptr(),
                (0..)
                    .take_while(|&i| *(c"dflt".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec(),
        );
        (&raw mut (*this).c).write(((*this).a) + (1));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut raw_: libcc2rs::Aligned<[u8; 128], libcc2rs::Align8> =
        libcc2rs::Aligned::new([0_u8; 128]);
    let mut p: *mut Vec<libc::c_char> = raw_.value.as_mut_ptr() as *mut Vec<libc::c_char>;
    object!(v, CxxVector<Vec<libc::c_char>>, |v| {
        temporary!(__tmp_1: [ Vec<libc::c_char> ; 3] = ZeroInitialization::zero_init());
        Constructor::construct(
            v,
            ((&mut (CxxInitializerList::new(
                temporary!(
                    __tmp_1 = [
                        std::slice::from_raw_parts(
                            c"a".as_ptr(),
                            (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec(),
                        std::slice::from_raw_parts(
                            c"bb".as_ptr(),
                            (0..).take_while(|&i| *(c"bb".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec(),
                        std::slice::from_raw_parts(
                            c"ccc".as_ptr(),
                            (0..)
                                .take_while(|&i| *(c"ccc".as_ptr()).add(i) != 0)
                                .count()
                                + 1
                        )
                        .to_vec(),
                    ]
                ) as *const Vec<libc::c_char>,
                3,
            )))
                .bind_parameter_object(),),
        )
    });
    let mut r : std_ranges_in_out_result___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_basic_string_char__std_char_traits_char___std_allocator_char___ptr_ = { temporary!(__tmp_2: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());temporary!(__tmp_3: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());  { let __object = &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut uninitialized_copy_13)) ; temporary!(__tmp_2 = (v ).begin() ); temporary!(__tmp_3 = (v ).end() ); let _ofirst_: *mut Vec<libc::c_char>  = p ; let _olast_: *mut Vec<libc::c_char>  = p . offset ( ( 4 ) as isize ) ; std_ranges___uninitialized_copy_fn :: operator_call_1_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______class_std_basic_string_char__ptr_class_std_basic_string_char__ptr ( LvalueRef::bind(__object) , ParameterObject::bind(& mut __tmp_2) , ParameterObject::bind(& mut __tmp_3) , _ofirst_ , _olast_ , ) }   } ;
    libc::printf(
        c"%td\n".as_ptr() as *const libc::c_char,
        ((r.out as usize).wrapping_sub(p as usize).cast_signed()
            / ::std::mem::size_of::<Vec<libc::c_char>>().cast_signed()) as i64,
    );
    {
        temporary!(__tmp_4: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_5: libc::c_char = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_4 = 3);
            temporary!(__tmp_5 = 'z' as libc::c_char);
            std_ranges___construct_at_fn::operator_call_1_class_std_basic_string_char__int_char(
                LvalueRef::bind(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut construct_at_16)),
                ),
                p.offset((3) as isize),
                RvalueRef::bind(&mut __tmp_4),
                RvalueRef::bind(&mut __tmp_5),
            )
        }
    };
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (4) {
            'for_body: {
                libc::printf(
                    c"%s ".as_ptr() as *const libc::c_char,
                    (*p.offset((i) as isize)).as_ptr(),
                );
            }
            i.prefix_inc();
        }
    }
    ({
        let _first_: *mut Vec<libc::c_char> = p;
        let _last_: *mut Vec<libc::c_char> = p.offset((4) as isize);
        std_ranges___destroy_fn :: operator_call_1_class_std_basic_string_char__ptr_class_std_basic_string_char__ptr ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut destroy_11)) ) , _first_ , _last_ , )
    });
    std_ranges___uninitialized_fill_n_fn :: operator_call_1_class_std_basic_string_char__ptr_chararr3arr ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut uninitialized_fill_n_14)) ) , p , 2_isize , & std::mem::transmute(*b"ff\0") , ) ;
    libc::printf(
        c"%s\n".as_ptr() as *const libc::c_char,
        (*p.offset((1) as isize)).as_ptr(),
    );
    std_ranges___destroy_n_fn::operator_call_1_class_std_basic_string_char__ptr(
        LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut destroy_n_17))),
        p,
        2_isize,
    );
    {
        let _first_: *mut Vec<libc::c_char> = p;
        let _last_: *mut Vec<libc::c_char> = p.offset((2) as isize);
        std_ranges___uninitialized_default_construct_fn :: operator_call_1_class_std_basic_string_char__ptr_class_std_basic_string_char__ptr ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut uninitialized_default_construct_12)) ) , _first_ , _last_ , )
    };
    libc::printf(
        c"[%s]\n".as_ptr() as *const libc::c_char,
        (*p.offset((0) as isize)).as_ptr(),
    );
    std_ranges___destroy_at_fn::operator_call_1_class_std_basic_string_char_(
        LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut destroy_at_10))),
        p,
    );
    std_ranges___destroy_at_fn::operator_call_1_class_std_basic_string_char_(
        LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut destroy_at_10))),
        p.offset((1) as isize),
    );
    object!(x, Agg, |x| {
        (&raw mut (*x).a).write(4);
        (&raw mut (*x).b).write(
            std::slice::from_raw_parts(
                c"dflt".as_ptr(),
                (0..)
                    .take_while(|&i| *(c"dflt".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec(),
        );
        {
            let (__field, this) = (&raw mut (*x).c, x);
            (__field).write(((*this).a) + (1));
        }
    });
    object!(y, Agg, |y| {
        (&raw mut (*y).a).write(1);
        (&raw mut (*y).b).write(
            std::slice::from_raw_parts(
                c"q".as_ptr(),
                (0..).take_while(|&i| *(c"q".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec(),
        );
        {
            let (__field, this) = (&raw mut (*y).c, y);
            (__field).write(((*this).a) + (1));
        }
    });
    libc::printf(
        c"%d %s %d %s %d\n".as_ptr() as *const libc::c_char,
        x.c,
        (x.b).as_ptr(),
        y.a,
        (y.b).as_ptr(),
        y.c,
    );
    object!(q, std_unique_ptr_Agg__std_default_delete_Agg__, |q| {
        temporary!(__tmp_6: Agg = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_6, {
                (&raw mut (*&raw mut __tmp_6).a).write(2);
                (&raw mut (*&raw mut __tmp_6).b).write(
                    std::slice::from_raw_parts(
                        c"dflt".as_ptr(),
                        (0..)
                            .take_while(|&i| *(c"dflt".as_ptr()).add(i) != 0)
                            .count()
                            + 1,
                    )
                    .to_vec(),
                );
                {
                    let (__field, this) = (&raw mut (*&raw mut __tmp_6).c, &raw mut __tmp_6);
                    (__field).write(((*this).a) + (1));
                }
            });
            make_unique_8(q, RvalueRef::bind(&mut __tmp_6))
        }
    });
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*std_unique_ptr_Agg__std_default_delete_Agg__::operator_arrow(LvalueRef::bind(
            &raw const q,
        )))
        .c,
    );
    return 0;
}
pub unsafe fn raw_address_21(object: LvalueRef<Vec<libc::c_char>>) -> *mut ::libc::c_void {
    let object = object.as_ptr() as *mut Vec<libc::c_char>;
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn construct_at_15(
    mut location: *mut Vec<libc::c_char>,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<libc::c_char>,
) -> *mut Vec<libc::c_char> {
    let args_1 = args_1.as_ptr() as *mut i32;
    let args_2 = args_2.as_ptr() as *mut libc::c_char;
    {
        return {
            let __p: *mut Vec<libc::c_char> =
                (raw_address_21(LvalueRef::bind(&mut (*location)))).cast();
            (__p).write(
                vec![*args_2; ((*args_1) as usize) as usize]
                    .iter()
                    .cloned()
                    .chain(std::iter::once(0))
                    .collect::<Vec<_>>(),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_ranges_views__Elements_1_;
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_ranges_views__Elements_0_;
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
impl MoveAssignable for std_unique_ptr_Agg__std_default_delete_Agg__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_Agg__std_default_delete_Agg__::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
    std::cell::LazyCell::force(&*&raw const begin_1);
    std::cell::LazyCell::force(&*&raw const end_2);
    std::cell::LazyCell::force(&*&raw const advance_3);
    std::cell::LazyCell::force(&*&raw const next_4);
    std::cell::LazyCell::force(&*&raw const copy_5);
    std::cell::LazyCell::force(&*&raw const copy_n_6);
    std::cell::LazyCell::force(&*&raw const fill_n_7);
    std::cell::LazyCell::force(&*&raw const destroy_11);
    std::cell::LazyCell::force(&*&raw const uninitialized_default_construct_12);
    std::cell::LazyCell::force(&*&raw const uninitialized_copy_13);
    std::cell::LazyCell::force(&*&raw const uninitialized_fill_n_14);
    std::cell::LazyCell::force(&*&raw const construct_at_16);
    std::cell::LazyCell::force(&*&raw const destroy_at_10);
    std::cell::LazyCell::force(&*&raw const destroy_n_17);
    std::cell::LazyCell::force(&*&raw const elements_18);
    std::cell::LazyCell::force(&*&raw const elements_19);
}
