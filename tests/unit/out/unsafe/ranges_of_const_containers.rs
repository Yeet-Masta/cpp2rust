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
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_Value__false__ {
    base_: std___cpp2rust_list_iterator_Value__false_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_Value__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_Value__false__ {
    type DifferenceType = isize;
    type ValueType = Value_;
    type Pointer = *mut Value_;
    type Reference = LvalueRef<Value_>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_Value__true__ {
    base_: std___cpp2rust_list_iterator_Value__true_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_Value__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_Value__true__ {
    type DifferenceType = isize;
    type ValueType = Value_;
    type Pointer = *const Value_;
    type Reference = LvalueRef<Const<Value_>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____
{
    base_: RandomAccessIterator<Value_>,
}
impl std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____ { pub unsafe fn constructor_2(this: *mut Self, base: ParameterObject<RandomAccessIterator<Value_> >, ) { let base =  base.as_ptr() as *mut RandomAccessIterator<Value_>  ; Constructor::construct( &raw mut (*this).base_ , ((base ).bind_rvalue(),)) ;
} pub unsafe fn base ( this: LvalueRef<Const<Self>> , __return: *mut RandomAccessIterator<Value_> , ) { let this =  this.as_ptr() as *const std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____  ; Constructor::construct( __return , ((& ( * this ) . base_ ).bind_lvalue_const(),)) ;
return ;
;
} pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> RvalueRef<Value_ > { let this =  this.as_ptr() as *const std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____  ; return RvalueRef ::bind ( & mut ( * ((Indirection::indirection((& ( * this ) . base_ ).bind_lvalue_const())).as_ptr() as *mut Value_ ) ) ) ;
} pub unsafe fn operator_inc_9 ( this: LvalueRef<Self> , ) -> LvalueRef<std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____ > { let this =  this.as_ptr() as *mut std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____  ; PrefixIncrement::prefix_increment((& mut ( * this ) . base_ ).bind_lvalue()).as_ptr() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_10 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____ { let this =  this.as_ptr() as *mut std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____  ; let mut old : std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____ = ( * this ) .clone() ;
;
;
PrefixIncrement::prefix_increment((& mut ( * this ) . base_ ).bind_lvalue()).as_ptr() ;
return old .clone() ;
} pub unsafe fn operator_dec_11 ( this: LvalueRef<Self> , ) -> LvalueRef<std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____ > { let this =  this.as_ptr() as *mut std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____  ; PrefixDecrement::prefix_decrement((& mut ( * this ) . base_ ).bind_lvalue()).as_ptr() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_add_assign ( this: LvalueRef<Self> , mut n : isize , ) -> LvalueRef<std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____ > { let this =  this.as_ptr() as *mut std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____  ; AdditionAssignment::addition_assignment((& mut ( * this ) . base_ ).bind_lvalue(), (&(n )).bind_lvalue_const()).as_ptr() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____ { type DifferenceType = isize ; type ValueType = Value_ ; type Pointer = RandomAccessIterator<Value_> ; type Reference = RvalueRef<Value_ >; type IteratorCategory = RandomAccessIteratorTag ; }
pub unsafe fn operator_eq_0(
    a: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____ >>,
    b: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____ >>,
) -> bool {
    let a =  a.as_ptr() as *const std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____  ;
    let b =  b.as_ptr() as *const std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____  ;
    return {
        temporary!(__tmp_0: RandomAccessIterator<Value_> = ZeroInitialization::zero_init());
        temporary!(__tmp_1: RandomAccessIterator<Value_> = ZeroInitialization::zero_init());
        Cpp17EqualityComparable::is_equal((temporary!(__tmp_0, std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_0 , ) )).bind_lvalue_const(), (temporary!(__tmp_1, std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_1 , ) )).bind_lvalue_const())
    };
}
pub unsafe fn operator_ne_1(
    a: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____ >>,
    b: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____ >>,
) -> bool {
    let a =  a.as_ptr() as *const std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____  ;
    let b =  b.as_ptr() as *const std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____  ;
    return {
        temporary!(__tmp_2: RandomAccessIterator<Value_> = ZeroInitialization::zero_init());
        temporary!(__tmp_3: RandomAccessIterator<Value_> = ZeroInitialization::zero_init());
        ! (   Cpp17EqualityComparable::is_equal((temporary!(__tmp_2, std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_2 , ) )).bind_lvalue_const(), (temporary!(__tmp_3, std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_3 , ) )).bind_lvalue_const())   )
    };
}
pub unsafe fn operator_sub_2(
    a: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____ >>,
    b: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____ >>,
) -> isize {
    let a =  a.as_ptr() as *const std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____  ;
    let b =  b.as_ptr() as *const std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____  ;
    return {
        temporary!(__tmp_5: RandomAccessIterator<Value_> = ZeroInitialization::zero_init());
        temporary!(__tmp_7: RandomAccessIterator<Value_> = ZeroInitialization::zero_init());
        match ( temporary!(__tmp_5, std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_5 , ) ) as *const RandomAccessIterator<Value_>  ,  temporary!(__tmp_7, std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_7 , ) ) as *const RandomAccessIterator<Value_>  ,) { (__tmp_4, __tmp_6,) => { {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (__tmp_4 ).bind_lvalue_const(), (__tmp_6 ).bind_lvalue_const()); __r} } }
    };
}pub unsafe fn make_move_iterator_3 ( it : ParameterObject<RandomAccessIterator<Value_> > , ) -> std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____{
    let it = it.as_ptr() as *mut RandomAccessIterator<Value_>;
    {
        temporary!(__tmp_8: RandomAccessIterator<Value_> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____  = ZeroInitialization::zero_init();
            std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_8, Constructor::construct( &raw mut __tmp_8 , ((it ).bind_rvalue(),)) )) ) ;
            __v
        };
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: EmptyObject,
}
pub unsafe fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<Value_>>>,
    args: LvalueRef<Const<Value_>>,
) -> *mut std___cpp2rust_list_node_Value_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Value_>;
    let args = args.as_ptr() as *const Value_;
    {
        return {
            let __p: *mut std___cpp2rust_list_node_Value_ =
                Box::leak(Box::new(<std___cpp2rust_list_node_Value_>::zero_init()));
            std___cpp2rust_list_node_Value_::constructor_1_1(__p, LvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_5(
    allocator: LvalueRef<Const<CxxAllocator<Value_>>>,
    mut object: *mut std___cpp2rust_list_node_Value_,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Value_>;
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_link {
    pub next: *mut std___cpp2rust_list_link,
    pub previous: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_link {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_list_link {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_list_link {
                next: std::ptr::null_mut(),
                previous: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_list_node_Value_ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<Value_>>) {
        let args = args.as_ptr() as *const Value_;
        (&raw mut (*this).__base).write(<std___cpp2rust_list_link>::default());
        Value_::constructor_2(&raw mut (*this).value, LvalueRef::bind(args));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_list_node_Value_ {
    pub __base: std___cpp2rust_list_link,
    pub value: Value_,
}
impl std___cpp2rust_list_node_Value_ {
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_list_node_Value_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_list_node_Value_;
        (&raw mut (*this).__base).write((*_a0).__base);
        Value_::constructor_2(&raw mut (*this).value, LvalueRef::bind(&(*_a0).value));
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std___cpp2rust_list_node_Value_>) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_list_node_Value_;
        (&raw mut (*this).__base).write((*_a0).__base);
        Value_::constructor_3(&raw mut (*this).value, RvalueRef::bind(&mut (*_a0).value));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_iterator_Value__false_ {
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_Value__false_ {
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_list_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Value_> {
        let this = this.as_ptr() as *const std___cpp2rust_list_iterator_Value__false_;
        return LvalueRef::bind(
            &mut (*(derived_ptr!((*this).__link_, std___cpp2rust_list_node_Value_, __base)
                as *mut std___cpp2rust_list_node_Value_))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_Value__false_> {
        let this = this.as_ptr() as *mut std___cpp2rust_list_iterator_Value__false_;
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_list_iterator_Value__false_ {
        let this = this.as_ptr() as *mut std___cpp2rust_list_iterator_Value__false_;
        let mut old: std___cpp2rust_list_iterator_Value__false_ = *this;
        (*this).__link_ = (*(*this).__link_).next;
        return old;
    }
    pub unsafe fn operator_dec_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_Value__false_> {
        let this = this.as_ptr() as *mut std___cpp2rust_list_iterator_Value__false_;
        (*this).__link_ = (*(*this).__link_).previous;
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_Value__false_ {
    type DifferenceType = isize;
    type ValueType = Value_;
    type Pointer = *mut Value_;
    type Reference = LvalueRef<Value_>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl std___cpp2rust_list_iterator_Value__true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_list_iterator_Value__false_>>,
    ) {
        let other = other.as_ptr() as *const std___cpp2rust_list_iterator_Value__false_;
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_iterator_Value__true_ {
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_Value__true_ {}
impl IteratorTraits for std___cpp2rust_list_iterator_Value__true_ {
    type DifferenceType = isize;
    type ValueType = Value_;
    type Pointer = *const Value_;
    type Reference = LvalueRef<Const<Value_>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_eq_7(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_Value__false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_Value__false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_list_iterator_Value__false_;
    let b = b.as_ptr() as *const std___cpp2rust_list_iterator_Value__false_;
    return ((*a).__link_) == ((*b).__link_);
}
pub unsafe fn operator_ne_8(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_Value__false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_Value__false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_list_iterator_Value__false_;
    let b = b.as_ptr() as *const std___cpp2rust_list_iterator_Value__false_;
    return ((*a).__link_) != ((*b).__link_);
}
impl std_list_Value__std_allocator_Value__ {
    pub unsafe fn constructor_5_1(
        this: *mut Self,
        first: ParameterObject<RandomAccessIterator<Value_>>,
        last: ParameterObject<RandomAccessIterator<Value_>>,
        allocator: LvalueRef<Const<CxxAllocator<Value_>>>,
    ) {
        let first = first.as_ptr() as *mut RandomAccessIterator<Value_>;
        let last = last.as_ptr() as *mut RandomAccessIterator<Value_>;
        let allocator = allocator.as_ptr() as *const CxxAllocator<Value_>;
        (&raw mut (*this).end_).write(Box::leak(Box::<std___cpp2rust_list_link>::new(
            <std___cpp2rust_list_link>::default(),
        )) as *mut std___cpp2rust_list_link);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(Default::default());
        std_list_Value__std_allocator_Value__::__reset(LvalueRef::bind(this));
        {
            temporary!(__tmp_9: std___cpp2rust_list_iterator_Value__false_ = ZeroInitialization::zero_init());
            temporary!(__tmp_10: RandomAccessIterator<Value_> = ZeroInitialization::zero_init());
            temporary!(__tmp_11: RandomAccessIterator<Value_> = ZeroInitialization::zero_init());
            {
                let __object = this;
                let _position: std___cpp2rust_list_iterator_Value__true_ = {
                    let mut __v: std___cpp2rust_list_iterator_Value__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_list_iterator_Value__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_9 = std_list_Value__std_allocator_Value__::end_22(
                                LvalueRef::bind(this),
                            )
                        )),
                    );
                    __v
                };
                temporary!(
                    __tmp_10,
                    Constructor::construct(&raw mut __tmp_10, ((first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_11,
                    Constructor::construct(&raw mut __tmp_11, ((last).bind_lvalue_const(),))
                );
                std_list_Value__std_allocator_Value__::insert_52_class___gnu_cxx___normal_iterator_const_struct_Value_ptr__class_std_vector_struct_Value____0 ( LvalueRef::bind(__object) , _position , ParameterObject::bind(& mut __tmp_10) , ParameterObject::bind(& mut __tmp_11) , )
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_list_Value__std_allocator_Value__ {
    end_: *mut std___cpp2rust_list_link,
    size_: usize,
    allocator_: CxxAllocator<Value_>,
}
impl std_list_Value__std_allocator_Value__ {
    pub unsafe fn begin_19(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_Value__false_ {
        let this = this.as_ptr() as *mut std_list_Value__std_allocator_Value__;
        return {
            let mut __v: std___cpp2rust_list_iterator_Value__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_Value__false_::constructor_2(
                &raw mut __v,
                (*(*this).end_).next,
            );
            __v
        };
    }
    pub unsafe fn end_22(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_Value__false_ {
        let this = this.as_ptr() as *mut std_list_Value__std_allocator_Value__;
        return {
            let mut __v: std___cpp2rust_list_iterator_Value__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_Value__false_::constructor_2(&raw mut __v, (*this).end_);
            __v
        };
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_list_Value__std_allocator_Value__;
        let mut link: *mut std___cpp2rust_list_link = (*(*this).end_).next;
        'loop_: while (link) != ((*this).end_) {
            let mut next: *mut std___cpp2rust_list_link = (*link).next;
            std_list_Value__std_allocator_Value__::__delete(
                LvalueRef::bind(this),
                derived_ptr!(link, std___cpp2rust_list_node_Value_, __base)
                    as *mut std___cpp2rust_list_node_Value_,
            );
            link = next;
        }
        std_list_Value__std_allocator_Value__::__reset(LvalueRef::bind(this));
    }
    unsafe fn __delete(this: LvalueRef<Self>, mut node: *mut std___cpp2rust_list_node_Value_) {
        let this = this.as_ptr() as *mut std_list_Value__std_allocator_Value__;
        __cpp2rust_delete_5(LvalueRef::bind(&(*this).allocator_), node);
    }
    unsafe fn __reset(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_list_Value__std_allocator_Value__;
        (*(*this).end_).next = (*this).end_;
        (*(*this).end_).previous = (*this).end_;
        (*this).size_ = 0_usize;
    }
    unsafe fn __link(
        this: LvalueRef<Self>,
        mut next: *mut std___cpp2rust_list_link,
        mut link: *mut std___cpp2rust_list_link,
    ) -> std___cpp2rust_list_iterator_Value__false_ {
        let this = this.as_ptr() as *mut std_list_Value__std_allocator_Value__;
        (*link).next = next;
        (*link).previous = (*next).previous;
        (*(*next).previous).next = link;
        (*next).previous = link;
        (*this).size_.prefix_inc();
        return {
            let mut __v: std___cpp2rust_list_iterator_Value__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_Value__false_::constructor_2(&raw mut __v, link);
            __v
        };
    }
    pub unsafe fn insert_52_class___gnu_cxx___normal_iterator_const_struct_Value_ptr__class_std_vector_struct_Value____0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_Value__true_,
        first: ParameterObject<RandomAccessIterator<Value_>>,
        last: ParameterObject<RandomAccessIterator<Value_>>,
    ) -> std___cpp2rust_list_iterator_Value__false_ {
        let first = first.as_ptr() as *mut RandomAccessIterator<Value_>;
        let last = last.as_ptr() as *mut RandomAccessIterator<Value_>;
        let this = this.as_ptr() as *mut std_list_Value__std_allocator_Value__;
        let mut before: *mut std___cpp2rust_list_link = (*position.__link_).previous;
        'loop_: while NotEqualComparable::is_not_equal(
            (first).bind_lvalue_const(),
            (last).bind_lvalue_const(),
        ) {
            {
                let __object = this;
                let _link: *mut std___cpp2rust_list_link = base_ptr!(
                    std_list_Value__std_allocator_Value__::__new_75_const_struct_Value_ref(
                        LvalueRef::bind(this),
                        LvalueRef::bind(
                            &(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                                as *const Value_))
                        ),
                    ),
                    __base
                )
                    as *mut std___cpp2rust_list_link;
                std_list_Value__std_allocator_Value__::__link(
                    LvalueRef::bind(__object),
                    position.__link_,
                    _link,
                )
            };
            PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
        }
        return {
            let mut __v: std___cpp2rust_list_iterator_Value__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_Value__false_::constructor_2(&raw mut __v, (*before).next);
            __v
        };
    }
    unsafe fn __new_75_const_struct_Value_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<Value_>>,
    ) -> *mut std___cpp2rust_list_node_Value_ {
        let this = this.as_ptr() as *mut std_list_Value__std_allocator_Value__;
        let args = args.as_ptr() as *const Value_;
        return __cpp2rust_new_node_4(LvalueRef::bind(&(*this).allocator_), LvalueRef::bind(args));
    }
}
impl Destructible for std_list_Value__std_allocator_Value__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_list_Value__std_allocator_Value__;
        std_list_Value__std_allocator_Value__::clear(LvalueRef::bind(this));
        {
            let __p = (*this).end_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Value_ {
    pub text: Vec<libc::c_char>,
}
impl Value_ {
    pub unsafe fn constructor_1(this: *mut Self, mut d: f64) {
        (&raw mut (*this).text).write(
            libcc2rs::format_c(b"%f", &[VaArg::Double((d) as f64)])
                .into_iter()
                .map(|__b| __b as libc::c_char)
                .chain([0])
                .collect::<Vec<_>>(),
        );
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Value_>>) {
        let o = o.as_ptr() as *const Value_;
        (&raw mut (*this).text).write({
            let mut __tmp2 = ((*o).text).clone();
            __tmp2.pop();
            __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                c"c".as_ptr(),
                (0..).position(|i| *(c"c".as_ptr()).add(i) == 0).unwrap(),
            ));
            __tmp2.push(0);
            __tmp2
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<Value_>) {
        let o = o.as_ptr() as *mut Value_;
        (&raw mut (*this).text).write(std::mem::replace(&mut (*o).text, vec![0]));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Wrap {
    pub ref_: *const Value_,
}
impl Wrap {
    pub unsafe fn to_Value_(this: LvalueRef<Const<Self>>, __return: *mut Value_) {
        let this = this.as_ptr() as *const Wrap;
        Value_::constructor_2(__return, LvalueRef::bind((*this).ref_));
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Path {
    pub parts: CxxVector<Value_>,
}
impl Path {
    pub unsafe fn append(this: LvalueRef<Self>, o: LvalueRef<Const<Path>>) {
        let this = this.as_ptr() as *mut Path;
        let o = o.as_ptr() as *const Path;
        CxxVector::insert_iterators(
            (&mut (*this).parts).bind_lvalue(),
            (&mut (((*this).parts).end())).bind_parameter_object(),
            (&mut (((*o).parts).begin())).bind_parameter_object(),
            (&mut (((*o).parts).end())).bind_parameter_object(),
        );
    }
    pub unsafe fn prepend(this: LvalueRef<Self>, o: RvalueRef<Path>) {
        let this = this.as_ptr() as *mut Path;
        let o = o.as_ptr() as *mut Path;
        {
            temporary!(__tmp_12: RandomAccessIterator<Value_> = ZeroInitialization::zero_init());
            temporary!(__tmp_13: RandomAccessIterator<Value_> = ZeroInitialization::zero_init());
            temporary!(__tmp_14: RandomAccessIterator<Value_> = ZeroInitialization::zero_init());
            CxxVector::insert_iterators(
                (&mut (*this).parts).bind_lvalue(),
                (temporary!(
                    __tmp_12,
                    Constructor::construct(
                        &raw mut __tmp_12,
                        ((&mut (((*this).parts).begin())).bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (&mut ({
                    temporary!(__tmp_13 = ((*o).parts).begin());
                    make_move_iterator_3(ParameterObject::bind(&mut __tmp_13))
                }))
                    .bind_parameter_object(),
                (&mut ({
                    temporary!(__tmp_14 = ((*o).parts).end());
                    make_move_iterator_3(ParameterObject::bind(&mut __tmp_14))
                }))
                    .bind_parameter_object(),
            )
        };
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Path>>) {
        let _a0 = _a0.as_ptr() as *const Path;
        Constructor::construct(
            &raw mut (*this).parts,
            ((&(*_a0).parts).bind_lvalue_const(),),
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Path>) {
        let _a0 = _a0.as_ptr() as *mut Path;
        Constructor::construct(&raw mut (*this).parts, ((&mut (*_a0).parts).bind_rvalue(),));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct(&raw mut (*this).parts, ());
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(numbers, CxxVector<f64>, |numbers| Constructor::construct(
        numbers,
        (
            (&mut (CxxInitializerList::new(&mut ([1_f64, 2_f64,]) as *const f64, 2)))
                .bind_parameter_object(),
        )
    ));
    object!(from, CxxVector<Value_>, |from| {
        temporary!(__tmp_15: RandomAccessIterator<f64> = ZeroInitialization::zero_init());
        temporary!(__tmp_16: RandomAccessIterator<f64> = ZeroInitialization::zero_init());
        {
            Constructor::construct(from, ());
            let mut __pos = (*(from)).end();
            CxxVector::<Value_, CxxAllocator<Value_>>::insert_iterators(
                (from).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_15 = (numbers).begin())).bind_parameter_object(),
                (temporary!(__tmp_16 = (numbers).end())).bind_parameter_object(),
            );
        }
    });
    object!(copy, CxxVector<Value_>, |copy| {
        temporary!(__tmp_17: RandomAccessIterator<Value_> = ZeroInitialization::zero_init());
        temporary!(__tmp_18: RandomAccessIterator<Value_> = ZeroInitialization::zero_init());
        {
            Constructor::construct(copy, ());
            let mut __pos = (*(copy)).end();
            CxxVector::<Value_, CxxAllocator<Value_>>::insert_iterators(
                (copy).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_17 = (from).begin())).bind_parameter_object(),
                (temporary!(__tmp_18 = (from).end())).bind_parameter_object(),
            );
        }
    });
    object!(again, CxxVector<Value_>, |again| {
        temporary!(__tmp_19: RandomAccessIterator<Value_> = ZeroInitialization::zero_init());
        temporary!(__tmp_20: RandomAccessIterator<Value_> = ZeroInitialization::zero_init());
        {
            Constructor::construct(again, ());
            let mut __pos = (*(again)).end();
            CxxVector::<Value_, CxxAllocator<Value_>>::insert_iterators(
                (again).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_19 = (copy).begin())).bind_parameter_object(),
                (temporary!(__tmp_20 = (copy).end())).bind_parameter_object(),
            );
        }
    });
    object!(c2, CxxVector<Value_>, |c2| {
        temporary!(__tmp_21: RandomAccessIterator<Value_> = ZeroInitialization::zero_init());
        temporary!(__tmp_22: RandomAccessIterator<Value_> = ZeroInitialization::zero_init());
        {
            Constructor::construct(c2, ());
            let mut __pos = (*(c2)).end();
            CxxVector::<Value_, CxxAllocator<Value_>>::insert_iterators(
                (c2).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_21 = (copy).begin())).bind_parameter_object(),
                (temporary!(__tmp_22 = (copy).end())).bind_parameter_object(),
            );
        }
    });
    object!(wraps, CxxVector<Wrap>, |wraps| Constructor::construct(
        wraps,
        ((&mut (CxxInitializerList::new(
            &mut ([
                Wrap {
                    ref_: &(*(from).element(0_usize)),
                },
                Wrap {
                    ref_: &(*(from).element(1_usize)),
                },
            ]) as *const Wrap,
            2
        )))
            .bind_parameter_object(),)
    ));
    object!(unwrapped, CxxVector<Value_>, |unwrapped| {
        temporary!(__tmp_23: RandomAccessIterator<Wrap> = ZeroInitialization::zero_init());
        temporary!(__tmp_24: RandomAccessIterator<Wrap> = ZeroInitialization::zero_init());
        temporary!(__tmp_25: CxxAllocator<Value_> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_23 = (wraps).begin());
            temporary!(__tmp_24 = (wraps).end());
            temporary!(__tmp_25 = CxxAllocator::zero_init());
            vector_construct_values_9(
                unwrapped,
                ParameterObject::bind(&mut __tmp_23),
                ParameterObject::bind(&mut __tmp_24),
                LvalueRef::bind(&mut __tmp_25),
            )
        }
    });
    object!(p, Path::constructor_1());
    object!(q, Path::constructor_1());
    {
        temporary!(__tmp_26: Value_ = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut p.parts).bind_lvalue(),
            (temporary!(__tmp_26, Value_::constructor_1(&raw mut __tmp_26, 3_f64))).bind_rvalue(),
        )
    };
    Path::append(LvalueRef::bind(&raw mut q), LvalueRef::bind(&p));
    Path::append(LvalueRef::bind(&raw mut q), LvalueRef::bind(&p));
    Path::prepend(LvalueRef::bind(&raw mut q), RvalueRef::bind(&mut p));
    object!(l, std_list_Value__std_allocator_Value__, |l| {
        temporary!(__tmp_27: RandomAccessIterator<Value_> = ZeroInitialization::zero_init());
        temporary!(__tmp_28: RandomAccessIterator<Value_> = ZeroInitialization::zero_init());
        temporary!(__tmp_29: CxxAllocator<Value_> = ZeroInitialization::zero_init());
        std_list_Value__std_allocator_Value__::constructor_5_1(
            l,
            ParameterObject::bind(temporary!(__tmp_27 = (copy).begin())),
            ParameterObject::bind(temporary!(__tmp_28 = (copy).end())),
            LvalueRef::bind(temporary!(__tmp_29 = CxxAllocator::zero_init())),
        )
    });
    object!(assigned, CxxVector<Value_>, |assigned| {
        Constructor::construct(assigned, ())
    });
    CxxVector::assign_iterators(
        (&mut assigned).bind_lvalue(),
        (&mut ((copy).begin())).bind_parameter_object(),
        (&mut ((copy).end())).bind_parameter_object(),
    );
    CxxVector::assign_iterators(
        (&mut assigned).bind_lvalue(),
        (&mut (std_list_Value__std_allocator_Value__::begin_19(LvalueRef::bind(&raw mut l))))
            .bind_parameter_object(),
        (&mut (std_list_Value__std_allocator_Value__::end_22(LvalueRef::bind(&raw mut l))))
            .bind_parameter_object(),
    );
    {
        temporary!(__tmp_31: [ *mut CxxVector<Value_> ; 6] = ZeroInitialization::zero_init());
        temporary!(__tmp_30: CxxInitializerList<*mut CxxVector<Value_>> = ZeroInitialization::zero_init());
        let __range1: *mut CxxInitializerList<*mut CxxVector<Value_>> = temporary!(
            __tmp_30 = CxxInitializerList::new(
                temporary!(
                    __tmp_31 = [
                        &mut from as *mut CxxVector<Value_>,
                        &mut again as *mut CxxVector<Value_>,
                        &mut c2 as *mut CxxVector<Value_>,
                        &mut unwrapped as *mut CxxVector<Value_>,
                        &mut q.parts as *mut CxxVector<Value_>,
                        &mut assigned as *mut CxxVector<Value_>,
                    ]
                ) as *const *mut CxxVector<Value_>,
                6
            )
        );
        let mut __begin1: *const *mut CxxVector<Value_> = (*__range1).begin();
        let mut __end1: *const *mut CxxVector<Value_> = (*__range1).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut v: *mut CxxVector<Value_> = *__begin1;
            {
                let mut __begin2: RandomAccessIterator<Value_> = (*v).begin();
                let mut __end2: RandomAccessIterator<Value_> = (*v).end();
                'loop_: for _ in Iterator::new(
                    (&mut __begin2).bind_lvalue(),
                    (&mut __end2).bind_lvalue_const(),
                ) {
                    let e: *mut Value_ =
                        &mut (*((Indirection::indirection((&mut __begin2).bind_lvalue_const()))
                            .as_ptr() as *mut Value_));
                    libc::printf(c"%s ".as_ptr() as *const libc::c_char, ((*e).text).as_ptr());
                }
            }
            libc::printf(c"\n".as_ptr() as *const libc::c_char);
        }
    }
    0
}
pub unsafe fn distance_between_10(
    first: ParameterObject<RandomAccessIterator<Wrap>>,
    last: ParameterObject<RandomAccessIterator<Wrap>>,
    mut _a2: RandomAccessIteratorTag,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<Wrap>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Wrap>;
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
pub unsafe fn distance_11(
    first: ParameterObject<RandomAccessIterator<Wrap>>,
    last: ParameterObject<RandomAccessIterator<Wrap>>,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<Wrap>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Wrap>;
    {
        temporary!(__tmp_32: RandomAccessIterator<Wrap> = ZeroInitialization::zero_init());
        temporary!(__tmp_33: RandomAccessIterator<Wrap> = ZeroInitialization::zero_init());
        return {
            temporary!(
                __tmp_32,
                Constructor::construct(&raw mut __tmp_32, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_33,
                Constructor::construct(&raw mut __tmp_33, ((last).bind_lvalue_const(),))
            );
            distance_between_10(
                ParameterObject::bind(&mut __tmp_32),
                ParameterObject::bind(&mut __tmp_33),
                RandomAccessIteratorTag,
            )
        };
    };
}
pub unsafe fn allocator_allocate_12(
    self_: LvalueRef<CxxAllocator<Value_>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Value_ {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Value_>;
    return <CxxAllocator<Value_> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_13(
    self_: LvalueRef<CxxAllocator<f64>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut f64 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<f64>;
    return <CxxAllocator<f64> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_14(
    self_: LvalueRef<CxxAllocator<Wrap>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Wrap {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Wrap>;
    return <CxxAllocator<Wrap> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_15(_a0: LvalueRef<Const<CxxAllocator<Value_>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Value_>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Value_>() as u64) as usize;
}
pub unsafe fn allocator_max_size_16(_a0: LvalueRef<Const<CxxAllocator<f64>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<f64>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<f64>() as u64) as usize;
}
pub unsafe fn allocator_max_size_17(_a0: LvalueRef<Const<CxxAllocator<Wrap>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Wrap>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Wrap>() as u64) as usize;
}
pub unsafe fn allocator_construct_18(
    _a0: LvalueRef<CxxAllocator<Value_>>,
    mut object: *mut Value_,
    args: LvalueRef<Const<Value_>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Value_>;
    let args = args.as_ptr() as *const Value_;
    {
        let __p: *mut Value_ = (object as *mut ::libc::c_void).cast();
        Value_::constructor_2(__p, LvalueRef::bind(args));
        __p
    };
}
pub unsafe fn allocator_construct_19(
    _a0: LvalueRef<CxxAllocator<Value_>>,
    mut object: *mut Value_,
    args: RvalueRef<Value_>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Value_>;
    let args = args.as_ptr() as *mut Value_;
    {
        let __p: *mut Value_ = (object as *mut ::libc::c_void).cast();
        Value_::constructor_3(__p, RvalueRef::bind(args));
        __p
    };
}
pub unsafe fn allocator_construct_20(
    _a0: LvalueRef<CxxAllocator<Value_>>,
    mut object: *mut Value_,
    args: LvalueRef<Const<f64>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Value_>;
    let args = args.as_ptr() as *const f64;
    {
        let __p: *mut Value_ = (object as *mut ::libc::c_void).cast();
        Value_::constructor_1(__p, *args);
        __p
    };
}
pub unsafe fn allocator_construct_21(
    _a0: LvalueRef<CxxAllocator<Value_>>,
    mut object: *mut Value_,
    args: LvalueRef<Value_>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Value_>;
    let args = args.as_ptr() as *mut Value_;
    {
        let __p: *mut Value_ = (object as *mut ::libc::c_void).cast();
        Value_::constructor_2(__p, LvalueRef::bind(args));
        __p
    };
}
pub unsafe fn allocator_construct_22(
    _a0: LvalueRef<CxxAllocator<Value_>>,
    mut object: *mut Value_,
    args: LvalueRef<Wrap>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Value_>;
    let args = args.as_ptr() as *mut Wrap;
    {
        let __p: *mut Value_ = (object as *mut ::libc::c_void).cast();
        Wrap::to_Value_(LvalueRef::bind(&raw const (*args)), __p);
        __p
    };
}
pub unsafe fn allocator_construct_23(
    _a0: LvalueRef<CxxAllocator<f64>>,
    mut object: *mut f64,
    args: LvalueRef<Const<f64>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<f64>;
    let args = args.as_ptr() as *const f64;
    {
        let __p: *mut f64 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_24(
    _a0: LvalueRef<CxxAllocator<Wrap>>,
    mut object: *mut Wrap,
    args: LvalueRef<Const<Wrap>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Wrap>;
    let args = args.as_ptr() as *const Wrap;
    {
        let __p: *mut Wrap = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_25(
    _a0: LvalueRef<CxxAllocator<f64>>,
    mut object: *mut f64,
    args: RvalueRef<f64>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<f64>;
    let args = args.as_ptr() as *mut f64;
    {
        let __p: *mut f64 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_26(
    _a0: LvalueRef<CxxAllocator<Wrap>>,
    mut object: *mut Wrap,
    args: RvalueRef<Wrap>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Wrap>;
    let args = args.as_ptr() as *mut Wrap;
    {
        let __p: *mut Wrap = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_27(_a0: LvalueRef<CxxAllocator<Value_>>, mut object: *mut Value_) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Value_>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn allocator_destroy_28(_a0: LvalueRef<CxxAllocator<f64>>, mut object: *mut f64) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<f64>;
}
pub unsafe fn allocator_destroy_29(_a0: LvalueRef<CxxAllocator<Wrap>>, mut object: *mut Wrap) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Wrap>;
}
pub unsafe fn allocator_operator_EqualEqual_30(
    _a0: LvalueRef<Const<CxxAllocator<Value_>>>,
    _a1: LvalueRef<Const<CxxAllocator<Value_>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Value_>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<Value_>;
    return true;
}
pub unsafe fn vector_reserve_range_31(
    self_: LvalueRef<CxxVector<Value_>>,
    first: LvalueRef<Const<RandomAccessIterator<Wrap>>>,
    last: LvalueRef<Const<RandomAccessIterator<Wrap>>>,
    mut _a3: ForwardIteratorTag,
) {
    let self_ = self_.as_ptr() as *mut CxxVector<Value_>;
    let first = first.as_ptr() as *const RandomAccessIterator<Wrap>;
    let last = last.as_ptr() as *const RandomAccessIterator<Wrap>;
    {
        temporary!(__tmp_34: RandomAccessIterator<Wrap> = ZeroInitialization::zero_init());
        temporary!(__tmp_35: RandomAccessIterator<Wrap> = ZeroInitialization::zero_init());
        CxxVector::reserve(
            (self_).bind_lvalue(),
            ({
                temporary!(
                    __tmp_34,
                    Constructor::construct(&raw mut __tmp_34, ((first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_35,
                    Constructor::construct(&raw mut __tmp_35, ((last).bind_lvalue_const(),))
                );
                distance_11(
                    ParameterObject::bind(&mut __tmp_34),
                    ParameterObject::bind(&mut __tmp_35),
                )
            }) as usize,
        )
    };
}
pub unsafe fn vector_construct_values_9(
    __return: *mut CxxVector<Value_>,
    first: ParameterObject<RandomAccessIterator<Wrap>>,
    last: ParameterObject<RandomAccessIterator<Wrap>>,
    allocator: LvalueRef<Const<CxxAllocator<Value_>>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Wrap>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Wrap>;
    let allocator = allocator.as_ptr() as *const CxxAllocator<Value_>;
    object!(result, CxxVector<Value_>, |result| Constructor::construct(
        result,
        ((allocator).bind_lvalue_const(),)
    ));
    vector_reserve_range_31(
        LvalueRef::bind(&mut result),
        LvalueRef::bind(first),
        LvalueRef::bind(last),
        ForwardIteratorTag,
    );
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            &mut *CxxVector::emplace_back(
                (&mut result).bind_lvalue(),
                (<LvalueRef<Wrap>>::bind(
                    &mut (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                        as *mut Wrap)),
                ),),
            );
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((&mut result).bind_rvalue(),));
    return;
}
impl AssignableFrom<LvalueRef<Const<Self>>> for Value_ {
    unsafe fn assign_from(lhs: LvalueRef<Self>, rhs: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        let lhs = lhs.as_ptr() as *mut Self;
        let rhs = rhs.as_ptr() as *const Self;
        LvalueRef::bind(&mut (*((assign!((*lhs) = *rhs)).as_ptr() as *mut Self)))
    }
}
impl AssignableFrom<LvalueRef<Self>> for Value_ {
    unsafe fn assign_from(lhs: LvalueRef<Self>, rhs: LvalueRef<Self>) -> LvalueRef<Self> {
        let lhs = lhs.as_ptr() as *mut Self;
        let rhs = rhs.as_ptr() as *mut Self;
        LvalueRef::bind(&mut (*((assign!((*lhs) = *rhs)).as_ptr() as *mut Self)))
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Value_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        Value_::constructor_2(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Value_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        Value_::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(LvalueRef<Const<f64>>,)> for Value_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<f64>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const f64;
        Value_::constructor_1(__return, *args);
    }
}
impl Constructor<(LvalueRef<Self>,)> for Value_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        Value_::constructor_2(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(LvalueRef<Wrap>,)> for Value_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Wrap>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Wrap;
        Wrap::to_Value_(LvalueRef::bind(&raw const (*args)), __return);
    }
}
impl Swappable for std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t =  t.as_ptr() as *mut Self  ; let u =  u.as_ptr() as *mut Self  ; swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____ { type IndirectionResult = RvalueRef<Value_ >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> RvalueRef<Value_ > { let a =  a.as_ptr() as *const Self  ; RvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut Value_ ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a =  a.as_ptr() as *mut Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_9 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a =  a.as_ptr() as *mut Self  ; __return .write ( Self :: operator_post_inc_10 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for Wrap {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Swappable for std___cpp2rust_list_iterator_Value__false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_list_iterator_Value__false_ {
    type IndirectionResult = LvalueRef<Value_>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Value_> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut Value_)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_Value__false_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_Value__false_ {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args =  args.as_ptr() as *const Self  ; __return .write ( ( * args ) .clone() ) ;
} }
impl Cpp17EqualityComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____ { type EqualResult = bool ; unsafe fn equal ( __return: *mut bool , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a =  a.as_ptr() as *const Self  ; let b =  b.as_ptr() as *const Self  ; __return .write (   { let _a: *const Self  = a ; operator_eq_0 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( b ) , ) }   ) ;
} }
impl NotEqualComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____ { type NotEqualResult = bool ; unsafe fn not_equal ( __return: *mut bool , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a =  a.as_ptr() as *const Self  ; let b =  b.as_ptr() as *const Self  ; __return .write (   { let _a: *const Self  = a ; operator_ne_1 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( b ) , ) }   ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for Wrap {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_list_iterator_Value__false_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_list_iterator_Value__false_
{
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write({
            let _a: *const Self = a;
            operator_eq_7(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_list_iterator_Value__false_
{
    type NotEqualResult = bool;
    unsafe fn not_equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write({
            let _a: *const Self = a;
            operator_ne_8(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
}
impl Constructor<(RvalueRef<Self >,)> for std_move_iterator___gnu_cxx___normal_iterator_Value_ptr__std_vector_Value__std_allocator_Value____ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args =  args.as_ptr() as *mut Self  ; __return .write ( ( * args ) .clone() ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_list_iterator_Value__false_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (LvalueRef<Wrap>,), OrphanRuleMarker>
    for Value_
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: *mut Self,
        __args: (LvalueRef<Wrap>,),
    ) {
        let (args,) = __args;
        let a = a.as_ptr() as *mut CxxAllocator<Self>;
        let args = args.as_ptr() as *mut Wrap;
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Wrap::to_Value_(LvalueRef::bind(&raw const (*args)), __p);
            __p
        });
    }
}
impl Constructor<(LvalueRef<f64>,)> for Value_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<f64>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut f64;
        Value_::constructor_1(__return, *args);
    }
}
impl CopyAssignable for std_list_Value__std_allocator_Value__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_list_Value__std_allocator_Value__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_list_Value__std_allocator_Value__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_list_Value__std_allocator_Value__::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
