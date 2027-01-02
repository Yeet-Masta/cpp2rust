#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____
{
    container_: *mut CxxVector<Vec<libc::c_char>>,
}
impl std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ { pub unsafe fn constructor_1(this: *mut Self, container: LvalueRef<CxxVector<Vec<libc::c_char>> >, ) { let container =  container.as_ptr() as *mut CxxVector<Vec<libc::c_char>>  ; (&raw mut (*this).container_).write(  container   ); } pub unsafe fn operator_assign_3 ( this: LvalueRef<Self> , value: RvalueRef<Vec<libc::c_char> >, ) -> LvalueRef<std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ > { let this =  this.as_ptr() as *mut std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____  ; let value =  value.as_ptr() as *mut Vec<libc::c_char>  ; CxxVector::push_back((( * this ) . container_ ).bind_lvalue(), (value ).bind_rvalue()) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_deref ( this: LvalueRef<Self> , ) -> LvalueRef<std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ > { let this =  this.as_ptr() as *mut std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____  ; return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_inc_5 ( this: LvalueRef<Self> , ) -> LvalueRef<std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ > { let this =  this.as_ptr() as *mut std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____  ; return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ { type DifferenceType = () ; type ValueType = () ; type Pointer = () ; type Reference = () ; type IteratorCategory = OutputIteratorTag ; }pub unsafe fn back_inserter_0 ( container: LvalueRef<CxxVector<Vec<libc::c_char>> >, ) -> std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____{
    let container = container.as_ptr() as *mut CxxVector<Vec<libc::c_char>>;
    return {
        let mut __v: std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____  = ZeroInitialization::zero_init();
        std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____::constructor_1(&raw mut __v, LvalueRef::bind(container )) ;
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_const_char_ptr_ {
    base_: *const libc::c_char,
}
impl std_reverse_iterator_const_char_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char_ptr_ {
    type DifferenceType = isize;
    type ValueType = libc::c_char;
    type Pointer = *const libc::c_char;
    type Reference = LvalueRef<Const<libc::c_char>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, i32) ; type Pointer = *mut (Vec<libc::c_char>, i32) ; type Reference = LvalueRef<(Vec<libc::c_char>, i32) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, i32) ; type Pointer = *const (Vec<libc::c_char>, i32) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, i32) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_void_ {
    __empty: EmptyObject,
}
impl std_less_void_ {
    pub unsafe fn operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<libc::c_char>>>,
        b: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_less_void_;
        let a = a.as_ptr() as *const Vec<libc::c_char>;
        let b = b.as_ptr() as *const Vec<libc::c_char>;
        return (*a).compare_chars((*b).chars()).is_lt();
    }
    pub unsafe fn operator_call_1_const_class_std_basic_string_view_char__ref_const_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
        b: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_less_void_;
        let a = a.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        let b = b.as_ptr() as *const Vec<libc::c_char>;
        return {
            let _a: std_basic_string_view_char__std_char_traits_char__ = *a;
            operator_lt_1(_a, basic_string_convert_2(LvalueRef::bind(b)))
        };
    }
    pub unsafe fn operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_view_char__ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<libc::c_char>>>,
        b: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_less_void_;
        let a = a.as_ptr() as *const Vec<libc::c_char>;
        let b = b.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return {
            let _a: std_basic_string_view_char__std_char_traits_char__ =
                basic_string_convert_2(LvalueRef::bind(a));
            operator_lt_3(_a, *b)
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_type_info {
    name_: *const libc::c_char,
}
impl std_type_info {
    pub unsafe fn constructor_1(this: *mut Self, mut name: *const libc::c_char) {
        (&raw mut (*this).name_).write(name);
    }
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_type_info;
        return (*this).name_;
    }
    pub unsafe fn before(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        return (std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) < (0);
    }
    pub unsafe fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_type_info;
        let mut hash: usize = 14695981039346656037_u64 as usize;
        {
            let mut c: *const libc::c_char = (*this).name_;
            'loop_: while ((*c) as i32) != (0) {
                'for_body: {
                    hash = (((hash) ^ (((*c) as u8) as usize)) as u64)
                        .wrapping_mul(1099511628211_u64 as u64) as usize;
                }
                c.prefix_inc();
            }
        }
        return hash;
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        return (std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) == (0);
    }
    pub unsafe fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        return (std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) != (0);
    }
    unsafe fn __compare(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> i32 {
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        let mut a: *const libc::c_char = (*this).name_;
        let mut b: *const libc::c_char = (*other).name_;
        'loop_: while (((*a) as i32) != (0)) && (((*a) as i32) == ((*b) as i32)) {
            a.prefix_inc();
            b.prefix_inc();
        }
        return (((*a) as u8) as i32) - (((*b) as u8) as i32);
    }
}
impl std_function_unsigned_long__const_char_ptr__ {
    pub unsafe fn constructor_5_1(
        this: *mut Self,
        f: RvalueRef<FnPtr<fn(LvalueRef<Const<Vec<libc::c_char>>>) -> usize>>,
    ) {
        let f = f.as_ptr() as *mut FnPtr<fn(LvalueRef<Const<Vec<libc::c_char>>>) -> usize>;
        (&raw mut (*this).callable_).write(std_function_unsigned_long__const_char_ptr__::make_17_class__lambda_at_converting_comparators_cpp_61_43_ ( RvalueRef ::bind ( f ) , ) );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_function_unsigned_long__const_char_ptr__ {
    callable_: *mut std___cpp2rust_callable_base_unsigned_long__const_char_ptr_,
}
impl std_function_unsigned_long__const_char_ptr__ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        mut args: *const libc::c_char,
    ) -> u64 {
        let this = this.as_ptr() as *const std_function_unsigned_long__const_char_ptr__;
        if ((*this).callable_).is_null() {
            std::process::abort();
        }
        return std___cpp2rust_callable_base_unsigned_long__const_char_ptr_::call_virtual(
            LvalueRef::bind(&raw mut (*(*this).callable_)),
            args,
        );
    }
    unsafe fn make_17_class__lambda_at_converting_comparators_cpp_61_43_(
        f: RvalueRef<FnPtr<fn(LvalueRef<Const<Vec<libc::c_char>>>) -> usize>>,
    ) -> *mut std___cpp2rust_callable_base_unsigned_long__const_char_ptr_ {
        let f = f.as_ptr() as *mut FnPtr<fn(LvalueRef<Const<Vec<libc::c_char>>>) -> usize>;
        {}
        return base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_ >::zero_init()));
                std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_::constructor_2(__p, RvalueRef::bind(f )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_unsigned_long__const_char_ptr_;
    }
}
impl Destructible for std_function_unsigned_long__const_char_ptr__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_function_unsigned_long__const_char_ptr__;
        {
            let __p = (*this).callable_;
            if !__p.is_null() {
                let __p = __p as *mut std___cpp2rust_callable_base_unsigned_long__const_char_ptr_;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
impl std_function_bool__std_basic_string_char___std_basic_string_char___ {
    pub unsafe fn constructor_5_1(this: *mut Self, f: RvalueRef<Less_4>) {
        let f = f.as_ptr() as *mut Less_4;
        (&raw mut (*this).callable_).write(std_function_bool__std_basic_string_char___std_basic_string_char___::make_17_struct_Less ( RvalueRef ::bind ( f ) , ) );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_function_bool__std_basic_string_char___std_basic_string_char___ {
    callable_:
        *mut std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__,
}
impl std_function_bool__std_basic_string_char___std_basic_string_char___ {
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: LvalueRef<
            Const<std_function_bool__std_basic_string_char___std_basic_string_char___>,
        >,
    ) {
        let other = other.as_ptr()
            as *const std_function_bool__std_basic_string_char___std_basic_string_char___;
        (&raw mut (*this).callable_).write(std::ptr::null_mut());
        if !(((*other).callable_).is_null()) {
            ( * this ) . callable_ = std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__::clone_virtual ( LvalueRef::bind(&raw const ( * ( ( * other ) . callable_ ) .cast_const() ) ) , ) ;
        }
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        other: RvalueRef<std_function_bool__std_basic_string_char___std_basic_string_char___>,
    ) {
        let other = other.as_ptr()
            as *mut std_function_bool__std_basic_string_char___std_basic_string_char___;
        (&raw mut (*this).callable_).write((*other).callable_);
        (*other).callable_ = std::ptr::null_mut();
    }
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        args_0: ParameterObject<Vec<libc::c_char>>,
        args_1: ParameterObject<Vec<libc::c_char>>,
    ) -> bool {
        let args_0 = args_0.as_ptr() as *mut Vec<libc::c_char>;
        let args_1 = args_1.as_ptr() as *mut Vec<libc::c_char>;
        let this = this.as_ptr()
            as *const std_function_bool__std_basic_string_char___std_basic_string_char___;
        if ((*this).callable_).is_null() {
            std::process::abort();
        }
        return {
            let _args_0: *mut Vec<libc::c_char> = args_0;
            let _args_1: *mut Vec<libc::c_char> = args_1;
            std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__::call_virtual ( LvalueRef::bind(&raw mut ( * ( * this ) . callable_ ) ) , RvalueRef ::bind ( _args_0 ) , RvalueRef ::bind ( _args_1 ) , )
        };
    }
    unsafe fn make_17_struct_Less(
        f: RvalueRef<Less_4>,
    ) -> *mut std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__
    {
        let f = f.as_ptr() as *mut Less_4;
        {}
        return  base_ptr!({ let __p: *mut std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__  = Box::leak(Box::new(<std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__ >::zero_init())); std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__::constructor_2(__p, RvalueRef::bind(f )) ;
__p } , __base) as *mut std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__   ;
    }
}
impl Destructible for std_function_bool__std_basic_string_char___std_basic_string_char___ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_function_bool__std_basic_string_char___std_basic_string_char___;
        {
            let __p = (*this).callable_;
            if !__p.is_null() {
                let __p =  __p as *mut std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__  ;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_callable_base_unsigned_long__const_char_ptr_ {
    pub __vptr: VPtr<std___cpp2rust_callable_base_unsigned_long__const_char_ptr__VTable>,
}
pub struct std___cpp2rust_callable_base_unsigned_long__const_char_ptr__VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(
        *mut std___cpp2rust_callable_base_unsigned_long__const_char_ptr_,
        ::std::any::TypeId,
    ) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_callable_base_unsigned_long__const_char_ptr_),
    pub __destroy: unsafe fn(*mut std___cpp2rust_callable_base_unsigned_long__const_char_ptr_),
    pub call: unsafe fn(
        LvalueRef<std___cpp2rust_callable_base_unsigned_long__const_char_ptr_>,
        *const libc::c_char,
    ) -> u64,
    pub clone: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_unsigned_long__const_char_ptr_>>,
    ) -> *mut std___cpp2rust_callable_base_unsigned_long__const_char_ptr_,
    pub type_: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_unsigned_long__const_char_ptr_>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_unsigned_long__const_char_ptr_ {
    const __VTABLE_0: std___cpp2rust_callable_base_unsigned_long__const_char_ptr__VTable =
        std___cpp2rust_callable_base_unsigned_long__const_char_ptr__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_unsigned_long__const_char_ptr_>(
                c"St24__cpp2rust_callable_baseImJPKcEE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |_| pure_virtual_call(),
            __destroy: |_| pure_virtual_call(),
            call: |__this, __a0| pure_virtual_call(),
            clone: |__this| pure_virtual_call(),
            type_: |__this| pure_virtual_call(),
        };
    pub unsafe fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_base_unsigned_long__const_char_ptr_>,
        __a0: *const libc::c_char,
    ) -> u64 {
        let __f = (*(this.as_ptr()
            as *mut std___cpp2rust_callable_base_unsigned_long__const_char_ptr_))
            .__vptr
            .get()
            .call;
        __f(this, __a0)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_unsigned_long__const_char_ptr_>>,
    ) -> *mut std___cpp2rust_callable_base_unsigned_long__const_char_ptr_ {
        let __f = (*(this.as_ptr()
            as *const std___cpp2rust_callable_base_unsigned_long__const_char_ptr_))
            .__vptr
            .get()
            .clone;
        __f(this)
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_unsigned_long__const_char_ptr_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = (*(this.as_ptr()
            as *const std___cpp2rust_callable_base_unsigned_long__const_char_ptr_))
            .__vptr
            .get()
            .type_;
        __f(this)
    }
}
impl std___cpp2rust_callable_base_unsigned_long__const_char_ptr_ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_callable_base_unsigned_long__const_char_ptr_,
    ) {
        let __p = __p as *mut std___cpp2rust_callable_base_unsigned_long__const_char_ptr_;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_unsigned_long__const_char_ptr_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable_base_unsigned_long__const_char_ptr_>,
    ) {
        let __p = this.as_ptr() as *mut std___cpp2rust_callable_base_unsigned_long__const_char_ptr_;
        let __p = __p as *mut std___cpp2rust_callable_base_unsigned_long__const_char_ptr_;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_unsigned_long__const_char_ptr_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_unsigned_long__const_char_ptr_>>,
    ) {
        let _a0 =
            _a0.as_ptr() as *const std___cpp2rust_callable_base_unsigned_long__const_char_ptr_;
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_unsigned_long__const_char_ptr_::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_unsigned_long__const_char_ptr_::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_callable_base_unsigned_long__const_char_ptr_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =
            this.as_ptr() as *mut std___cpp2rust_callable_base_unsigned_long__const_char_ptr_;
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_unsigned_long__const_char_ptr_::__VTABLE_0,
        ));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__ {
    pub __vptr: VPtr<
        std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char___VTable,
    >,
}
pub struct std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char___VTable { pub __type: TypeInfo, pub __cast: unsafe fn(*mut std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__ , ::std::any::TypeId) -> *mut (), pub __delete: unsafe fn(*mut std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__ ), pub __destroy: unsafe fn(*mut std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__ ), pub call: unsafe fn(LvalueRef<std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__>, RvalueRef<Vec<libc::c_char> >,RvalueRef<Vec<libc::c_char> >)  -> bool , pub clone: unsafe fn(LvalueRef<Const<std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__>>, )  -> *mut std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__ , pub type_: unsafe fn(LvalueRef<Const<std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__>>, )  -> LvalueRef<Const<std_type_info >>, }
impl std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__ {
    const __VTABLE_0: std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char___VTable = std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char___VTable {__type: TypeInfo::of::<std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__>(c"St24__cpp2rust_callable_baseIbJNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEES5_EE"),__cast: |__this, __type| unsafe { let __p = __this; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); } ::core::ptr::null_mut() },__delete: |_| pure_virtual_call(),__destroy: |_| pure_virtual_call(),call: |__this, __a0,__a1,| pure_virtual_call(),clone: |__this, | pure_virtual_call(),type_: |__this, | pure_virtual_call(),};
    pub unsafe fn call_virtual(
        this: LvalueRef<
            std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__,
        >,
        __a0: RvalueRef<Vec<libc::c_char>>,
        __a1: RvalueRef<Vec<libc::c_char>>,
    ) -> bool {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__ )).__vptr.get().call;
        __f(this, __a0, __a1)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<
            Const<
                std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__,
            >,
        >,
    ) -> *mut std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__
    {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__ )).__vptr.get().clone;
        __f(this)
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<
            Const<
                std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__,
            >,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__ )).__vptr.get().type_;
        __f(this)
    }
}
impl std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__,
    ) {
        let __p =  __p as *mut std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__  ;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__,
        >,
    ) {
        let __p =  this.as_ptr() as *mut std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__  ;
        let __p =  __p as *mut std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__  ;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<
            Const<
                std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__,
            >,
        >,
    ) {
        let _a0 =  _a0.as_ptr() as *const std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__  ;
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__::__VTABLE_0));
    }
}
impl Destructible
    for std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__  ;
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_
{
    pub __base: std___cpp2rust_callable_base_unsigned_long__const_char_ptr_,
    f_: FnPtr<fn(LvalueRef<Const<Vec<libc::c_char>>>) -> usize>,
}
impl std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_ { const __VTABLE_0: std___cpp2rust_callable_base_unsigned_long__const_char_ptr__VTable = std___cpp2rust_callable_base_unsigned_long__const_char_ptr__VTable {__type: TypeInfo::of::<std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_>(c"St19__cpp2rust_callableIZ4mainE3$_0mJPKcEE"),__cast: |__this, __type| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_, __base) as *mut std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_  ; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_>() { return __p.cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_, __base) as *mut std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_, __base) as *mut std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, __a0,| unsafe { std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_::call(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___cpp2rust_callable_base_unsigned_long__const_char_ptr_  , std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_, __base) as *mut std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_  ), __a0,) },clone: |__this, | unsafe { std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_::clone(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___cpp2rust_callable_base_unsigned_long__const_char_ptr_  , std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_, __base) as *const std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_  ), ) },type_: |__this, | unsafe { std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_::type_(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___cpp2rust_callable_base_unsigned_long__const_char_ptr_  , std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_, __base) as *const std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_  ), ) },}; pub unsafe fn call_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_>, __a0: *const libc::c_char ,)  -> u64 { std___cpp2rust_callable_base_unsigned_long__const_char_ptr_::call_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_  , __base) as *mut std___cpp2rust_callable_base_unsigned_long__const_char_ptr_  ), __a0,) } pub unsafe fn clone_virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_>>, )  -> *mut std___cpp2rust_callable_base_unsigned_long__const_char_ptr_ { std___cpp2rust_callable_base_unsigned_long__const_char_ptr_::clone_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *const std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_  , __base) as *const std___cpp2rust_callable_base_unsigned_long__const_char_ptr_  ), ) } pub unsafe fn type__virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_>>, )  -> LvalueRef<Const<std_type_info >> { std___cpp2rust_callable_base_unsigned_long__const_char_ptr_::type__virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *const std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_  , __base) as *const std___cpp2rust_callable_base_unsigned_long__const_char_ptr_  ), ) } }
impl std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_ { unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_ ) { let __p =  base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_unsigned_long__const_char_ptr_  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_ { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_>) { let __p =  this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_  ; let __p =  base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_unsigned_long__const_char_ptr_  ; let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_ { pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,) -> usize > >>, ) { let f =  f.as_ptr() as *const FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,) -> usize >  ; std___cpp2rust_callable_base_unsigned_long__const_char_ptr_::constructor_1(&raw mut (*this).__base) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_::__VTABLE_0)); (&raw mut (*this).f_).write(( * f ) .copy_from() ); } pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,) -> usize > >, ) { let f =  f.as_ptr() as *mut FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,) -> usize >  ; std___cpp2rust_callable_base_unsigned_long__const_char_ptr_::constructor_1(&raw mut (*this).__base) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_::__VTABLE_0)); (&raw mut (*this).f_).write(( * f ) .move_from() ); } pub unsafe fn call ( this: LvalueRef<Self> , mut args : *const libc::c_char , ) -> u64 { let this =  this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_  ; { return   { temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());  { temporary!(__tmp_0 = { let mut __tmp_1 = { args  }; std::slice::from_raw_parts( __tmp_1  , (0..).take_while(|&i| *(__tmp_1 ).add(i) != 0).count() + 1).to_vec() } ); ( * this ) . f_ .call ( LvalueRef ::bind ( & mut __tmp_0 ) , ) }   } as u64   ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn clone ( this: LvalueRef<Const<Self>> , ) -> *mut std___cpp2rust_callable_base_unsigned_long__const_char_ptr_ { let this =  this.as_ptr() as *const std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_  ; return  base_ptr!({ let __p: *mut std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_ >::zero_init())); std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_::constructor_1(__p, LvalueRef::bind(& ( * this ) . f_ )) ;
__p } , __base) as *mut std___cpp2rust_callable_base_unsigned_long__const_char_ptr_   ;
} pub unsafe fn type_ ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_type_info >> { let this =  this.as_ptr() as *const std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_  ; return LvalueRef ::bind (  (type_info_of_5 ( c"Z4mainE3$_0" .as_ptr() , ) ).as_ptr() as *const std_type_info   ) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_ >>, ) { let _a0 =  _a0.as_ptr() as *const std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_  ; std___cpp2rust_callable_base_unsigned_long__const_char_ptr_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ .copy_from() ); } pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_  ; std___cpp2rust_callable_base_unsigned_long__const_char_ptr_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ .move_from() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__ {
    pub __base: std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__,
    f_: Less_4,
}
impl std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__ {
    const __VTABLE_0: std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char___VTable = std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char___VTable {__type: TypeInfo::of::<std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__>(c"St19__cpp2rust_callableIZ4mainE4LessbJNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEES6_EE"),__cast: |__this, __type| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__, __base) as *mut std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__  ; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__>() { return __p.cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__, __base) as *mut std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__, __base) as *mut std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, __a0,__a1,| unsafe { std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__::call(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__  , std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__, __base) as *mut std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__  ), __a0,__a1,) },clone: |__this, | unsafe { std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__::clone(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__  , std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__, __base) as *const std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__  ), ) },type_: |__this, | unsafe { std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__::type_(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__  , std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__, __base) as *const std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__  ), ) },};
    pub unsafe fn call_virtual(
        this: LvalueRef<
            std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__,
        >,
        __a0: RvalueRef<Vec<libc::c_char>>,
        __a1: RvalueRef<Vec<libc::c_char>>,
    ) -> bool {
        std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__::call_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__  , __base) as *mut std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__  ), __a0,__a1,)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<
            Const<
                std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__,
            >,
        >,
    ) -> *mut std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__
    {
        std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__::clone_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *const std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__  , __base) as *const std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__  ), )
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<
            Const<
                std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__,
            >,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__::type__virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *const std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__  , __base) as *const std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__  ), )
    }
}
impl std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__,
    ) {
        let __p =  base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__  ;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__,
        >,
    ) {
        let __p =  this.as_ptr() as *mut std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__  ;
        let __p =  base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__  ;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__ {
    pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<Less_4>>) {
        let f = f.as_ptr() as *const Less_4;
        std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__::constructor_1(&raw mut (*this).__base) ;
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__::__VTABLE_0));
        (&raw mut (*this).f_).write(*f);
    }
    pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<Less_4>) {
        let f = f.as_ptr() as *mut Less_4;
        std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__::constructor_1(&raw mut (*this).__base) ;
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__::__VTABLE_0));
        (&raw mut (*this).f_).write(*f);
    }
    pub unsafe fn call(
        this: LvalueRef<Self>,
        args_0: RvalueRef<Vec<libc::c_char>>,
        args_1: RvalueRef<Vec<libc::c_char>>,
    ) -> bool {
        let this =  this.as_ptr() as *mut std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__  ;
        let args_0 = args_0.as_ptr() as *mut Vec<libc::c_char>;
        let args_1 = args_1.as_ptr() as *mut Vec<libc::c_char>;
        {
            return {
                let _a: *const Vec<libc::c_char> = args_0;
                let _b: *const Vec<libc::c_char> = args_1;
                Less_4::operator_call(
                    LvalueRef::bind(&raw const (*this).f_),
                    LvalueRef::bind(_a),
                    LvalueRef::bind(_b),
                )
            };
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn clone(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__
    {
        let this =  this.as_ptr() as *const std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__  ;
        return  base_ptr!({ let __p: *mut std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__  = Box::leak(Box::new(<std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__ >::zero_init())); std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__::constructor_1(__p, LvalueRef::bind(& ( * this ) . f_ )) ;
__p } , __base) as *mut std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__   ;
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this =  this.as_ptr() as *const std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__  ;
        return LvalueRef::bind(
            (type_info_of_5(c"Z4mainE4Less".as_ptr())).as_ptr() as *const std_type_info
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<
            Const<
                std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__,
            >,
        >,
    ) {
        let _a0 =  _a0.as_ptr() as *const std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__  ;
        std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_);
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<
            std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__,
        >,
    ) {
        let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__  ;
        std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_mapped {
    __empty: EmptyObject,
}
pub unsafe fn __cpp2rust_new_node_6(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
    args: LvalueRef<Const<(Vec<libc::c_char>, i32)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
    let args = args.as_ptr() as *const (Vec<libc::c_char>, i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__::constructor_1_1(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_7(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
    args: RvalueRef<(Vec<libc::c_char>, i32)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
    let args = args.as_ptr() as *mut (Vec<libc::c_char>, i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__::constructor_1_2(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_8(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_copied_9(
    __return: *mut CxxAllocator<(Vec<libc::c_char>, i32)>,
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_10(
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
    let b = b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_11(
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
    let b = b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_12(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, i32)>>,
    other: LvalueRef<CxxAllocator<(Vec<libc::c_char>, i32)>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, i32)>;
    let other = other.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, i32)>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_13(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, i32)>>,
    other: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, i32)>;
    let other = other.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char___int_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_map_std_basic_string_char___int_ {
    pub unsafe fn key(
        value: LvalueRef<Const<(Vec<libc::c_char>, i32)>>,
    ) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let value = value.as_ptr() as *const (Vec<libc::c_char>, i32);
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__,
    pub __allocator_: *mut CxxAllocator<(Vec<libc::c_char>, i32)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___  ; let mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(Vec<libc::c_char>, i32)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__  = ( * this ) . __node_ ; __cpp2rust_delete_8 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_link {
    pub parent: *mut std___cpp2rust_tree_link,
    pub left: *mut std___cpp2rust_tree_link,
    pub right: *mut std___cpp2rust_tree_link,
    pub red: bool,
}
impl std___cpp2rust_tree_link {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tree_link {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_link {
                parent: std::ptr::null_mut(),
                left: std::ptr::null_mut(),
                right: std::ptr::null_mut(),
                red: true,
            }
        }
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        args: LvalueRef<Const<(Vec<libc::c_char>, i32)>>,
    ) {
        let args = args.as_ptr() as *const (Vec<libc::c_char>, i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(&raw mut (*this).value, ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: RvalueRef<(Vec<libc::c_char>, i32)>) {
        let args = args.as_ptr() as *mut (Vec<libc::c_char>, i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        move_keyed_pair(&raw mut (*this).value, (args).bind_rvalue());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (Vec<libc::c_char>, i32),
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__;
        (&raw mut (*this).__base).write((*_a0).__base);
        move_keyed_pair(&raw mut (*this).value, (&mut (*_a0).value).bind_rvalue());
    }
}
pub unsafe fn __cpp2rust_tree_next_15(
    mut link: *mut std___cpp2rust_tree_link,
) -> *mut std___cpp2rust_tree_link {
    if !(((*link).right).is_null()) {
        link = (*link).right;
        'loop_: while !(((*link).left).is_null()) {
            link = (*link).left;
        }
        return link;
    }
    let mut parent: *mut std___cpp2rust_tree_link = (*link).parent;
    'loop_: while (link) == ((*parent).right) {
        link = parent;
        parent = (*parent).parent;
    }
    return if ((*link).right) != (parent) {
        parent
    } else {
        link
    };
}
pub unsafe fn __cpp2rust_tree_previous_16(
    mut link: *mut std___cpp2rust_tree_link,
) -> *mut std___cpp2rust_tree_link {
    if ((*link).red) && ((((*link).parent).is_null()) || (((*(*link).parent).parent) == (link))) {
        return (*link).right;
    }
    if !(((*link).left).is_null()) {
        link = (*link).left;
        'loop_: while !(((*link).right).is_null()) {
            link = (*link).right;
        }
        return link;
    }
    let mut parent: *mut std___cpp2rust_tree_link = (*link).parent;
    'loop_: while (link) == ((*parent).left) {
        link = parent;
        parent = (*parent).parent;
    }
    return parent;
}
pub unsafe fn __cpp2rust_tree_replace_17(
    mut header: *mut std___cpp2rust_tree_link,
    mut from: *mut std___cpp2rust_tree_link,
    mut to: *mut std___cpp2rust_tree_link,
) {
    let mut parent: *mut std___cpp2rust_tree_link = (*from).parent;
    if (parent) == (header) {
        (*header).parent = to;
    } else if (from) == ((*parent).left) {
        (*parent).left = to;
    } else {
        (*parent).right = to;
    }
    if !((to).is_null()) {
        (*to).parent = parent;
    }
}
pub unsafe fn __cpp2rust_tree_rotate_left_18(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_17(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_19(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_17(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_20(
    mut header: *mut std___cpp2rust_tree_link,
    mut parent: *mut std___cpp2rust_tree_link,
    mut left: bool,
    mut link: *mut std___cpp2rust_tree_link,
) {
    (*link).parent = parent;
    (*link).left = std::ptr::null_mut();
    (*link).right = std::ptr::null_mut();
    (*link).red = true;
    if (parent) == (header) {
        (*header).parent = link;
        (*header).left = link;
        (*header).right = link;
    } else if left {
        (*parent).left = link;
        if (parent) == ((*header).left) {
            (*header).left = link;
        }
    } else {
        (*parent).right = link;
        if (parent) == ((*header).right) {
            (*header).right = link;
        }
    }
    'loop_: while ((link) != ((*header).parent)) && ((*(*link).parent).red) {
        parent = (*link).parent;
        let mut grandparent: *mut std___cpp2rust_tree_link = (*parent).parent;
        let mut parent_left: bool = (parent) == ((*grandparent).left);
        let mut uncle: *mut std___cpp2rust_tree_link = if parent_left {
            (*grandparent).right
        } else {
            (*grandparent).left
        };
        if (!((uncle).is_null())) && ((*uncle).red) {
            (*parent).red = false;
            (*uncle).red = false;
            (*grandparent).red = true;
            link = grandparent;
            continue 'loop_;
        }
        if parent_left {
            if (link) == ((*parent).right) {
                __cpp2rust_tree_rotate_left_18(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_19(header, grandparent);
        } else {
            if (link) == ((*parent).left) {
                __cpp2rust_tree_rotate_right_19(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_18(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(Vec<libc::c_char>, i32)> {
        let this =  this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_  ;
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__,
                __base
            )
                as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>
    {
        let this =  this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_  ;
        (*this).__link_ = __cpp2rust_tree_next_15((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ {
        let this =  this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_  ;
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ =   * this   ;
        (*this).__link_ = __cpp2rust_tree_next_15((*this).__link_);
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type DifferenceType = isize;
    type ValueType = (Vec<libc::c_char>, i32);
    type Pointer = *mut (Vec<libc::c_char>, i32);
    type Reference = LvalueRef<(Vec<libc::c_char>, i32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<
            Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>,
        >,
    ) {
        let other =  other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_  ;
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ {}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_
{
    type DifferenceType = isize;
    type ValueType = (Vec<libc::c_char>, i32);
    type Pointer = *const (Vec<libc::c_char>, i32);
    type Reference = LvalueRef<Const<(Vec<libc::c_char>, i32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_ne_21(
    a: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>,
    >,
) -> bool {
    let a = a.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_;
    let b = b.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_;
    return ((*a).__link_) != ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_void_,
    allocator_: CxxAllocator<(Vec<libc::c_char>, i32)>,
}
impl std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ { pub unsafe fn constructor_7(this: *mut Self, values: ParameterObject<CxxInitializerList<(Vec<libc::c_char>, i32)> >, ) { let values =  values.as_ptr() as *mut CxxInitializerList<(Vec<libc::c_char>, i32)>  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_void_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(this ) , ) ;
  { let _first: *const (Vec<libc::c_char>, i32)  = (  * values   ).begin() ; let _last: *const (Vec<libc::c_char>, i32)  = (  * values   ).end() ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::insert_43_const_struct_std_pair_const_class_std_basic_string_char___int__ptr_0 ( LvalueRef::bind(this ) , _first , _last , ) }   ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_9 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_  ; (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ =  Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn insert_37 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_, bool) , value: LvalueRef<Const<(Vec<libc::c_char>, i32) >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let value =  value.as_ptr() as *const (Vec<libc::c_char>, i32)  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ( std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , )  ,  false  ) ) ;
return ;
;
} __return .write ( (   { let __object = this ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__  = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__new_77_const_struct_std_pair_const_class_std_basic_string_char___int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( value ) , ) ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn insert_40 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ , value: LvalueRef<Const<(Vec<libc::c_char>, i32) >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let value =  value.as_ptr() as *const (Vec<libc::c_char>, i32)  ; { return { temporary!(__tmp_2: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_2, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::insert_37 ( LvalueRef::bind(this ) , &raw mut __tmp_2 , LvalueRef ::bind ( value ) , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__lower_bound_81_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ , ) { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_  ; __cpp2rust_delete_8 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_  ; if   { let _a: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_10 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_3: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_  = & position ; temporary!(__tmp_3 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_21 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_3 ) , ) }   } { 'for_body: { { temporary!(__tmp_4: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = ZeroInitialization::zero_init());  { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_4 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__  = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__new_77_struct_std_pair_const_class_std_basic_string_char___int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, i32) ) ) ) , ) ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__insert_hint ( LvalueRef::bind(__object) , _hint , _node , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<Vec<libc::c_char> >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ ) ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if   ( parent ) == ( ( * ( * this ) . header_ ) . left )   { return parent ;
} previous = __cpp2rust_tree_previous_16 ( parent , ) ;
} return if std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let mut left : bool = (   ( parent ) == ( ( * this ) . header_ )   ) || ( std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ) ;
;
;
__cpp2rust_tree_insert_20 ( ( * this ) . header_ , parent , left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
;
;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( position  ,  false  ) ) ;
return ;
;
} __return .write ( ( std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__attach ( LvalueRef::bind(this ) , parent , node , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_  ; { return { temporary!(__tmp_5: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_5, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_5 , node , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_  ; ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_  ; 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__   , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link =  base_ptr!(std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__new_77_const_struct_std_pair_const_class_std_basic_string_char___int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link   ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_  ; if   ( ( * other ) . size_ ) == ( 0_usize )   { ;
return ;
;
} ( * ( * this ) . header_ ) . parent =   { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) }   ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} pub unsafe fn insert_43_const_struct_std_pair_const_class_std_basic_string_char___int__ptr_0 ( this: LvalueRef<Self> , mut first : *const (Vec<libc::c_char>, i32) , mut last : *const (Vec<libc::c_char>, i32) , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_  ; 'loop_: while   ( first ) != ( last )   { { { temporary!(__tmp_6: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = ZeroInitialization::zero_init());  { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_6 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::insert_40 ( LvalueRef::bind(__object) , _hint , LvalueRef ::bind ( & ( * first ) ) , ) }   } ;
} first .prefix_inc() ;
} } pub unsafe fn count_68_class_std_basic_string_view_char__struct_std_less_void__struct_std___is_transparent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let key =  key.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__  ; return std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__count_84_class_std_basic_string_view_char_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
} unsafe fn __new_77_const_struct_std_pair_const_class_std_basic_string_char___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Vec<libc::c_char>, i32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let args =  args.as_ptr() as *const (Vec<libc::c_char>, i32)  ; return __cpp2rust_new_node_6 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_class_std_basic_string_char___int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Vec<libc::c_char>, i32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let args =  args.as_ptr() as *mut (Vec<libc::c_char>, i32)  ; return __cpp2rust_new_node_7 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_81_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __lower_bound_81_class_std_basic_string_view_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let key =  key.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_view_char__ref ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __upper_bound_82_class_std_basic_string_view_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let key =  key.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if std_less_void_ :: operator_call_1_const_class_std_basic_string_view_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __count_84_class_std_basic_string_view_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let key =  key.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__  ; let mut last : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__upper_bound_82_class_std_basic_string_view_char_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
let mut count : usize = 0_usize ;
;
;
{ let mut link : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__lower_bound_81_class_std_basic_string_view_char_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
'loop_: while   ( link ) != ( last )   { 'for_body: { count .prefix_inc() ;
} link = __cpp2rust_tree_next_15 ( link , ) ;
} } return count ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::clear ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
  { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, i32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_13 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_11 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, i32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(Vec<libc::c_char>, i32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_12 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} _ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_std_basic_string_char___int__std_less_void___value_compare {
    compare_: std_less_void_,
}
impl std_map_std_basic_string_char___int__std_less_void___value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_std_basic_string_char___int__std_less_void___std_allocator_std_pair_const_std_basic_string_char___int___ { pub __base : std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ , }
impl std_map_std_basic_string_char___int__std_less_void___std_allocator_std_pair_const_std_basic_string_char___int___ { pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_std_basic_string_char___int__std_less_void___std_allocator_std_pair_const_std_basic_string_char___int___ >>, ) { let _a0 =  _a0.as_ptr() as *const std_map_std_basic_string_char___int__std_less_void___std_allocator_std_pair_const_std_basic_string_char___int___  ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_std_basic_string_char___int__std_less_void___std_allocator_std_pair_const_std_basic_string_char___int___ >, ) { let _a0 =  _a0.as_ptr() as *mut std_map_std_basic_string_char___int__std_less_void___std_allocator_std_pair_const_std_basic_string_char___int___  ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_11(this: *mut Self, __a0: ParameterObject<CxxInitializerList<(Vec<libc::c_char>, i32)> >, ) { let __a0 =  __a0.as_ptr() as *mut CxxInitializerList<(Vec<libc::c_char>, i32)>  ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::constructor_7(&raw mut (*this).__base, ParameterObject::bind(__a0) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_string_view_char__std_char_traits_char__ {
    data_: *const libc::c_char,
    size_: usize,
}
impl std_basic_string_view_char__std_char_traits_char__ {
    pub unsafe fn constructor_3(this: *mut Self, mut chars: *const libc::c_char, mut n: usize) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_).write(n);
    }
    pub unsafe fn constructor_4(this: *mut Self, mut chars: *const libc::c_char) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_)
            .write(std_basic_string_view_char__std_char_traits_char__::__length(chars));
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).size_;
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).data_;
    }
    pub unsafe fn compare_28(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char__std_char_traits_char__,
    ) -> i32 {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).size_)) && ((i) < (other.size_)) {
                'for_body: {
                    if {
                        let _a: *const libc::c_char = &(*(*this).data_.offset((i) as isize));
                        let _b: *const libc::c_char = &(*other.data_.offset((i) as isize));
                        char_traits_lt_23(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    } {
                        return -1_i32;
                    }
                    if {
                        let _a: *const libc::c_char = &(*other.data_.offset((i) as isize));
                        let _b: *const libc::c_char = &(*(*this).data_.offset((i) as isize));
                        char_traits_lt_23(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    } {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if ((*this).size_) < (other.size_) {
            -1_i32
        } else {
            if ((*this).size_) > (other.size_) {
                1
            } else {
                0
            }
        };
    }
    unsafe fn __length(mut chars: *const libc::c_char) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_7: libc::c_char = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_7 = 0 as libc::c_char);
                char_traits_eq_24(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_7),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
}
pub unsafe fn operator_eq_25(
    mut a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    return ((std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
        &raw const a,
    ))) == (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
        &raw const b,
    )))) && ((std_basic_string_view_char__std_char_traits_char__::compare_28(
        LvalueRef::bind(&raw const a),
        b,
    )) == (0));
}
pub unsafe fn operator_lt_26(
    mut a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    return (std_basic_string_view_char__std_char_traits_char__::compare_28(
        LvalueRef::bind(&raw const a),
        b,
    )) < (0);
}
pub unsafe fn operator_lt_1(
    mut a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    return (std_basic_string_view_char__std_char_traits_char__::compare_28(
        LvalueRef::bind(&raw const a),
        b,
    )) < (0);
}
pub unsafe fn operator_lt_3(
    mut a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    return (std_basic_string_view_char__std_char_traits_char__::compare_28(
        LvalueRef::bind(&raw const a),
        b,
    )) < (0);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Meters {
    pub v: f64,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Feet {
    pub v: f64,
}
impl Feet {
    pub unsafe fn to_Meters(this: LvalueRef<Const<Self>>) -> Meters {
        let this = this.as_ptr() as *const Feet;
        return Meters {
            v: (((*this).v) * (0.3_f64)),
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Key {
    pub k: i32,
}
impl Key {
    pub unsafe fn constructor_1(this: *mut Self, mut i: i32) {
        (&raw mut (*this).k).write(i);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(s, CxxVector<Vec<libc::c_char>>, |s| {
        temporary!(__tmp_8: [ Vec<libc::c_char> ; 3] = ZeroInitialization::zero_init());
        Constructor::construct(
            s,
            ((&mut (CxxInitializerList::new(
                temporary!(
                    __tmp_8 = [
                        std::slice::from_raw_parts(
                            c"b".as_ptr(),
                            (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec(),
                        std::slice::from_raw_parts(
                            c"aa".as_ptr(),
                            (0..).take_while(|&i| *(c"aa".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec(),
                        std::slice::from_raw_parts(
                            c"c".as_ptr(),
                            (0..).take_while(|&i| *(c"c".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec(),
                    ]
                ) as *const Vec<libc::c_char>,
                3,
            )))
                .bind_parameter_object(),),
        )
    });
    {
        temporary!(__tmp_9: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_10: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_9 = (s).begin());
            temporary!(__tmp_10 = (s).end());
            sort_27(
                ParameterObject::bind(&mut __tmp_9),
                ParameterObject::bind(&mut __tmp_10),
                FnPtr::<
                    fn(
                        std_basic_string_view_char__std_char_traits_char__,
                        std_basic_string_view_char__std_char_traits_char__,
                    ) -> bool,
                >::new(
                    |mut a: std_basic_string_view_char__std_char_traits_char__,
                     mut b: std_basic_string_view_char__std_char_traits_char__|
                     -> bool {
                        unsafe {
                            return ((std_basic_string_view_char__std_char_traits_char__::size(
                                LvalueRef::bind(&raw const a),
                            ))
                                > (std_basic_string_view_char__std_char_traits_char__::size(
                                    LvalueRef::bind(&raw const b),
                                )))
                                || (((std_basic_string_view_char__std_char_traits_char__::size(
                                    LvalueRef::bind(&raw const a),
                                ))
                                    == (std_basic_string_view_char__std_char_traits_char__::size(
                                        LvalueRef::bind(&raw const b),
                                    ))) && ({
                                    let _a: std_basic_string_view_char__std_char_traits_char__ = a;
                                    operator_lt_26(_a, b)
                                }));
                        }
                    },
                ),
            )
        }
    };
    libc::printf(
        c"%s %s\n".as_ptr() as *const libc::c_char,
        (*(s).element(0_usize)).as_ptr(),
        (*(s).element(1_usize)).as_ptr(),
    );
    object!(c, CxxVector<*const libc::c_char>, |c| {
        Constructor::construct(
            c,
            ((&mut (CxxInitializerList::new(
                &mut ([c"b".as_ptr(), c"aa".as_ptr(), c"c".as_ptr()]) as *const *const libc::c_char,
                3,
            )))
                .bind_parameter_object(),),
        )
    });
    {
        temporary!(__tmp_11: RandomAccessIterator<*const libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_12: RandomAccessIterator<*const libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_11 = (c).begin());
            temporary!(__tmp_12 = (c).end());
            sort_28(
                ParameterObject::bind(&mut __tmp_11),
                ParameterObject::bind(&mut __tmp_12),
                FnPtr::<
                    fn(
                        LvalueRef<Const<Vec<libc::c_char>>>,
                        LvalueRef<Const<Vec<libc::c_char>>>,
                    ) -> bool,
                >::new(
                    |a: LvalueRef<Const<Vec<libc::c_char>>>,
                     b: LvalueRef<Const<Vec<libc::c_char>>>|
                     -> bool {
                        unsafe {
                            let a = a.as_ptr() as *const Vec<libc::c_char>;
                            let b = b.as_ptr() as *const Vec<libc::c_char>;
                            return (*a).compare_chars((*b).chars()).is_lt();
                        }
                    },
                ),
            )
        }
    };
    libc::printf(
        c"%s %s\n".as_ptr() as *const libc::c_char,
        *(c).element(0_usize),
        *(c).element(1_usize),
    );
    object!(f, CxxVector<Feet>, |f| Constructor::construct(
        f,
        ((&mut (CxxInitializerList::new(
            &mut ([Feet { v: 3_f64 }, Feet { v: 1_f64 }, Feet { v: 2_f64 },]) as *const Feet,
            3
        )))
            .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_13: RandomAccessIterator<Feet> = ZeroInitialization::zero_init());
        temporary!(__tmp_14: RandomAccessIterator<Feet> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_13 = (f).begin());
            temporary!(__tmp_14 = (f).end());
            stable_sort_generic_29(
                ParameterObject::bind(&mut __tmp_13),
                ParameterObject::bind(&mut __tmp_14),
                FnPtr::<fn(LvalueRef<Const<Meters>>, LvalueRef<Const<Meters>>) -> bool>::new(
                    |a: LvalueRef<Const<Meters>>, b: LvalueRef<Const<Meters>>| -> bool {
                        unsafe {
                            let a = a.as_ptr() as *const Meters;
                            let b = b.as_ptr() as *const Meters;
                            return ((*a).v) < ((*b).v);
                        }
                    },
                ),
            )
        }
    };
    libc::printf(
        c"%g %g\n".as_ptr() as *const libc::c_char,
        (*(f).element(0_usize)).v,
        (*(f).element(1_usize)).v,
    );
    {
        temporary!(__tmp_15: RandomAccessIterator<Feet> = ZeroInitialization::zero_init());
        temporary!(__tmp_16: RandomAccessIterator<Feet> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_15 = (f).begin());
            temporary!(__tmp_16 = (f).end());
            sort_30(
                ParameterObject::bind(&mut __tmp_15),
                ParameterObject::bind(&mut __tmp_16),
                FnPtr::<fn(Meters, Meters) -> bool>::new(|mut a: Meters, mut b: Meters| -> bool {
                    unsafe {
                        return (a.v) > (b.v);
                    }
                }),
            )
        }
    };
    libc::printf(
        c"%g %g\n".as_ptr() as *const libc::c_char,
        (*(f).element(0_usize)).v,
        (*(f).element(1_usize)).v,
    );
    object!(v, CxxVector<i32>, |v| Constructor::construct(
        v,
        (
            (&mut (CxxInitializerList::new(&mut ([3, 1, 2,]) as *const i32, 3)))
                .bind_parameter_object(),
        )
    ));
    {
        temporary!(__tmp_17: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_18: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_17 = (v).begin());
            temporary!(__tmp_18 = (v).end());
            sort_31(
                ParameterObject::bind(&mut __tmp_17),
                ParameterObject::bind(&mut __tmp_18),
                FnPtr::<fn(LvalueRef<Const<Key>>, LvalueRef<Const<Key>>) -> bool>::new(
                    |a: LvalueRef<Const<Key>>, b: LvalueRef<Const<Key>>| -> bool {
                        unsafe {
                            let a = a.as_ptr() as *const Key;
                            let b = b.as_ptr() as *const Key;
                            return ((*a).k) < ((*b).k);
                        }
                    },
                ),
            )
        }
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        *(v).element(0_usize),
        *(v).element(1_usize),
    );
    {
        temporary!(__tmp_19: RandomAccessIterator<*const libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_20: RandomAccessIterator<*const libc::c_char> = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            ({
                temporary!(__tmp_19 = (c).begin());
                temporary!(__tmp_20 = (c).end());
                count_if_32(
                    ParameterObject::bind(&mut __tmp_19),
                    ParameterObject::bind(&mut __tmp_20),
                    FnPtr::<fn(std_basic_string_view_char__std_char_traits_char__) -> bool>::new(
                        |mut x: std_basic_string_view_char__std_char_traits_char__| -> bool {
                            unsafe {
                                return (std_basic_string_view_char__std_char_traits_char__::size(
                                    LvalueRef::bind(&raw const x),
                                )) == (1_usize);
                            }
                        },
                    ),
                )
            }) as i32,
        )
    };
    {
        temporary!(__tmp_23: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_24: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_22: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_26: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (match (
                temporary!(__tmp_22, {
                    temporary!(__tmp_23 = (v).begin());
                    temporary!(__tmp_24 = (v).end());
                    find_if_33(
                        &raw mut __tmp_22,
                        ParameterObject::bind(&mut __tmp_23),
                        ParameterObject::bind(&mut __tmp_24),
                        FnPtr::<fn(Key) -> bool>::new(|mut x: Key| -> bool {
                            unsafe {
                                return (x.k) == (2);
                            }
                        }),
                    )
                }) as *const RandomAccessIterator<i32>,
                temporary!(__tmp_26 = (v).begin()) as *const RandomAccessIterator<i32>,
            ) {
                (__tmp_21, __tmp_25) => {
                    let mut __r: isize = 0;
                    Subtraction::subtraction(
                        &raw mut __r,
                        (__tmp_21).bind_lvalue_const(),
                        (__tmp_25).bind_lvalue_const(),
                    );
                    __r
                }
            }) as i32,
        )
    };
    {
        temporary!(__tmp_27: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_28: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        libc::printf(c"%d\n".as_ptr() as *const libc::c_char, {
            temporary!(__tmp_27 = (v).begin());
            temporary!(__tmp_28 = (v).end());
            accumulate_34(
                ParameterObject::bind(&mut __tmp_27),
                ParameterObject::bind(&mut __tmp_28),
                0,
                FnPtr::<fn(i64, LvalueRef<Const<Key>>) -> i32>::new(
                    |mut a: i64, b: LvalueRef<Const<Key>>| -> i32 {
                        unsafe {
                            let b = b.as_ptr() as *const Key;
                            return (a as i32) + ((*b).k);
                        }
                    },
                ),
            )
        })
    };
    object!(t, CxxVector<Vec<libc::c_char>>, |t| Constructor::construct(
        t,
        ()
    ));
    {
        temporary!(__tmp_29: RandomAccessIterator<*const libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_30: RandomAccessIterator<*const libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_29 = (c).begin());
            temporary!(__tmp_30 = (c).end());
            transform_35(
                ParameterObject::bind(&mut __tmp_29),
                ParameterObject::bind(&mut __tmp_30),
                back_inserter_0(LvalueRef::bind(&mut t)),
                FnPtr::<fn(*mut Vec<libc::c_char>, ParameterObject<Vec<libc::c_char>>)>::new(
                    |__return: *mut Vec<libc::c_char>, x: ParameterObject<Vec<libc::c_char>>| unsafe {
                        let x = x.as_ptr() as *mut Vec<libc::c_char>;
                        __return.write({
                            let mut __tmp2 = (*x).clone();
                            __tmp2.pop();
                            __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                c"!".as_ptr(),
                                (0..).position(|i| *(c"!".as_ptr()).add(i) == 0).unwrap(),
                            ));
                            __tmp2.push(0);
                            __tmp2
                        });
                        return;
                    },
                ),
            )
        }
    };
    libc::printf(
        c"%s\n".as_ptr() as *const libc::c_char,
        (*(t).element(0_usize)).as_ptr(),
    );
    {
        temporary!(__tmp_31: RandomAccessIterator<*const libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_32: RandomAccessIterator<*const libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_31 = (c).begin());
            temporary!(__tmp_32 = (c).end());
            for_each_36(
                ParameterObject::bind(&mut __tmp_31),
                ParameterObject::bind(&mut __tmp_32),
                FnPtr::<fn(LvalueRef<Const<Vec<libc::c_char>>>)>::new(
                    |x: LvalueRef<Const<Vec<libc::c_char>>>| unsafe {
                        let x = x.as_ptr() as *const Vec<libc::c_char>;
                        libc::printf(c"%s ".as_ptr() as *const libc::c_char, (*x).as_ptr());
                    },
                ),
            )
        }
    };
    libc::puts(c"".as_ptr());
    object!(g, std_function_unsigned_long__const_char_ptr__, |g| {
        temporary!(__tmp_33: FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,) -> usize > = ZeroInitialization::zero_init());
        std_function_unsigned_long__const_char_ptr__::constructor_5_1(
            g,
            RvalueRef::bind(temporary!(
                __tmp_33 = FnPtr::<fn(LvalueRef<Const<Vec<libc::c_char>>>) -> usize>::new(
                    |x: LvalueRef<Const<Vec<libc::c_char>>>| -> usize {
                        unsafe {
                            let x = x.as_ptr() as *const Vec<libc::c_char>;
                            return (*x).len() - 1;
                        }
                    }
                )
            )),
        )
    });
    libc::printf(
        c"%zu\n".as_ptr() as *const libc::c_char,
        std_function_unsigned_long__const_char_ptr__::operator_call(
            LvalueRef::bind(&raw const g),
            c"four".as_ptr(),
        ),
    );
    object!(lb, RandomAccessIterator<i32>, |lb| {
        temporary!(__tmp_34: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_35: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_36: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_34 = (v).begin());
            temporary!(__tmp_35 = (v).end());
            temporary!(__tmp_36 = 2);
            lower_bound_37(
                lb,
                ParameterObject::bind(&mut __tmp_34),
                ParameterObject::bind(&mut __tmp_35),
                LvalueRef::bind(&mut __tmp_36),
                FnPtr::<fn(LvalueRef<Const<Key>>, LvalueRef<Const<Key>>) -> bool>::new(
                    |a: LvalueRef<Const<Key>>, b: LvalueRef<Const<Key>>| -> bool {
                        unsafe {
                            let a = a.as_ptr() as *const Key;
                            let b = b.as_ptr() as *const Key;
                            return ((*a).k) < ((*b).k);
                        }
                    },
                ),
            )
        }
    });
    {
        temporary!(__tmp_38: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (match (temporary!(__tmp_38 = (v).begin()) as *const RandomAccessIterator<i32>,) {
                (__tmp_37,) => {
                    let mut __r: isize = 0;
                    Subtraction::subtraction(
                        &raw mut __r,
                        (&mut lb).bind_lvalue_const(),
                        (__tmp_37).bind_lvalue_const(),
                    );
                    __r
                }
            }) as i32,
        )
    };
    {
        temporary!(__tmp_39: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_40: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_41: RandomAccessIterator<Feet> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_39 = (v).begin());
            temporary!(__tmp_40 = (v).end());
            temporary!(__tmp_41 = (f).begin());
            equal_38(
                ParameterObject::bind(&mut __tmp_39),
                ParameterObject::bind(&mut __tmp_40),
                ParameterObject::bind(&mut __tmp_41),
                FnPtr::<fn(LvalueRef<Const<Key>>, Meters) -> bool>::new(
                    |a: LvalueRef<Const<Key>>, mut b: Meters| -> bool {
                        unsafe {
                            let a = a.as_ptr() as *const Key;
                            libc::printf(c"%d %g\n".as_ptr() as *const libc::c_char, (*a).k, b.v);
                            return true;
                        }
                    },
                ),
            )
        }
    };
    {
        temporary!(__tmp_44: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_45: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_43: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_42: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_46: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        CxxVector::erase_range((& mut s ).bind_lvalue(), (temporary!(__tmp_42, Constructor::construct( &raw mut __tmp_42 , ((temporary!(__tmp_43,   { temporary!(__tmp_44 = (s ).begin() ); temporary!(__tmp_45 = (s ).end() ); remove_if_39 ( &raw mut __tmp_43 , ParameterObject::bind(& mut __tmp_44) , ParameterObject::bind(& mut __tmp_45) , FnPtr::<fn(std_basic_string_view_char__std_char_traits_char__ ,) -> bool >::new ( | mut x : std_basic_string_view_char__std_char_traits_char__ , | -> bool { unsafe { return   { let _a: std_basic_string_view_char__std_char_traits_char__  = x ; operator_eq_25 ( _a , { let mut __v: std_basic_string_view_char__std_char_traits_char__  = ZeroInitialization::zero_init(); std_basic_string_view_char__std_char_traits_char__::constructor_4(&raw mut __v, c"b" .as_ptr() ) ;
__v } , ) }   ;
} } ) , ) }   )).bind_lvalue_const(),)) )).bind_parameter_object(), (temporary!(__tmp_46, Constructor::construct( &raw mut __tmp_46 , ((& mut ((s ).end() )).bind_lvalue_const(),)) )).bind_parameter_object())
    };
    libc::printf(c"%zu\n".as_ptr() as *const libc::c_char, (s).size());
    {
        temporary!(__tmp_48: RandomAccessIterator<*const libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_49: RandomAccessIterator<*const libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_47: RandomAccessIterator<*const libc::c_char> = ZeroInitialization::zero_init());
        libc::printf(
            c"%s\n".as_ptr() as *const libc::c_char,
            *Subscripting::subscripting(
                (temporary!(__tmp_47, {
                    temporary!(__tmp_48 = (c).begin());
                    temporary!(__tmp_49 = (c).end());
                    min_element_40(
                        &raw mut __tmp_47,
                        ParameterObject::bind(&mut __tmp_48),
                        ParameterObject::bind(&mut __tmp_49),
                        FnPtr::<
                            fn(
                                ParameterObject<Vec<libc::c_char>>,
                                ParameterObject<Vec<libc::c_char>>,
                            ) -> bool,
                        >::new(
                            |a: ParameterObject<Vec<libc::c_char>>,
                             b: ParameterObject<Vec<libc::c_char>>|
                             -> bool {
                                unsafe {
                                    let a = a.as_ptr() as *mut Vec<libc::c_char>;
                                    let b = b.as_ptr() as *mut Vec<libc::c_char>;
                                    return (*a).compare_chars((*b).chars()).is_lt();
                                }
                            },
                        ),
                    )
                }))
                .bind_lvalue_const(),
                (&(0_isize)).bind_lvalue_const(),
            )
            .as_ptr(),
        )
    };
    {
        temporary!(__tmp_50: RandomAccessIterator<*const libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_51: RandomAccessIterator<*const libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_50 = (c).begin());
            temporary!(__tmp_51 = (c).end());
            sort_41(
                ParameterObject::bind(&mut __tmp_50),
                ParameterObject::bind(&mut __tmp_51),
                <Less_4>::default(),
            )
        }
    };
    let mut fp: Option<
        unsafe fn(
            std_basic_string_view_char__std_char_traits_char__,
            std_basic_string_view_char__std_char_traits_char__,
        ) -> bool,
    > = Some(
        |mut a: std_basic_string_view_char__std_char_traits_char__,
         mut b: std_basic_string_view_char__std_char_traits_char__|
         -> bool {
            unsafe {
                return {
                    let _a: std_basic_string_view_char__std_char_traits_char__ = a;
                    operator_lt_26(_a, b)
                };
            }
        },
    );
    {
        temporary!(__tmp_52: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_53: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_52 = (s).begin());
            temporary!(__tmp_53 = (s).end());
            sort_42(
                ParameterObject::bind(&mut __tmp_52),
                ParameterObject::bind(&mut __tmp_53),
                fp,
            )
        }
    };
    object!(
        fn_,
        std_function_bool__std_basic_string_char___std_basic_string_char___,
        |fn_| {
            temporary!(__tmp_54: Less_4 = ZeroInitialization::zero_init());
            std_function_bool__std_basic_string_char___std_basic_string_char___::constructor_5_1(
                fn_,
                RvalueRef::bind(temporary!(__tmp_54 = <Less_4>::default())),
            )
        }
    );
    {
        temporary!(__tmp_55: RandomAccessIterator<*const libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_56: RandomAccessIterator<*const libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_57: std_function_bool__std_basic_string_char___std_basic_string_char___ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_55 = (c).begin());
            temporary!(__tmp_56 = (c).end());
            temporary!(
                __tmp_57,
                std_function_bool__std_basic_string_char___std_basic_string_char___::constructor_3(
                    &raw mut __tmp_57,
                    LvalueRef::bind(&fn_)
                )
            );
            sort_43(
                ParameterObject::bind(&mut __tmp_55),
                ParameterObject::bind(&mut __tmp_56),
                ParameterObject::bind(&mut __tmp_57),
            )
        }
    };
    libc::printf(
        c"%s %s\n".as_ptr() as *const libc::c_char,
        *(c).element(0_usize),
        (*(s).element(0_usize)).as_ptr(),
    );
    let mut raw_: [i32; 3] = [2, 3, 1];
    {
        let _first: *mut i32 = raw_.as_mut_ptr();
        let _last: *mut i32 = raw_.as_mut_ptr().offset((3) as isize);
        sort_44(
            _first,
            _last,
            FnPtr::<fn(Key, Key) -> bool>::new(|mut a: Key, mut b: Key| -> bool {
                unsafe {
                    return (a.k) > (b.k);
                }
            }),
        )
    };
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, raw_[(0) as usize]);
    object!(m,  std_map_std_basic_string_char___int__std_less_void___std_allocator_std_pair_const_std_basic_string_char___int___  , |m| { temporary!(__tmp_59: [ (Vec<libc::c_char>, i32) ; 1] = ZeroInitialization::zero_init());temporary!(__tmp_58: CxxInitializerList<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());std_map_std_basic_string_char___int__std_less_void___std_allocator_std_pair_const_std_basic_string_char___int___::constructor_11(m, ParameterObject::bind(temporary!(__tmp_58 = CxxInitializerList::new(  temporary!(__tmp_59 = [ ( std::slice::from_raw_parts( c"k" .as_ptr()  , (0..).take_while(|&i| *(c"k" .as_ptr() ).add(i) != 0).count() + 1).to_vec()  ,  1  ) , ] )  as *const (Vec<libc::c_char>, i32)   , 1) )) )  });
    {
        temporary!(__tmp_60: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            ({
                let __object = &raw const m.__base;
                temporary!(
                    __tmp_60,
                    std_basic_string_view_char__std_char_traits_char__::constructor_4(
                        &raw mut __tmp_60,
                        c"k".as_ptr()
                    )
                );
                std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::count_68_class_std_basic_string_view_char__struct_std_less_void__struct_std___is_transparent ( LvalueRef::bind(__object) , LvalueRef ::bind ( & mut __tmp_60 ) , )
            }) as i32,
        )
    };
    libc::printf(
        c"%s\n".as_ptr() as *const libc::c_char,
        (*max_45(
            &std::mem::transmute(*b"x\0"),
            &std::mem::transmute(*b"y\0"),
            FnPtr::<
                fn(ParameterObject<Vec<libc::c_char>>, ParameterObject<Vec<libc::c_char>>) -> bool,
            >::new(
                |a: ParameterObject<Vec<libc::c_char>>,
                 b: ParameterObject<Vec<libc::c_char>>|
                 -> bool {
                    unsafe {
                        let a = a.as_ptr() as *mut Vec<libc::c_char>;
                        let b = b.as_ptr() as *mut Vec<libc::c_char>;
                        return (*a).compare_chars((*b).chars()).is_lt();
                    }
                },
            ),
        ))
        .as_ptr(),
    );
    0
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Less_4 {
    __empty: EmptyObject,
}
impl Less_4 {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<libc::c_char>>>,
        b: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> bool {
        let this = this.as_ptr() as *const Less_4;
        let a = a.as_ptr() as *const Vec<libc::c_char>;
        let b = b.as_ptr() as *const Vec<libc::c_char>;
        return (*b).compare_chars((*a).chars()).is_lt();
    }
}
pub unsafe fn advance_by_46(
    it: LvalueRef<RandomAccessIterator<i32>>,
    mut n: i64,
    mut _a2: RandomAccessIteratorTag,
) {
    let it = it.as_ptr() as *mut RandomAccessIterator<i32>;
    AdditionAssignment::addition_assignment(
        (it).bind_lvalue(),
        (&(n as isize)).bind_lvalue_const(),
    )
    .as_ptr();
}
pub unsafe fn advance_47(it: LvalueRef<RandomAccessIterator<i32>>, mut n: i64) {
    let it = it.as_ptr() as *mut RandomAccessIterator<i32>;
    advance_by_46(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn distance_between_48(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut _a2: RandomAccessIteratorTag,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    return {
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    };
}
pub unsafe fn distance_49(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    {
        temporary!(__tmp_61: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_62: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        return {
            temporary!(
                __tmp_61,
                Constructor::construct(&raw mut __tmp_61, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_62,
                Constructor::construct(&raw mut __tmp_62, ((last).bind_lvalue_const(),))
            );
            distance_between_48(
                ParameterObject::bind(&mut __tmp_61),
                ParameterObject::bind(&mut __tmp_62),
                RandomAccessIteratorTag,
            )
        };
    };
}
pub unsafe fn for_each_36(
    first: ParameterObject<RandomAccessIterator<*const libc::c_char>>,
    last: ParameterObject<RandomAccessIterator<*const libc::c_char>>,
    mut f: FnPtr<fn(LvalueRef<Const<Vec<libc::c_char>>>)>,
) -> FnPtr<fn(LvalueRef<Const<Vec<libc::c_char>>>)> {
    let first = first.as_ptr() as *mut RandomAccessIterator<*const libc::c_char>;
    let last = last.as_ptr() as *mut RandomAccessIterator<*const libc::c_char>;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                temporary!(__tmp_63: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_63 = {
                            let mut __tmp_64 = {
                                *((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                                    as *mut *const libc::c_char)
                            };
                            std::slice::from_raw_parts(
                                __tmp_64,
                                (0..).take_while(|&i| *(__tmp_64).add(i) != 0).count() + 1,
                            )
                            .to_vec()
                        }
                    );
                    f.call(LvalueRef::bind(&mut __tmp_63))
                }
            };
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return f.move_from();
}
pub unsafe fn find_if_33(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut pred: FnPtr<fn(Key) -> bool>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    'loop_: while (NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && (!(pred.call({
        let mut __v: Key = ZeroInitialization::zero_init();
        Key::constructor_1(
            &raw mut __v,
            *((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32),
        );
        __v
    }))) {
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((first).bind_rvalue(),));
    return;
}
pub unsafe fn count_if_32(
    first: ParameterObject<RandomAccessIterator<*const libc::c_char>>,
    last: ParameterObject<RandomAccessIterator<*const libc::c_char>>,
    mut pred: FnPtr<fn(std_basic_string_view_char__std_char_traits_char__) -> bool>,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<*const libc::c_char>;
    let last = last.as_ptr() as *mut RandomAccessIterator<*const libc::c_char>;
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if pred.call({
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    &raw mut __v,
                    *((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                        as *mut *const libc::c_char),
                );
                __v
            }) {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return n;
}
pub unsafe fn equal_38(
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<Feet>>,
    mut pred: FnPtr<fn(LvalueRef<Const<Key>>, Meters) -> bool>,
) -> bool {
    let first1 = first1.as_ptr() as *mut RandomAccessIterator<i32>;
    let last1 = last1.as_ptr() as *mut RandomAccessIterator<i32>;
    let first2 = first2.as_ptr() as *mut RandomAccessIterator<Feet>;
    'loop_: while NotEqualComparable::is_not_equal(
        (first1).bind_lvalue_const(),
        (last1).bind_lvalue_const(),
    ) {
        'for_body: {
            if {
                temporary!(__tmp_65: Key = ZeroInitialization::zero_init());
                !({
                    temporary!(
                        __tmp_65,
                        Key::constructor_1(
                            &raw mut __tmp_65,
                            *((Indirection::indirection((first1).bind_lvalue_const())).as_ptr()
                                as *mut i32)
                        )
                    );
                    pred.call(
                        LvalueRef::bind(&mut __tmp_65),
                        Feet::to_Meters(LvalueRef::bind(
                            &raw const (*((Indirection::indirection((first2).bind_lvalue_const()))
                                .as_ptr() as *mut Feet)),
                        )),
                    )
                })
            } {
                return false;
            }
            PrefixIncrement::prefix_increment((first2).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first1).bind_lvalue()).as_ptr();
    }
    return true;
}pub unsafe fn transform_35 ( first : ParameterObject<RandomAccessIterator<*const libc::c_char> > , last : ParameterObject<RandomAccessIterator<*const libc::c_char> > , mut out : std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ , mut op : FnPtr<fn(*mut Vec<libc::c_char> ,ParameterObject<Vec<libc::c_char> >,)> , ) -> std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____{
    let first = first.as_ptr() as *mut RandomAccessIterator<*const libc::c_char>;
    let last = last.as_ptr() as *mut RandomAccessIterator<*const libc::c_char>;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                temporary!(__tmp_67: Vec<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_66: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    temporary!(__tmp_66, {
                        temporary!(
                            __tmp_67 = {
                                let mut __tmp_68 = {
                                    *((Indirection::indirection((first).bind_lvalue_const()))
                                        .as_ptr()
                                        as *mut *const libc::c_char)
                                };
                                std::slice::from_raw_parts(
                                    __tmp_68,
                                    (0..).take_while(|&i| *(__tmp_68).add(i) != 0).count() + 1,
                                )
                                .to_vec()
                            }
                        );
                        op.call(&raw mut __tmp_66, ParameterObject::bind(&mut __tmp_67))
                    });
                    std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ :: operator_assign_3 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ ) ) ) , RvalueRef ::bind ( & mut __tmp_66 ) , )
                }
            };
            std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ :: operator_inc_5 ( LvalueRef::bind(&raw mut out ) , ) ;
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return out;
}
pub unsafe fn remove_if_39(
    __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    mut pred: FnPtr<fn(std_basic_string_view_char__std_char_traits_char__) -> bool>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    'loop_: while (NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && (!(pred.call(basic_string_convert_2(LvalueRef::bind(
        &(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
            as *mut Vec<libc::c_char>)),
    ))))) {
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct(__return, ((first).bind_rvalue(),));
        return;
    }
    object!(out, RandomAccessIterator<Vec<libc::c_char>>, |out| {
        Constructor::construct(out, ((first).bind_lvalue_const(),))
    });
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if !(pred.call(basic_string_convert_2(LvalueRef::bind(
                &(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                    as *mut Vec<libc::c_char>)),
            )))) {
                match (
                    ((Indirection::indirection((&mut out).bind_lvalue_const())).as_ptr()
                        as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>,
                    ((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                        as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>,
                ) {
                    (__tmp_69, __tmp_70) => {
                        (*__tmp_69) = std::mem::replace(&mut (*__tmp_70), vec![0]);
                    }
                };
                PrefixIncrement::prefix_increment((&mut out).bind_lvalue()).as_ptr();
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((&mut out).bind_rvalue(),));
    return;
}
pub unsafe fn lower_bound_37(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    value: LvalueRef<Const<i32>>,
    mut comp: FnPtr<fn(LvalueRef<Const<Key>>, LvalueRef<Const<Key>>) -> bool>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    let value = value.as_ptr() as *const i32;
    let mut n: isize = {
        temporary!(__tmp_71: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_72: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_71,
                Constructor::construct(&raw mut __tmp_71, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_72,
                Constructor::construct(&raw mut __tmp_72, ((last).bind_lvalue_const(),))
            );
            distance_49(
                ParameterObject::bind(&mut __tmp_71),
                ParameterObject::bind(&mut __tmp_72),
            )
        }
    };
    'loop_: while (n) > (0_isize) {
        let mut half: isize = (n) / (2_isize);
        object!(middle, RandomAccessIterator<i32>, |middle| {
            Constructor::construct(middle, ((first).bind_lvalue_const(),))
        });
        advance_47(LvalueRef::bind(&mut middle), half as i64);
        if {
            temporary!(__tmp_73: Key = ZeroInitialization::zero_init());
            temporary!(__tmp_74: Key = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_73,
                    Key::constructor_1(
                        &raw mut __tmp_73,
                        *((Indirection::indirection((&mut middle).bind_lvalue_const())).as_ptr()
                            as *mut i32)
                    )
                );
                temporary!(__tmp_74, Key::constructor_1(&raw mut __tmp_74, *value));
                comp.call(
                    LvalueRef::bind(&mut __tmp_73),
                    LvalueRef::bind(&mut __tmp_74),
                )
            }
        } {
            PrefixIncrement::prefix_increment((&mut middle).bind_lvalue()).as_ptr();
            CopyAssignable::copy_assign((first).bind_lvalue(), (&mut middle).bind_lvalue_const())
                .as_ptr();
            n -= (half) + (1_isize);
        } else {
            n = half;
        }
    }
    Constructor::construct(__return, ((first).bind_rvalue(),));
    return;
}
pub unsafe fn sort_27(
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    mut comp: FnPtr<
        fn(
            std_basic_string_view_char__std_char_traits_char__,
            std_basic_string_view_char__std_char_traits_char__,
        ) -> bool,
    >,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    {
        temporary!(__tmp_75: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_76: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_75,
                Constructor::construct(&raw mut __tmp_75, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_76,
                Constructor::construct(&raw mut __tmp_76, ((last).bind_lvalue_const(),))
            );
            stable_sort_generic_50(
                ParameterObject::bind(&mut __tmp_75),
                ParameterObject::bind(&mut __tmp_76),
                comp.copy_from(),
            )
        }
    };
}
pub unsafe fn sort_28(
    first: ParameterObject<RandomAccessIterator<*const libc::c_char>>,
    last: ParameterObject<RandomAccessIterator<*const libc::c_char>>,
    mut comp: FnPtr<
        fn(LvalueRef<Const<Vec<libc::c_char>>>, LvalueRef<Const<Vec<libc::c_char>>>) -> bool,
    >,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<*const libc::c_char>;
    let last = last.as_ptr() as *mut RandomAccessIterator<*const libc::c_char>;
    {
        temporary!(__tmp_77: RandomAccessIterator<*const libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_78: RandomAccessIterator<*const libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_77,
                Constructor::construct(&raw mut __tmp_77, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_78,
                Constructor::construct(&raw mut __tmp_78, ((last).bind_lvalue_const(),))
            );
            stable_sort_generic_51(
                ParameterObject::bind(&mut __tmp_77),
                ParameterObject::bind(&mut __tmp_78),
                comp.copy_from(),
            )
        }
    };
}
pub unsafe fn sort_30(
    first: ParameterObject<RandomAccessIterator<Feet>>,
    last: ParameterObject<RandomAccessIterator<Feet>>,
    mut comp: FnPtr<fn(Meters, Meters) -> bool>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Feet>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Feet>;
    {
        temporary!(__tmp_79: RandomAccessIterator<Feet> = ZeroInitialization::zero_init());
        temporary!(__tmp_80: RandomAccessIterator<Feet> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_79,
                Constructor::construct(&raw mut __tmp_79, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_80,
                Constructor::construct(&raw mut __tmp_80, ((last).bind_lvalue_const(),))
            );
            stable_sort_generic_52(
                ParameterObject::bind(&mut __tmp_79),
                ParameterObject::bind(&mut __tmp_80),
                comp.copy_from(),
            )
        }
    };
}
pub unsafe fn sort_31(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut comp: FnPtr<fn(LvalueRef<Const<Key>>, LvalueRef<Const<Key>>) -> bool>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    {
        temporary!(__tmp_81: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_82: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_81,
                Constructor::construct(&raw mut __tmp_81, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_82,
                Constructor::construct(&raw mut __tmp_82, ((last).bind_lvalue_const(),))
            );
            stable_sort_generic_53(
                ParameterObject::bind(&mut __tmp_81),
                ParameterObject::bind(&mut __tmp_82),
                comp.copy_from(),
            )
        }
    };
}
pub unsafe fn sort_41(
    first: ParameterObject<RandomAccessIterator<*const libc::c_char>>,
    last: ParameterObject<RandomAccessIterator<*const libc::c_char>>,
    mut comp: Less_4,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<*const libc::c_char>;
    let last = last.as_ptr() as *mut RandomAccessIterator<*const libc::c_char>;
    {
        temporary!(__tmp_83: RandomAccessIterator<*const libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_84: RandomAccessIterator<*const libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_83,
                Constructor::construct(&raw mut __tmp_83, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_84,
                Constructor::construct(&raw mut __tmp_84, ((last).bind_lvalue_const(),))
            );
            stable_sort_generic_54(
                ParameterObject::bind(&mut __tmp_83),
                ParameterObject::bind(&mut __tmp_84),
                comp,
            )
        }
    };
}
pub unsafe fn sort_42(
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    mut comp: Option<
        unsafe fn(
            std_basic_string_view_char__std_char_traits_char__,
            std_basic_string_view_char__std_char_traits_char__,
        ) -> bool,
    >,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    {
        temporary!(__tmp_85: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_86: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_85,
                Constructor::construct(&raw mut __tmp_85, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_86,
                Constructor::construct(&raw mut __tmp_86, ((last).bind_lvalue_const(),))
            );
            stable_sort_generic_55(
                ParameterObject::bind(&mut __tmp_85),
                ParameterObject::bind(&mut __tmp_86),
                comp,
            )
        }
    };
}
pub unsafe fn sort_43(
    first: ParameterObject<RandomAccessIterator<*const libc::c_char>>,
    last: ParameterObject<RandomAccessIterator<*const libc::c_char>>,
    comp: ParameterObject<std_function_bool__std_basic_string_char___std_basic_string_char___>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<*const libc::c_char>;
    let last = last.as_ptr() as *mut RandomAccessIterator<*const libc::c_char>;
    let comp =
        comp.as_ptr() as *mut std_function_bool__std_basic_string_char___std_basic_string_char___;
    {
        temporary!(__tmp_87: RandomAccessIterator<*const libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_88: RandomAccessIterator<*const libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_89: std_function_bool__std_basic_string_char___std_basic_string_char___ = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_87,
                Constructor::construct(&raw mut __tmp_87, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_88,
                Constructor::construct(&raw mut __tmp_88, ((last).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_89,
                std_function_bool__std_basic_string_char___std_basic_string_char___::constructor_3(
                    &raw mut __tmp_89,
                    LvalueRef::bind(comp)
                )
            );
            stable_sort_generic_56(
                ParameterObject::bind(&mut __tmp_87),
                ParameterObject::bind(&mut __tmp_88),
                ParameterObject::bind(&mut __tmp_89),
            )
        }
    };
}
pub unsafe fn sort_44(
    mut first: *mut i32,
    mut last: *mut i32,
    mut comp: FnPtr<fn(Key, Key) -> bool>,
) {
    stable_sort_generic_57(first, last, comp.copy_from());
}
pub unsafe fn stable_sort_generic_29(
    first: ParameterObject<RandomAccessIterator<Feet>>,
    last: ParameterObject<RandomAccessIterator<Feet>>,
    mut comp: FnPtr<fn(LvalueRef<Const<Meters>>, LvalueRef<Const<Meters>>) -> bool>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Feet>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Feet>;
    {
        temporary!(__tmp_90: RandomAccessIterator<Feet> = ZeroInitialization::zero_init());
        temporary!(__tmp_91: RandomAccessIterator<Feet> = ZeroInitialization::zero_init());
        stable_sort(
            (temporary!(
                __tmp_90,
                Constructor::construct(&raw mut __tmp_90, ((first).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_91,
                Constructor::construct(&raw mut __tmp_91, ((last).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (&mut (lambda!(
                {
                    let comp: *mut FnPtr<
                        fn(LvalueRef<Const<Meters>>, LvalueRef<Const<Meters>>) -> bool,
                    > = &mut comp;
                },
                |a: LvalueRef<Const<Feet>>, b: LvalueRef<Const<Feet>>| -> bool {
                    let a = a.as_ptr() as *const Feet;
                    let b = b.as_ptr() as *const Feet;
                    return {
                        temporary!(__tmp_92: Meters = ZeroInitialization::zero_init());
                        temporary!(__tmp_93: Meters = ZeroInitialization::zero_init());
                        {
                            temporary!(
                                __tmp_92 = Feet::to_Meters(LvalueRef::bind(&raw const (*a)),)
                            );
                            temporary!(
                                __tmp_93 = Feet::to_Meters(LvalueRef::bind(&raw const (*b)),)
                            );
                            (*comp).call(
                                LvalueRef::bind(&mut __tmp_92),
                                LvalueRef::bind(&mut __tmp_93),
                            )
                        }
                    };
                }
            )))
                .bind_parameter_object(),
        )
    };
}
pub unsafe fn stable_sort_generic_50(
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    mut comp: FnPtr<
        fn(
            std_basic_string_view_char__std_char_traits_char__,
            std_basic_string_view_char__std_char_traits_char__,
        ) -> bool,
    >,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    {
        temporary!(__tmp_94: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_95: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        stable_sort(
            (temporary!(
                __tmp_94,
                Constructor::construct(&raw mut __tmp_94, ((first).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_95,
                Constructor::construct(&raw mut __tmp_95, ((last).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (&mut (lambda!(
                {
                    let comp: *mut FnPtr<
                        fn(
                            std_basic_string_view_char__std_char_traits_char__,
                            std_basic_string_view_char__std_char_traits_char__,
                        ) -> bool,
                    > = &mut comp;
                },
                |a: LvalueRef<Const<Vec<libc::c_char>>>,
                 b: LvalueRef<Const<Vec<libc::c_char>>>|
                 -> bool {
                    let a = a.as_ptr() as *const Vec<libc::c_char>;
                    let b = b.as_ptr() as *const Vec<libc::c_char>;
                    return {
                        let _a: std_basic_string_view_char__std_char_traits_char__ =
                            basic_string_convert_2(LvalueRef::bind(a));
                        let _b: std_basic_string_view_char__std_char_traits_char__ =
                            basic_string_convert_2(LvalueRef::bind(b));
                        (*comp).call(_a, _b)
                    };
                }
            )))
                .bind_parameter_object(),
        )
    };
}
pub unsafe fn stable_sort_generic_51(
    first: ParameterObject<RandomAccessIterator<*const libc::c_char>>,
    last: ParameterObject<RandomAccessIterator<*const libc::c_char>>,
    mut comp: FnPtr<
        fn(LvalueRef<Const<Vec<libc::c_char>>>, LvalueRef<Const<Vec<libc::c_char>>>) -> bool,
    >,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<*const libc::c_char>;
    let last = last.as_ptr() as *mut RandomAccessIterator<*const libc::c_char>;
    {
        temporary!(__tmp_96: RandomAccessIterator<*const libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_97: RandomAccessIterator<*const libc::c_char> = ZeroInitialization::zero_init());
        stable_sort(
            (temporary!(
                __tmp_96,
                Constructor::construct(&raw mut __tmp_96, ((first).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_97,
                Constructor::construct(&raw mut __tmp_97, ((last).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (&mut (lambda!(
                {
                    let comp: *mut FnPtr<
                        fn(
                            LvalueRef<Const<Vec<libc::c_char>>>,
                            LvalueRef<Const<Vec<libc::c_char>>>,
                        ) -> bool,
                    > = &mut comp;
                },
                |a: LvalueRef<Const<*const libc::c_char>>,
                 b: LvalueRef<Const<*const libc::c_char>>|
                 -> bool {
                    let a = a.as_ptr() as *const *const libc::c_char;
                    let b = b.as_ptr() as *const *const libc::c_char;
                    return {
                        temporary!(__tmp_98: Vec<libc::c_char> = ZeroInitialization::zero_init());
                        temporary!(__tmp_99: Vec<libc::c_char> = ZeroInitialization::zero_init());
                        {
                            temporary!(
                                __tmp_98 = std::slice::from_raw_parts(
                                    *a,
                                    (0..).take_while(|&i| *(*a).add(i) != 0).count() + 1
                                )
                                .to_vec()
                            );
                            temporary!(
                                __tmp_99 = std::slice::from_raw_parts(
                                    *b,
                                    (0..).take_while(|&i| *(*b).add(i) != 0).count() + 1
                                )
                                .to_vec()
                            );
                            (*comp).call(
                                LvalueRef::bind(&mut __tmp_98),
                                LvalueRef::bind(&mut __tmp_99),
                            )
                        }
                    };
                }
            )))
                .bind_parameter_object(),
        )
    };
}
pub unsafe fn stable_sort_generic_52(
    first: ParameterObject<RandomAccessIterator<Feet>>,
    last: ParameterObject<RandomAccessIterator<Feet>>,
    mut comp: FnPtr<fn(Meters, Meters) -> bool>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Feet>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Feet>;
    {
        temporary!(__tmp_100: RandomAccessIterator<Feet> = ZeroInitialization::zero_init());
        temporary!(__tmp_101: RandomAccessIterator<Feet> = ZeroInitialization::zero_init());
        stable_sort(
            (temporary!(
                __tmp_100,
                Constructor::construct(&raw mut __tmp_100, ((first).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_101,
                Constructor::construct(&raw mut __tmp_101, ((last).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (&mut (lambda!(
                {
                    let comp: *mut FnPtr<fn(Meters, Meters) -> bool> = &mut comp;
                },
                |a: LvalueRef<Const<Feet>>, b: LvalueRef<Const<Feet>>| -> bool {
                    let a = a.as_ptr() as *const Feet;
                    let b = b.as_ptr() as *const Feet;
                    return {
                        let _a: Meters = Feet::to_Meters(LvalueRef::bind(&raw const (*a)));
                        let _b: Meters = Feet::to_Meters(LvalueRef::bind(&raw const (*b)));
                        (*comp).call(_a, _b)
                    };
                }
            )))
                .bind_parameter_object(),
        )
    };
}
pub unsafe fn stable_sort_generic_53(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut comp: FnPtr<fn(LvalueRef<Const<Key>>, LvalueRef<Const<Key>>) -> bool>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    {
        temporary!(__tmp_102: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_103: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        stable_sort(
            (temporary!(
                __tmp_102,
                Constructor::construct(&raw mut __tmp_102, ((first).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_103,
                Constructor::construct(&raw mut __tmp_103, ((last).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (&mut (lambda!(
                {
                    let comp: *mut FnPtr<fn(LvalueRef<Const<Key>>, LvalueRef<Const<Key>>) -> bool> =
                        &mut comp;
                },
                |a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>| -> bool {
                    let a = a.as_ptr() as *const i32;
                    let b = b.as_ptr() as *const i32;
                    return {
                        temporary!(__tmp_104: Key = ZeroInitialization::zero_init());
                        temporary!(__tmp_105: Key = ZeroInitialization::zero_init());
                        {
                            temporary!(__tmp_104, Key::constructor_1(&raw mut __tmp_104, *a));
                            temporary!(__tmp_105, Key::constructor_1(&raw mut __tmp_105, *b));
                            (*comp).call(
                                LvalueRef::bind(&mut __tmp_104),
                                LvalueRef::bind(&mut __tmp_105),
                            )
                        }
                    };
                }
            )))
                .bind_parameter_object(),
        )
    };
}
pub unsafe fn stable_sort_generic_54(
    first: ParameterObject<RandomAccessIterator<*const libc::c_char>>,
    last: ParameterObject<RandomAccessIterator<*const libc::c_char>>,
    mut comp: Less_4,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<*const libc::c_char>;
    let last = last.as_ptr() as *mut RandomAccessIterator<*const libc::c_char>;
    {
        temporary!(__tmp_106: RandomAccessIterator<*const libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_107: RandomAccessIterator<*const libc::c_char> = ZeroInitialization::zero_init());
        stable_sort(
            (temporary!(
                __tmp_106,
                Constructor::construct(&raw mut __tmp_106, ((first).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_107,
                Constructor::construct(&raw mut __tmp_107, ((last).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (&mut (lambda!(
                {
                    let comp: *mut Less_4 = &mut comp;
                },
                |a: LvalueRef<Const<*const libc::c_char>>,
                 b: LvalueRef<Const<*const libc::c_char>>|
                 -> bool {
                    let a = a.as_ptr() as *const *const libc::c_char;
                    let b = b.as_ptr() as *const *const libc::c_char;
                    return {
                        temporary!(__tmp_108: Vec<libc::c_char> = ZeroInitialization::zero_init());
                        temporary!(__tmp_109: Vec<libc::c_char> = ZeroInitialization::zero_init());
                        {
                            temporary!(
                                __tmp_108 = std::slice::from_raw_parts(
                                    *a,
                                    (0..).take_while(|&i| *(*a).add(i) != 0).count() + 1
                                )
                                .to_vec()
                            );
                            temporary!(
                                __tmp_109 = std::slice::from_raw_parts(
                                    *b,
                                    (0..).take_while(|&i| *(*b).add(i) != 0).count() + 1
                                )
                                .to_vec()
                            );
                            Less_4::operator_call(
                                LvalueRef::bind(&raw const (*comp)),
                                LvalueRef::bind(&mut __tmp_108),
                                LvalueRef::bind(&mut __tmp_109),
                            )
                        }
                    };
                }
            )))
                .bind_parameter_object(),
        )
    };
}
pub unsafe fn stable_sort_generic_55(
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    mut comp: Option<
        unsafe fn(
            std_basic_string_view_char__std_char_traits_char__,
            std_basic_string_view_char__std_char_traits_char__,
        ) -> bool,
    >,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    {
        temporary!(__tmp_110: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_111: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        stable_sort(
            (temporary!(
                __tmp_110,
                Constructor::construct(&raw mut __tmp_110, ((first).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_111,
                Constructor::construct(&raw mut __tmp_111, ((last).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (&mut (lambda!(
                {
                    let comp: *mut Option<
                        unsafe fn(
                            std_basic_string_view_char__std_char_traits_char__,
                            std_basic_string_view_char__std_char_traits_char__,
                        ) -> bool,
                    > = &mut comp;
                },
                |a: LvalueRef<Const<Vec<libc::c_char>>>,
                 b: LvalueRef<Const<Vec<libc::c_char>>>|
                 -> bool {
                    let a = a.as_ptr() as *const Vec<libc::c_char>;
                    let b = b.as_ptr() as *const Vec<libc::c_char>;
                    return {
                        let __callee = *comp;
                        let _arg0: std_basic_string_view_char__std_char_traits_char__ =
                            basic_string_convert_2(LvalueRef::bind(a));
                        let _arg1: std_basic_string_view_char__std_char_traits_char__ =
                            basic_string_convert_2(LvalueRef::bind(b));
                        __callee.unwrap()(_arg0, _arg1)
                    };
                }
            )))
                .bind_parameter_object(),
        )
    };
}
pub unsafe fn stable_sort_generic_56(
    first: ParameterObject<RandomAccessIterator<*const libc::c_char>>,
    last: ParameterObject<RandomAccessIterator<*const libc::c_char>>,
    comp: ParameterObject<std_function_bool__std_basic_string_char___std_basic_string_char___>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<*const libc::c_char>;
    let last = last.as_ptr() as *mut RandomAccessIterator<*const libc::c_char>;
    let comp =
        comp.as_ptr() as *mut std_function_bool__std_basic_string_char___std_basic_string_char___;
    {
        temporary!(__tmp_112: RandomAccessIterator<*const libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_113: RandomAccessIterator<*const libc::c_char> = ZeroInitialization::zero_init());
        stable_sort((temporary!(__tmp_112, Constructor::construct( &raw mut __tmp_112 , ((first ).bind_lvalue_const(),)) )).bind_parameter_object(), (temporary!(__tmp_113, Constructor::construct( &raw mut __tmp_113 , ((last ).bind_lvalue_const(),)) )).bind_parameter_object(), (& mut (lambda! ( { let comp : *mut std_function_bool__std_basic_string_char___std_basic_string_char___ = comp ;
} , | a: LvalueRef<Const<*const libc::c_char >>, b: LvalueRef<Const<*const libc::c_char >>, | -> bool { let a =  a.as_ptr() as *const *const libc::c_char  ; let b =  b.as_ptr() as *const *const libc::c_char  ; return { temporary!(__tmp_114: Vec<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_115: Vec<libc::c_char> = ZeroInitialization::zero_init());  { temporary!(__tmp_114 = std::slice::from_raw_parts(   * a    , (0..).take_while(|&i| *(  * a   ).add(i) != 0).count() + 1).to_vec() ); temporary!(__tmp_115 = std::slice::from_raw_parts(   * b    , (0..).take_while(|&i| *(  * b   ).add(i) != 0).count() + 1).to_vec() ); std_function_bool__std_basic_string_char___std_basic_string_char___ :: operator_call ( LvalueRef::bind(&raw const ( * comp ) ) , ParameterObject::bind(& mut __tmp_114) , ParameterObject::bind(& mut __tmp_115) , ) }   } ;
} ) )).bind_parameter_object())
    };
}
pub unsafe fn stable_sort_generic_57(
    mut first: *mut i32,
    mut last: *mut i32,
    mut comp: FnPtr<fn(Key, Key) -> bool>,
) {
    {
        temporary!(__tmp_116: *mut i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_117: *mut i32 = ZeroInitialization::zero_init());
        stable_sort(
            (temporary!(__tmp_116 = first)).bind_parameter_object(),
            (temporary!(__tmp_117 = last)).bind_parameter_object(),
            (&mut (lambda!(
                {
                    let comp: *mut FnPtr<fn(Key, Key) -> bool> = &mut comp;
                },
                |a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>| -> bool {
                    let a = a.as_ptr() as *const i32;
                    let b = b.as_ptr() as *const i32;
                    return (*comp).call(
                        {
                            let mut __v: Key = ZeroInitialization::zero_init();
                            Key::constructor_1(&raw mut __v, *a);
                            __v
                        },
                        {
                            let mut __v: Key = ZeroInitialization::zero_init();
                            Key::constructor_1(&raw mut __v, *b);
                            __v
                        },
                    );
                }
            )))
                .bind_parameter_object(),
        )
    };
}
pub unsafe fn max_45(
    a: *const [libc::c_char; 2],
    b: *const [libc::c_char; 2],
    mut comp: FnPtr<
        fn(ParameterObject<Vec<libc::c_char>>, ParameterObject<Vec<libc::c_char>>) -> bool,
    >,
) -> *const [libc::c_char; 2] {
    return if {
        temporary!(__tmp_118: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_120: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_118 = {
                    let mut __tmp_119 = { (*a).as_ptr() };
                    std::slice::from_raw_parts(
                        __tmp_119,
                        (0..).take_while(|&i| *(__tmp_119).add(i) != 0).count() + 1,
                    )
                    .to_vec()
                }
            );
            temporary!(
                __tmp_120 = {
                    let mut __tmp_121 = { (*b).as_ptr() };
                    std::slice::from_raw_parts(
                        __tmp_121,
                        (0..).take_while(|&i| *(__tmp_121).add(i) != 0).count() + 1,
                    )
                    .to_vec()
                }
            );
            comp.call(
                ParameterObject::bind(&mut __tmp_118),
                ParameterObject::bind(&mut __tmp_120),
            )
        }
    } {
        b
    } else {
        a
    };
}
pub unsafe fn min_element_40(
    __return: *mut RandomAccessIterator<*const libc::c_char>,
    first: ParameterObject<RandomAccessIterator<*const libc::c_char>>,
    last: ParameterObject<RandomAccessIterator<*const libc::c_char>>,
    mut comp: FnPtr<
        fn(ParameterObject<Vec<libc::c_char>>, ParameterObject<Vec<libc::c_char>>) -> bool,
    >,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<*const libc::c_char>;
    let last = last.as_ptr() as *mut RandomAccessIterator<*const libc::c_char>;
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct(__return, ((last).bind_rvalue(),));
        return;
    }
    object!(
        result,
        RandomAccessIterator<*const libc::c_char>,
        |result| Constructor::construct(result, ((first).bind_lvalue_const(),))
    );
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if {
                temporary!(__tmp_122: Vec<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_124: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_122 = {
                            let mut __tmp_123 = {
                                *((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                                    as *mut *const libc::c_char)
                            };
                            std::slice::from_raw_parts(
                                __tmp_123,
                                (0..).take_while(|&i| *(__tmp_123).add(i) != 0).count() + 1,
                            )
                            .to_vec()
                        }
                    );
                    temporary!(
                        __tmp_124 = {
                            let mut __tmp_125 = {
                                *((Indirection::indirection((&mut result).bind_lvalue_const()))
                                    .as_ptr()
                                    as *mut *const libc::c_char)
                            };
                            std::slice::from_raw_parts(
                                __tmp_125,
                                (0..).take_while(|&i| *(__tmp_125).add(i) != 0).count() + 1,
                            )
                            .to_vec()
                        }
                    );
                    comp.call(
                        ParameterObject::bind(&mut __tmp_122),
                        ParameterObject::bind(&mut __tmp_124),
                    )
                }
            } {
                CopyAssignable::copy_assign(
                    (&mut result).bind_lvalue(),
                    (first).bind_lvalue_const(),
                )
                .as_ptr();
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((&mut result).bind_rvalue(),));
    return;
}
pub unsafe fn accumulate_34(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut init: i32,
    mut op: FnPtr<fn(i64, LvalueRef<Const<Key>>) -> i32>,
) -> i32 {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                temporary!(__tmp_126: Key = ZeroInitialization::zero_init());
                init = {
                    temporary!(
                        __tmp_126,
                        Key::constructor_1(
                            &raw mut __tmp_126,
                            *((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                                as *mut i32)
                        )
                    );
                    op.call((init) as i64, LvalueRef::bind(&mut __tmp_126))
                }
            };
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return init;
}
pub unsafe fn allocator_allocate_58(
    self_: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Vec<libc::c_char> {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    return <CxxAllocator<Vec<libc::c_char>> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_59(
    self_: LvalueRef<CxxAllocator<*const libc::c_char>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut *const libc::c_char {
    let self_ = self_.as_ptr() as *mut CxxAllocator<*const libc::c_char>;
    return <CxxAllocator<*const libc::c_char> as Cpp17Allocator>::allocate(
        (self_).bind_lvalue(),
        n,
    );
}
pub unsafe fn allocator_allocate_60(
    self_: LvalueRef<CxxAllocator<Feet>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Feet {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Feet>;
    return <CxxAllocator<Feet> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_61(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_62(
    _a0: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Vec<libc::c_char>>() as u64) as usize;
}
pub unsafe fn allocator_max_size_63(
    _a0: LvalueRef<Const<CxxAllocator<*const libc::c_char>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<*const libc::c_char>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<*const libc::c_char>() as u64) as usize;
}
pub unsafe fn allocator_max_size_64(_a0: LvalueRef<Const<CxxAllocator<Feet>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Feet>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Feet>() as u64) as usize;
}
pub unsafe fn allocator_max_size_65(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_construct_66(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
    args: RvalueRef<Vec<libc::c_char>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *mut Vec<libc::c_char>;
    {
        let __p: *mut Vec<libc::c_char> = (object as *mut ::libc::c_void).cast();
        (__p).write(std::mem::replace(&mut (*args), vec![0]));
        __p
    };
}
pub unsafe fn allocator_construct_67(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *const Vec<libc::c_char>;
    {
        let __p: *mut Vec<libc::c_char> = (object as *mut ::libc::c_void).cast();
        (__p).write((*args).clone());
        __p
    };
}
pub unsafe fn allocator_construct_68(
    _a0: LvalueRef<CxxAllocator<*const libc::c_char>>,
    mut object: *mut *const libc::c_char,
    args: LvalueRef<Const<*const libc::c_char>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<*const libc::c_char>;
    let args = args.as_ptr() as *const *const libc::c_char;
    {
        let __p: *mut *const libc::c_char = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_69(
    _a0: LvalueRef<CxxAllocator<Feet>>,
    mut object: *mut Feet,
    args: LvalueRef<Const<Feet>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Feet>;
    let args = args.as_ptr() as *const Feet;
    {
        let __p: *mut Feet = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_70(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: LvalueRef<Const<i32>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_71(
    _a0: LvalueRef<CxxAllocator<*const libc::c_char>>,
    mut object: *mut *const libc::c_char,
    args: RvalueRef<*const libc::c_char>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<*const libc::c_char>;
    let args = args.as_ptr() as *mut *const libc::c_char;
    {
        let __p: *mut *const libc::c_char = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_72(
    _a0: LvalueRef<CxxAllocator<Feet>>,
    mut object: *mut Feet,
    args: RvalueRef<Feet>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Feet>;
    let args = args.as_ptr() as *mut Feet;
    {
        let __p: *mut Feet = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_73(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: RvalueRef<i32>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_74(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn allocator_destroy_75(
    _a0: LvalueRef<CxxAllocator<*const libc::c_char>>,
    mut object: *mut *const libc::c_char,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<*const libc::c_char>;
}
pub unsafe fn allocator_destroy_76(_a0: LvalueRef<CxxAllocator<Feet>>, mut object: *mut Feet) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Feet>;
}
pub unsafe fn allocator_destroy_77(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn type_info_of_5(mut name: *const libc::c_char) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: *mut Node_78 = *std::cell::LazyCell::force_mut(&mut *&raw mut first_79);
        'loop_: while !((node).is_null()) {
            'for_body: {
                if (libc::strcmp(
                    std_type_info::name(LvalueRef::bind(&raw const (*node).info)),
                    name,
                )) == (0)
                {
                    return LvalueRef::bind(&(*node).info);
                }
            }
            node = (*node).next;
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut first_79)) = {
        let __p: *mut Node_78 = Box::leak(Box::new(<Node_78>::zero_init()));
        {
            std_type_info::constructor_1(&raw mut (*__p).info, name);
            (&raw mut (*__p).next).write(*std::cell::LazyCell::force_mut(&mut *&raw mut first_79));
        };
        __p
    };
    return LvalueRef::bind(&(*(*std::cell::LazyCell::force_mut(&mut *&raw mut first_79))).info);
}
pub unsafe fn basic_string_convert_2(
    self_: LvalueRef<Const<Vec<libc::c_char>>>,
) -> std_basic_string_view_char__std_char_traits_char__ {
    let self_ = self_.as_ptr() as *const Vec<libc::c_char>;
    return {
        let mut __v: std_basic_string_view_char__std_char_traits_char__ =
            ZeroInitialization::zero_init();
        std_basic_string_view_char__std_char_traits_char__::constructor_3(
            &raw mut __v,
            (*self_).as_ptr(),
            (*self_).len() - 1,
        );
        __v
    };
}
pub unsafe fn char_traits_eq_24(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let a = a.as_ptr() as *const libc::c_char;
    let b = b.as_ptr() as *const libc::c_char;
    return ((*a) as i32) == ((*b) as i32);
}
pub unsafe fn char_traits_lt_23(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let a = a.as_ptr() as *const libc::c_char;
    let b = b.as_ptr() as *const libc::c_char;
    {
        return (((*a) as u8) as i32) < (((*b) as u8) as i32);
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Node_78 {
    pub info: std_type_info,
    pub next: *mut Node_78,
}
static mut first_79: std::cell::LazyCell<*mut Node_78> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
impl Swappable
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type IndirectionResult = LvalueRef<(Vec<libc::c_char>, i32)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Vec<libc::c_char>, i32)> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (Vec<libc::c_char>, i32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl
    Invocable<(
        LvalueRef<*const libc::c_char>,
        LvalueRef<*const libc::c_char>,
    )> for Less_4
{
    type InvocableResult = bool;
    unsafe fn invoke(
        f: LvalueRef<Self>,
        __args: (
            LvalueRef<*const libc::c_char>,
            LvalueRef<*const libc::c_char>,
        ),
    ) -> bool {
        let (args_1, args_2) = __args;
        let f = f.as_ptr() as *mut Self;
        let args_1 = args_1.as_ptr() as *mut *const libc::c_char;
        let args_2 = args_2.as_ptr() as *mut *const libc::c_char;
        {
            temporary!(__tmp_127: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_129: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_127 = {
                        let mut __tmp_128 = { *args_1 };
                        std::slice::from_raw_parts(
                            __tmp_128,
                            (0..).take_while(|&i| *(__tmp_128).add(i) != 0).count() + 1,
                        )
                        .to_vec()
                    }
                );
                temporary!(
                    __tmp_129 = {
                        let mut __tmp_130 = { *args_2 };
                        std::slice::from_raw_parts(
                            __tmp_130,
                            (0..).take_while(|&i| *(__tmp_130).add(i) != 0).count() + 1,
                        )
                        .to_vec()
                    }
                );
                Self::operator_call(
                    LvalueRef::bind(&raw const (*f)),
                    LvalueRef::bind(&mut __tmp_127),
                    LvalueRef::bind(&mut __tmp_129),
                )
            }
        }
    }
}
impl
    Invocable<(
        LvalueRef<*const libc::c_char>,
        LvalueRef<*const libc::c_char>,
    )> for std_function_bool__std_basic_string_char___std_basic_string_char___
{
    type InvocableResult = bool;
    unsafe fn invoke(
        f: LvalueRef<Self>,
        __args: (
            LvalueRef<*const libc::c_char>,
            LvalueRef<*const libc::c_char>,
        ),
    ) -> bool {
        let (args_1, args_2) = __args;
        let f = f.as_ptr() as *mut Self;
        let args_1 = args_1.as_ptr() as *mut *const libc::c_char;
        let args_2 = args_2.as_ptr() as *mut *const libc::c_char;
        {
            temporary!(__tmp_131: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_133: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_131 = {
                        let mut __tmp_132 = { *args_1 };
                        std::slice::from_raw_parts(
                            __tmp_132,
                            (0..).take_while(|&i| *(__tmp_132).add(i) != 0).count() + 1,
                        )
                        .to_vec()
                    }
                );
                temporary!(
                    __tmp_133 = {
                        let mut __tmp_134 = { *args_2 };
                        std::slice::from_raw_parts(
                            __tmp_134,
                            (0..).take_while(|&i| *(__tmp_134).add(i) != 0).count() + 1,
                        )
                        .to_vec()
                    }
                );
                Self::operator_call(
                    LvalueRef::bind(&raw const (*f)),
                    ParameterObject::bind(&mut __tmp_131),
                    ParameterObject::bind(&mut __tmp_133),
                )
            }
        }
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Feet {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for Feet {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl CopyAssignable for std_function_bool__std_basic_string_char___std_basic_string_char___ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_function_bool__std_basic_string_char___std_basic_string_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_function_bool__std_basic_string_char___std_basic_string_char___ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_function_bool__std_basic_string_char___std_basic_string_char___::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_function_unsigned_long__const_char_ptr__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_unsigned_long__const_char_ptr__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_unsigned_long__const_char_ptr__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_unsigned_long__const_char_ptr__::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
