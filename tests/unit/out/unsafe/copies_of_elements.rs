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
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { base_ : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ , }
impl std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { pub unsafe fn constructor_2(this: *mut Self, mut base: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ , ) { (&raw mut (*this).base_).write(base ); } pub unsafe fn base ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = (this.as_ptr() as *const std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ ); return ( * this ) . base_ ;
} pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Vec<libc::c_char> > { let this = (this.as_ptr() as *const std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ ); let mut position : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = ( * this ) . base_ ;
;
;
std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_dec_8 ( LvalueRef::bind(&raw mut position ) , ) ;
return LvalueRef ::bind ( & mut ( * ((std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ) ;
} pub unsafe fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ > { let this = (this.as_ptr() as *mut std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ ); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_dec_8 ( LvalueRef::bind(&raw mut ( * this ) . base_ ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_9 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { let this = (this.as_ptr() as *mut std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ ); let mut old : std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ = ( * this ) ;
;
;
std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_dec_8 ( LvalueRef::bind(&raw mut ( * this ) . base_ ) , ) ;
return old ;
} pub unsafe fn operator_dec_10 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ > { let this = (this.as_ptr() as *mut std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ ); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * this ) . base_ ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { type DifferenceType = isize ; type ValueType = Vec<libc::c_char> ; type Pointer = *mut Vec<libc::c_char> ; type Reference = LvalueRef<Vec<libc::c_char> >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { base_ : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , }
impl std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { type DifferenceType = isize ; type ValueType = Vec<libc::c_char> ; type Pointer = *const Vec<libc::c_char> ; type Reference = LvalueRef<Const<Vec<libc::c_char> >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { base_ : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ , }
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { type DifferenceType = isize ; type ValueType = Vec<libc::c_char> ; type Pointer = *mut Vec<libc::c_char> ; type Reference = LvalueRef<Vec<libc::c_char> >; type IteratorCategory = RandomAccessIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { base_ : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , }
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { type DifferenceType = isize ; type ValueType = Vec<libc::c_char> ; type Pointer = *const Vec<libc::c_char> ; type Reference = LvalueRef<Const<Vec<libc::c_char> >>; type IteratorCategory = RandomAccessIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__ {
    base_: std___cpp2rust_list_iterator_std_array_int__2___false_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut base: std___cpp2rust_list_iterator_std_array_int__2___false_,
    ) {
        (&raw mut (*this).base_).write(base);
    }
    pub unsafe fn base(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_list_iterator_std_array_int__2___false_ {
        let this = (this.as_ptr()
            as *const std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__);
        return (*this).base_;
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<[i32; 2]> {
        let this = (this.as_ptr()
            as *const std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__);
        let mut position: std___cpp2rust_list_iterator_std_array_int__2___false_ = (*this).base_;
        std___cpp2rust_list_iterator_std_array_int__2___false_::operator_dec_8(LvalueRef::bind(
            &raw mut position,
        ));
        return LvalueRef::bind(
            &mut (*((std___cpp2rust_list_iterator_std_array_int__2___false_::operator_deref(
                LvalueRef::bind(&raw const position),
            ))
            .as_ptr() as *mut [i32; 2])),
        );
    }
    pub unsafe fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__>
    {
        let this = (this.as_ptr()
            as *mut std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__);
        std___cpp2rust_list_iterator_std_array_int__2___false_::operator_dec_8(LvalueRef::bind(
            &raw mut (*this).base_,
        ));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_9(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__ {
        let this = (this.as_ptr()
            as *mut std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__);
        let mut old: std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__ =
            (*this);
        std___cpp2rust_list_iterator_std_array_int__2___false_::operator_dec_8(LvalueRef::bind(
            &raw mut (*this).base_,
        ));
        return old;
    }
    pub unsafe fn operator_dec_10(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__>
    {
        let this = (this.as_ptr()
            as *mut std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__);
        std___cpp2rust_list_iterator_std_array_int__2___false_::operator_inc_6(LvalueRef::bind(
            &raw mut (*this).base_,
        ));
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__
{
    type DifferenceType = isize;
    type ValueType = [i32; 2];
    type Pointer = *mut [i32; 2];
    type Reference = LvalueRef<[i32; 2]>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___true__ {
    base_: std___cpp2rust_list_iterator_std_array_int__2___true_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___true__
{
    type DifferenceType = isize;
    type ValueType = [i32; 2];
    type Pointer = *const [i32; 2];
    type Reference = LvalueRef<Const<[i32; 2]>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_array_int__2___false__ {
    base_: std___cpp2rust_deque_iterator_std_array_int__2___false_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_array_int__2___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_deque_iterator_std_array_int__2___false__
{
    type DifferenceType = isize;
    type ValueType = [i32; 2];
    type Pointer = *mut [i32; 2];
    type Reference = LvalueRef<[i32; 2]>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_array_int__2___true__ {
    base_: std___cpp2rust_deque_iterator_std_array_int__2___true_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_array_int__2___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_deque_iterator_std_array_int__2___true__
{
    type DifferenceType = isize;
    type ValueType = [i32; 2];
    type Pointer = *const [i32; 2];
    type Reference = LvalueRef<Const<[i32; 2]>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_P__false__ {
    base_: std___cpp2rust_list_iterator_P__false_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_P__false__ {
    pub unsafe fn constructor_2(this: *mut Self, mut base: std___cpp2rust_list_iterator_P__false_) {
        (&raw mut (*this).base_).write(base);
    }
    pub unsafe fn base(this: LvalueRef<Const<Self>>) -> std___cpp2rust_list_iterator_P__false_ {
        let this =
            (this.as_ptr() as *const std_reverse_iterator_std___cpp2rust_list_iterator_P__false__);
        return (*this).base_;
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<P> {
        let this =
            (this.as_ptr() as *const std_reverse_iterator_std___cpp2rust_list_iterator_P__false__);
        let mut position: std___cpp2rust_list_iterator_P__false_ = (*this).base_;
        std___cpp2rust_list_iterator_P__false_::operator_dec_8(LvalueRef::bind(&raw mut position));
        return LvalueRef::bind(
            &mut (*((std___cpp2rust_list_iterator_P__false_::operator_deref(LvalueRef::bind(
                &raw const position,
            )))
            .as_ptr() as *mut P)),
        );
    }
    pub unsafe fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_reverse_iterator_std___cpp2rust_list_iterator_P__false__> {
        let this =
            (this.as_ptr() as *mut std_reverse_iterator_std___cpp2rust_list_iterator_P__false__);
        std___cpp2rust_list_iterator_P__false_::operator_dec_8(LvalueRef::bind(
            &raw mut (*this).base_,
        ));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_9(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std_reverse_iterator_std___cpp2rust_list_iterator_P__false__ {
        let this =
            (this.as_ptr() as *mut std_reverse_iterator_std___cpp2rust_list_iterator_P__false__);
        let mut old: std_reverse_iterator_std___cpp2rust_list_iterator_P__false__ = (*this);
        std___cpp2rust_list_iterator_P__false_::operator_dec_8(LvalueRef::bind(
            &raw mut (*this).base_,
        ));
        return old;
    }
    pub unsafe fn operator_dec_10(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_reverse_iterator_std___cpp2rust_list_iterator_P__false__> {
        let this =
            (this.as_ptr() as *mut std_reverse_iterator_std___cpp2rust_list_iterator_P__false__);
        std___cpp2rust_list_iterator_P__false_::operator_inc_6(LvalueRef::bind(
            &raw mut (*this).base_,
        ));
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_P__false__ {
    type DifferenceType = isize;
    type ValueType = P;
    type Pointer = *mut P;
    type Reference = LvalueRef<P>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_P__true__ {
    base_: std___cpp2rust_list_iterator_P__true_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_P__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_P__true__ {
    type DifferenceType = isize;
    type ValueType = P;
    type Pointer = *const P;
    type Reference = LvalueRef<Const<P>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_P__false__ {
    base_: std___cpp2rust_deque_iterator_P__false_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_P__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_P__false__ {
    type DifferenceType = isize;
    type ValueType = P;
    type Pointer = *mut P;
    type Reference = LvalueRef<P>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_P__true__ {
    base_: std___cpp2rust_deque_iterator_P__true_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_P__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_P__true__ {
    type DifferenceType = isize;
    type ValueType = P;
    type Pointer = *const P;
    type Reference = LvalueRef<Const<P>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub unsafe fn operator_eq_0(
    a: LvalueRef<Const<std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ >>,
    b: LvalueRef<Const<std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ >>,
) -> bool {
    let a = (a.as_ptr() as *const std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ );
    let b = (b.as_ptr() as *const std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ );
    return {
        temporary!(__tmp_0: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_1: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_0 = std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__::base ( LvalueRef::bind(&raw const ( * a ) ) , ) );
            temporary!(__tmp_1 = std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__::base ( LvalueRef::bind(&raw const ( * b ) ) , ) );
            operator_eq_1(LvalueRef::bind(&mut __tmp_0), LvalueRef::bind(&mut __tmp_1))
        })
    };
}
pub unsafe fn operator_eq_2(
    a: LvalueRef<
        Const<std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__>,
    >,
    b: LvalueRef<
        Const<std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__>,
    >,
) -> bool {
    let a = (a.as_ptr()
        as *const std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__);
    let b = (b.as_ptr()
        as *const std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__);
    return {
        temporary!(__tmp_2: std___cpp2rust_list_iterator_std_array_int__2___false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_3: std___cpp2rust_list_iterator_std_array_int__2___false_ = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_2 = std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__::base ( LvalueRef::bind(&raw const ( * a ) ) , ) );
            temporary!(__tmp_3 = std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__::base ( LvalueRef::bind(&raw const ( * b ) ) , ) );
            operator_eq_3(LvalueRef::bind(&mut __tmp_2), LvalueRef::bind(&mut __tmp_3))
        })
    };
}
pub unsafe fn operator_eq_4(
    a: LvalueRef<Const<std_reverse_iterator_std___cpp2rust_list_iterator_P__false__>>,
    b: LvalueRef<Const<std_reverse_iterator_std___cpp2rust_list_iterator_P__false__>>,
) -> bool {
    let a = (a.as_ptr() as *const std_reverse_iterator_std___cpp2rust_list_iterator_P__false__);
    let b = (b.as_ptr() as *const std_reverse_iterator_std___cpp2rust_list_iterator_P__false__);
    return {
        temporary!(__tmp_4: std___cpp2rust_list_iterator_P__false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_5: std___cpp2rust_list_iterator_P__false_ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_4 = std_reverse_iterator_std___cpp2rust_list_iterator_P__false__::base(
                    LvalueRef::bind(&raw const (*a)),
                )
            );
            temporary!(
                __tmp_5 = std_reverse_iterator_std___cpp2rust_list_iterator_P__false__::base(
                    LvalueRef::bind(&raw const (*b)),
                )
            );
            operator_eq_5(LvalueRef::bind(&mut __tmp_4), LvalueRef::bind(&mut __tmp_5))
        })
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: u8,
}
impl std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ { pub unsafe fn constructor_2_1(this: *mut Self, mut tag: std___cpp2rust_elements_tag , first: LvalueRef<Vec<libc::c_char> >, rest: RvalueRef<i32 >, ) { let first = (first.as_ptr() as *mut Vec<libc::c_char> ); let rest = (rest.as_ptr() as *mut i32 ); std___cpp2rust_tuple_elements_1__int_::constructor_2_1(&raw mut (*this).__base, tag , RvalueRef::bind(rest )) ;
(&raw mut (*this).element).write((( * first ) ).clone() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    pub __base: std___cpp2rust_tuple_elements_1__int_,
    pub element: Vec<libc::c_char>,
}
impl Upcast<std___cpp2rust_tuple_elements_1__int_> for std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ { unsafe fn upcast(__p: *mut std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ ) -> *mut std___cpp2rust_tuple_elements_1__int_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1__int_ ) } }
impl Downcast<std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_> for std___cpp2rust_tuple_elements_1__int_ { unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_1__int_ ) -> *mut std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_  { (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_, __base) as *mut std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ ) } }
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ { unsafe fn upcast(__p: *mut std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ ) -> *mut std___cpp2rust_tuple_elements_2_  { (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_2_ ) } }
impl Downcast<std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_> for std___cpp2rust_tuple_elements_2_ { unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_2_ ) -> *mut std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_  { (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_, __base.__base) as *mut std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ ) } }
impl std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ { pub unsafe fn constructor_7(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); (&raw mut (*this).element).write(std::mem::replace((&mut ( * _a0 ) . element ), vec![0]) ); } }
impl std___cpp2rust_tuple_elements_1__int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
    ) {
        let first = (first.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_2_>::default());
        (&raw mut (*this).element).write((*first));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1__int_ {
    pub __base: std___cpp2rust_tuple_elements_2_,
    pub element: i32,
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_1__int_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_1__int_,
    ) -> *mut std___cpp2rust_tuple_elements_2_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_2_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__int_> for std___cpp2rust_tuple_elements_2_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2_,
    ) -> *mut std___cpp2rust_tuple_elements_1__int_ {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_1__int_, __base)
            as *mut std___cpp2rust_tuple_elements_1__int_)
    }
}
impl std___cpp2rust_tuple_elements_1__int_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_2_ {
    __empty: u8,
}
impl std___cpp2rust_tuple_elements_2_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_2_ {
    fn default() -> Self {
        unsafe { std___cpp2rust_tuple_elements_2_ { __empty: 0 } }
    }
}
impl std___cpp2rust_tuple_elements_0__std_array_int__2___int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<[i32; 2]>,
        rest: RvalueRef<i32>,
    ) {
        let first = (first.as_ptr() as *mut [i32; 2]);
        let rest = (rest.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_1__int_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            RvalueRef::bind(rest),
        );
        Constructor::construct(
            (&raw mut (*this).element),
            ((&raw const *(first)).bind_lvalue_const(),),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__std_array_int__2___int_ {
    pub __base: std___cpp2rust_tuple_elements_1__int_,
    pub element: [i32; 2],
}
impl Upcast<std___cpp2rust_tuple_elements_1__int_>
    for std___cpp2rust_tuple_elements_0__std_array_int__2___int_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__std_array_int__2___int_,
    ) -> *mut std___cpp2rust_tuple_elements_1__int_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1__int_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__std_array_int__2___int_>
    for std___cpp2rust_tuple_elements_1__int_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_1__int_,
    ) -> *mut std___cpp2rust_tuple_elements_0__std_array_int__2___int_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__std_array_int__2___int_,
            __base
        ) as *mut std___cpp2rust_tuple_elements_0__std_array_int__2___int_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2_>
    for std___cpp2rust_tuple_elements_0__std_array_int__2___int_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__std_array_int__2___int_,
    ) -> *mut std___cpp2rust_tuple_elements_2_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_2_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__std_array_int__2___int_>
    for std___cpp2rust_tuple_elements_2_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2_,
    ) -> *mut std___cpp2rust_tuple_elements_0__std_array_int__2___int_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__std_array_int__2___int_,
            __base.__base
        ) as *mut std___cpp2rust_tuple_elements_0__std_array_int__2___int_)
    }
}
impl std___cpp2rust_tuple_elements_0__std_array_int__2___int_ {}
impl std___cpp2rust_tuple_elements_0__P__int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<P>,
        rest: RvalueRef<i32>,
    ) {
        let first = (first.as_ptr() as *mut P);
        let rest = (rest.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_1__int_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            RvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write((*first).clone());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_tuple_elements_0__P__int_ {
    pub __base: std___cpp2rust_tuple_elements_1__int_,
    pub element: P,
}
impl Upcast<std___cpp2rust_tuple_elements_1__int_> for std___cpp2rust_tuple_elements_0__P__int_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__P__int_,
    ) -> *mut std___cpp2rust_tuple_elements_1__int_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1__int_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__P__int_> for std___cpp2rust_tuple_elements_1__int_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_1__int_,
    ) -> *mut std___cpp2rust_tuple_elements_0__P__int_ {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__P__int_, __base)
            as *mut std___cpp2rust_tuple_elements_0__P__int_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_0__P__int_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__P__int_,
    ) -> *mut std___cpp2rust_tuple_elements_2_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_2_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__P__int_> for std___cpp2rust_tuple_elements_2_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2_,
    ) -> *mut std___cpp2rust_tuple_elements_0__P__int_ {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__P__int_, __base.__base)
            as *mut std___cpp2rust_tuple_elements_0__P__int_)
    }
}
impl std___cpp2rust_tuple_elements_0__P__int_ {
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__P__int_>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tuple_elements_0__P__int_);
        (&raw mut (*this).__base).write((*_a0).__base);
        P::constructor_3(
            &raw mut (*this).element,
            RvalueRef::bind(&mut (*_a0).element),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_elements_tag {
    __empty: u8,
}
pub unsafe fn __cpp2rust_element_6(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ >,
) -> LvalueRef<Vec<libc::c_char>> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_7(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std_array_int__2___int_>,
) -> LvalueRef<[i32; 2]> {
    let elements =
        (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std_array_int__2___int_);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_8(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__P__int_>,
) -> LvalueRef<P> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__P__int_);
    return LvalueRef::bind(&mut (*elements).element);
}
impl std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: LvalueRef<Vec<libc::c_char>>,
        values_1: RvalueRef<i32>,
    ) {
        let values_0 = (values_0.as_ptr() as *mut Vec<libc::c_char>);
        let values_1 = (values_1.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_::constructor_2_1(&raw mut (*this).__elements, <std___cpp2rust_elements_tag >::default() , LvalueRef::bind(values_0 ), RvalueRef::bind(values_1 )) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, Destructible)]
pub struct std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ { pub __elements : std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ , }
impl std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ );
        std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_::constructor_7(&raw mut (*this).__elements, RvalueRef::bind(& mut ( * _a0 ) . __elements )) ;
    }
}
impl std_tuple_std_array_int__2___int_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: LvalueRef<[i32; 2]>,
        values_1: RvalueRef<i32>,
    ) {
        let values_0 = (values_0.as_ptr() as *mut [i32; 2]);
        let values_1 = (values_1.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_0__std_array_int__2___int_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind(values_0),
            RvalueRef::bind(values_1),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_std_array_int__2___int_ {
    pub __elements: std___cpp2rust_tuple_elements_0__std_array_int__2___int_,
}
impl std_tuple_P__int_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: LvalueRef<P>,
        values_1: RvalueRef<i32>,
    ) {
        let values_0 = (values_0.as_ptr() as *mut P);
        let values_1 = (values_1.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_0__P__int_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind(values_0),
            RvalueRef::bind(values_1),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, Destructible)]
pub struct std_tuple_P__int_ {
    pub __elements: std___cpp2rust_tuple_elements_0__P__int_,
}
impl std_tuple_P__int_ {
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_tuple_P__int_>) {
        let _a0 = (_a0.as_ptr() as *mut std_tuple_P__int_);
        std___cpp2rust_tuple_elements_0__P__int_::constructor_7(
            &raw mut (*this).__elements,
            RvalueRef::bind(&mut (*_a0).__elements),
        );
    }
}
pub unsafe fn get_9(
    t: LvalueRef<
        std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
    >,
) -> LvalueRef<Vec<libc::c_char>> {
    let t = (t.as_ptr()
        as *mut std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_);
    return LvalueRef::bind(
        ((__cpp2rust_element_6(LvalueRef::bind(&mut (*t).__elements))).as_ptr()
            as *mut Vec<libc::c_char>),
    );
}
pub unsafe fn get_10(t: LvalueRef<std_tuple_std_array_int__2___int_>) -> LvalueRef<[i32; 2]> {
    let t = (t.as_ptr() as *mut std_tuple_std_array_int__2___int_);
    return LvalueRef::bind(
        ((__cpp2rust_element_7(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut [i32; 2]),
    );
}
pub unsafe fn get_11(t: LvalueRef<std_tuple_P__int_>) -> LvalueRef<P> {
    let t = (t.as_ptr() as *mut std_tuple_P__int_);
    return LvalueRef::bind(
        ((__cpp2rust_element_8(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut P),
    );
}
pub unsafe fn __cpp2rust_new_node_12(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) -> *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let args = (args.as_ptr() as *const Vec<libc::c_char>);
    {
        return {
            let __p: *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___  = Box::leak(Box::new(<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::zero_init()));
            std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1_1(__p, LvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_13(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) -> *mut Vec<libc::c_char> {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let args = (args.as_ptr() as *const Vec<libc::c_char>);
    {
        return (Box::leak(Box::new((*args).clone())) as *mut Vec<libc::c_char>);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_14(
    allocator: LvalueRef<Const<CxxAllocator<[i32; 2]>>>,
    args: LvalueRef<Const<[i32; 2]>>,
) -> *mut std___cpp2rust_list_node_std_array_int__2__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<[i32; 2]>);
    let args = (args.as_ptr() as *const [i32; 2]);
    {
        return {
            let __p: *mut std___cpp2rust_list_node_std_array_int__2__ = Box::leak(Box::new(
                <std___cpp2rust_list_node_std_array_int__2__>::zero_init(),
            ));
            std___cpp2rust_list_node_std_array_int__2__::constructor_1_1(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_15(
    allocator: LvalueRef<Const<CxxAllocator<[i32; 2]>>>,
    args: LvalueRef<Const<[i32; 2]>>,
) -> *mut [i32; 2] {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<[i32; 2]>);
    let args = (args.as_ptr() as *const [i32; 2]);
    {
        return {
            let __p: *mut [i32; 2] = Box::leak(Box::new(<[i32; 2]>::zero_init()));
            Constructor::construct((__p), ((&raw const *(args)).bind_lvalue_const(),));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_16(
    allocator: LvalueRef<Const<CxxAllocator<P>>>,
    args: LvalueRef<Const<P>>,
) -> *mut std___cpp2rust_list_node_P_ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<P>);
    let args = (args.as_ptr() as *const P);
    {
        return {
            let __p: *mut std___cpp2rust_list_node_P_ =
                Box::leak(Box::new(<std___cpp2rust_list_node_P_>::zero_init()));
            std___cpp2rust_list_node_P_::constructor_1_1(__p, LvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_17(
    allocator: LvalueRef<Const<CxxAllocator<P>>>,
    args: LvalueRef<Const<P>>,
) -> *mut P {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<P>);
    let args = (args.as_ptr() as *const P);
    {
        return (Box::leak(Box::new((*args).clone())) as *mut P);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_18(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) -> *mut Vec<libc::c_char> {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
    let args = (args.as_ptr() as *const Vec<libc::c_char>);
    {
        return __cpp2rust_new_node_13(LvalueRef::bind(allocator), LvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_19(
    allocator: LvalueRef<Const<CxxAllocator<[i32; 2]>>>,
    args: LvalueRef<Const<[i32; 2]>>,
) -> *mut [i32; 2] {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<[i32; 2]>);
    let args = (args.as_ptr() as *const [i32; 2]);
    {
        return __cpp2rust_new_node_15(LvalueRef::bind(allocator), LvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_20(
    allocator: LvalueRef<Const<CxxAllocator<P>>>,
    args: LvalueRef<Const<P>>,
) -> *mut P {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<P>);
    let args = (args.as_ptr() as *const P);
    {
        return __cpp2rust_new_node_17(LvalueRef::bind(allocator), LvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_21(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    mut object : *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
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
pub unsafe fn __cpp2rust_delete_22(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    mut object: *mut Vec<libc::c_char>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>);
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
pub unsafe fn __cpp2rust_delete_23(
    allocator: LvalueRef<Const<CxxAllocator<[i32; 2]>>>,
    mut object: *mut std___cpp2rust_list_node_std_array_int__2__,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<[i32; 2]>);
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_24(
    allocator: LvalueRef<Const<CxxAllocator<[i32; 2]>>>,
    mut object: *mut [i32; 2],
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<[i32; 2]>);
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_25(
    allocator: LvalueRef<Const<CxxAllocator<P>>>,
    mut object: *mut std___cpp2rust_list_node_P_,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<P>);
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
pub unsafe fn __cpp2rust_delete_26(
    allocator: LvalueRef<Const<CxxAllocator<P>>>,
    mut object: *mut P,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<P>);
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
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_
{
    pub __slots_: *mut *mut Vec<libc::c_char>,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { }
impl IteratorTraits for std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { type DifferenceType = isize ; type ValueType = Vec<libc::c_char> ; type Pointer = *mut Vec<libc::c_char> ; type Reference = LvalueRef<Vec<libc::c_char> >; type IteratorCategory = RandomAccessIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_
{
    pub __slots_: *mut *mut Vec<libc::c_char>,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { }
impl IteratorTraits for std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { type DifferenceType = isize ; type ValueType = Vec<libc::c_char> ; type Pointer = *const Vec<libc::c_char> ; type Reference = LvalueRef<Const<Vec<libc::c_char> >>; type IteratorCategory = RandomAccessIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_std_array_int__2___false_ {
    pub __slots_: *mut *mut [i32; 2],
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_array_int__2___false_ {}
impl IteratorTraits for std___cpp2rust_deque_iterator_std_array_int__2___false_ {
    type DifferenceType = isize;
    type ValueType = [i32; 2];
    type Pointer = *mut [i32; 2];
    type Reference = LvalueRef<[i32; 2]>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_std_array_int__2___true_ {
    pub __slots_: *mut *mut [i32; 2],
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_array_int__2___true_ {}
impl IteratorTraits for std___cpp2rust_deque_iterator_std_array_int__2___true_ {
    type DifferenceType = isize;
    type ValueType = [i32; 2];
    type Pointer = *const [i32; 2];
    type Reference = LvalueRef<Const<[i32; 2]>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_P__false_ {
    pub __slots_: *mut *mut P,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_P__false_ {}
impl IteratorTraits for std___cpp2rust_deque_iterator_P__false_ {
    type DifferenceType = isize;
    type ValueType = P;
    type Pointer = *mut P;
    type Reference = LvalueRef<P>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_P__true_ {
    pub __slots_: *mut *mut P,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_P__true_ {}
impl IteratorTraits for std___cpp2rust_deque_iterator_P__true_ {
    type DifferenceType = isize;
    type ValueType = P;
    type Pointer = *const P;
    type Reference = LvalueRef<Const<P>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
impl std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_5_1(this: *mut Self, first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>> >, last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>> >, allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>> >>, ) { let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>> ); let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>> ); let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>> ); (&raw mut (*this).slots_).write(std::ptr::null_mut() ); (&raw mut (*this).capacity_).write(0_usize ); (&raw mut (*this).first_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).allocator_).write(Default::default() ); { temporary!(__tmp_6: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());temporary!(__tmp_7: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());( { temporary!(__tmp_6, Constructor::construct((&raw mut __tmp_6), ((first ).bind_lvalue_const(),)) ); temporary!(__tmp_7, Constructor::construct((&raw mut __tmp_7), ((last ).bind_lvalue_const(),)) ); std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__append_70_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char_____ ( LvalueRef::bind(this ) , ParameterObject::bind(& mut __tmp_6) , ParameterObject::bind(& mut __tmp_7) , ) } ) } ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____
{
    slots_: *mut *mut Vec<libc::c_char>,
    capacity_: usize,
    first_: usize,
    size_: usize,
    allocator_: CxxAllocator<Vec<libc::c_char>>,
}
impl std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = (this.as_ptr() as *const std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return ( * this ) . size_ ;
} pub unsafe fn push_back_45 ( this: LvalueRef<Self> , value: LvalueRef<Const<Vec<libc::c_char> >>, ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let value = (value.as_ptr() as *const Vec<libc::c_char> ); ( { let _value: *mut Vec<libc::c_char>  = std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__new_63_const_class_std_basic_string_char__ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( value ) , ) ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__link_back ( LvalueRef::bind(this ) , _value , ) } ) ;
} pub unsafe fn pop_front ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); ( { let _value: *mut Vec<libc::c_char>  = ( * ( * this ) . slots_ . offset ( ( ( ( ( * this ) . first_ ) & ( ( ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize ) ) ) ) ) as isize ) ) ; std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__delete ( LvalueRef::bind(this ) , _value , ) } ) ;
( * this ) . first_ .prefix_inc() ;
( * this ) . size_ .prefix_dec() ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); 'loop_: while ( ( ( * this ) . size_ ) > ( 0_usize ) ) { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::pop_front ( LvalueRef::bind(this ) , ) ;
} } unsafe fn __delete ( this: LvalueRef<Self> , mut value : *mut Vec<libc::c_char> , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); __cpp2rust_delete_22 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , value , ) ;
} unsafe fn __reserve_one ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); if ( ( ( * this ) . size_ ) < ( ( * this ) . capacity_ ) ) { ;
return ;
;
} let mut capacity : usize = if ( ( ( * this ) . capacity_ ) == ( 0_usize ) ) { 8_usize } else { ( ( * this ) . capacity_ ) . wrapping_mul ( 2_usize ) } ;
;
;
let mut slots : *mut *mut Vec<libc::c_char> = Box::leak((0..capacity ).map(|_| std::ptr::null_mut()).collect::<Box<[*mut Vec<libc::c_char> ]>>()) .as_mut_ptr() ;
;
;
{ let mut i : usize = 0_usize ;
;
;
'loop_: while ( ( i ) < ( ( * this ) . size_ ) ) { 'for_body: { ( * slots . offset ( ( i ) as isize ) ) = ( * ( * this ) . slots_ . offset ( ( ( ( ( ( ( * this ) . first_ ) . wrapping_add ( i ) ) ) & ( ( ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize ) ) ) ) ) as isize ) ) ;
} i .prefix_inc() ;
} } { let __p = ( * this ) . slots_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut Vec<libc::c_char> >()))) } } ;
( * this ) . slots_ = slots ;
( * this ) . capacity_ = capacity ;
( * this ) . first_ = 0_usize ;
} unsafe fn __link_back ( this: LvalueRef<Self> , mut value : *mut Vec<libc::c_char> , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__reserve_one ( LvalueRef::bind(this ) , ) ;
( * ( * this ) . slots_ . offset ( ( ( ( ( ( ( * this ) . first_ ) . wrapping_add ( ( * this ) . size_ ) ) ) & ( ( ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize ) ) ) ) ) as isize ) ) = value ;
( * this ) . size_ .prefix_inc() ;
} unsafe fn __new_63_const_class_std_basic_string_char__ref ( this: LvalueRef<Self> , args: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut Vec<libc::c_char> { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let args = (args.as_ptr() as *const Vec<libc::c_char> ); return __cpp2rust_new_element_18 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __append_70_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char_____ ( this: LvalueRef<Self> , first : ParameterObject<RandomAccessIterator<Vec<libc::c_char>> > , last : ParameterObject<RandomAccessIterator<Vec<libc::c_char>> > , ) { let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>> ); let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>> ); let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); 'loop_: while NotEqualComparable::is_not_equal((first ).bind_lvalue_const(), (last ).bind_lvalue_const()) { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::push_back_45 ( LvalueRef::bind(this ) , LvalueRef ::bind ( & ( * ((Indirection::indirection((first ).bind_lvalue_const())).as_ptr() as *mut Vec<libc::c_char> ) ) ) , ) ;
PrefixIncrement::prefix_increment((first ).bind_lvalue()).as_ptr() ;
} } }
impl Destructible for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . slots_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut Vec<libc::c_char> >()))) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl std_deque_std_array_int__2___std_allocator_std_array_int__2___ {
    pub unsafe fn constructor_5_1(
        this: *mut Self,
        first: ParameterObject<RandomAccessIterator<[i32; 2]>>,
        last: ParameterObject<RandomAccessIterator<[i32; 2]>>,
        allocator: LvalueRef<Const<CxxAllocator<[i32; 2]>>>,
    ) {
        let first = (first.as_ptr() as *mut RandomAccessIterator<[i32; 2]>);
        let last = (last.as_ptr() as *mut RandomAccessIterator<[i32; 2]>);
        let allocator = (allocator.as_ptr() as *const CxxAllocator<[i32; 2]>);
        (&raw mut (*this).slots_).write(std::ptr::null_mut());
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).first_).write(0_usize);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(Default::default());
        {
            temporary!(__tmp_8: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
            temporary!(__tmp_9: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_8,
                    Constructor::construct((&raw mut __tmp_8), ((first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_9,
                    Constructor::construct((&raw mut __tmp_9), ((last).bind_lvalue_const(),))
                );
                std_deque_std_array_int__2___std_allocator_std_array_int__2___::__append_70_class___gnu_cxx___normal_iterator_struct_std_array_int__2__ptr__class_std_vector_struct_std_array_int__2_____ ( LvalueRef::bind(this ) , ParameterObject::bind(& mut __tmp_8) , ParameterObject::bind(& mut __tmp_9) , )
            })
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_deque_std_array_int__2___std_allocator_std_array_int__2___ {
    slots_: *mut *mut [i32; 2],
    capacity_: usize,
    first_: usize,
    size_: usize,
    allocator_: CxxAllocator<[i32; 2]>,
}
impl std_deque_std_array_int__2___std_allocator_std_array_int__2___ {
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr()
            as *const std_deque_std_array_int__2___std_allocator_std_array_int__2___);
        return (*this).size_;
    }
    pub unsafe fn push_back_45(this: LvalueRef<Self>, value: LvalueRef<Const<[i32; 2]>>) {
        let this =
            (this.as_ptr() as *mut std_deque_std_array_int__2___std_allocator_std_array_int__2___);
        let value = (value.as_ptr() as *const [i32; 2]);
        ({
            let _value: *mut [i32; 2]  = std_deque_std_array_int__2___std_allocator_std_array_int__2___::__new_63_const_struct_std_array_int__2__ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( value ) , ) ;
            std_deque_std_array_int__2___std_allocator_std_array_int__2___::__link_back(
                LvalueRef::bind(this),
                _value,
            )
        });
    }
    pub unsafe fn pop_front(this: LvalueRef<Self>) {
        let this =
            (this.as_ptr() as *mut std_deque_std_array_int__2___std_allocator_std_array_int__2___);
        ({
            let _value: *mut [i32; 2] = (*(*this)
                .slots_
                .offset((((*this).first_) & (((*this).capacity_).wrapping_sub(1_usize))) as isize));
            std_deque_std_array_int__2___std_allocator_std_array_int__2___::__delete(
                LvalueRef::bind(this),
                _value,
            )
        });
        (*this).first_.prefix_inc();
        (*this).size_.prefix_dec();
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this =
            (this.as_ptr() as *mut std_deque_std_array_int__2___std_allocator_std_array_int__2___);
        'loop_: while (((*this).size_) > (0_usize)) {
            std_deque_std_array_int__2___std_allocator_std_array_int__2___::pop_front(
                LvalueRef::bind(this),
            );
        }
    }
    unsafe fn __delete(this: LvalueRef<Self>, mut value: *mut [i32; 2]) {
        let this =
            (this.as_ptr() as *mut std_deque_std_array_int__2___std_allocator_std_array_int__2___);
        __cpp2rust_delete_24(LvalueRef::bind(&(*this).allocator_), value);
    }
    unsafe fn __reserve_one(this: LvalueRef<Self>) {
        let this =
            (this.as_ptr() as *mut std_deque_std_array_int__2___std_allocator_std_array_int__2___);
        if (((*this).size_) < ((*this).capacity_)) {
            return;
        }
        let mut capacity: usize = if (((*this).capacity_) == (0_usize)) {
            8_usize
        } else {
            ((*this).capacity_).wrapping_mul(2_usize)
        };
        let mut slots: *mut *mut [i32; 2] = Box::leak(
            (0..capacity)
                .map(|_| std::ptr::null_mut())
                .collect::<Box<[*mut [i32; 2]]>>(),
        )
        .as_mut_ptr();
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).size_)) {
                'for_body: {
                    (*slots.offset((i) as isize)) = (*(*this).slots_.offset(
                        ((((*this).first_).wrapping_add(i))
                            & (((*this).capacity_).wrapping_sub(1_usize)))
                            as isize,
                    ));
                }
                i.prefix_inc();
            }
        }
        {
            let __p = (*this).slots_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<*mut [i32; 2]>(),
                )))
            }
        };
        (*this).slots_ = slots;
        (*this).capacity_ = capacity;
        (*this).first_ = 0_usize;
    }
    unsafe fn __link_back(this: LvalueRef<Self>, mut value: *mut [i32; 2]) {
        let this =
            (this.as_ptr() as *mut std_deque_std_array_int__2___std_allocator_std_array_int__2___);
        std_deque_std_array_int__2___std_allocator_std_array_int__2___::__reserve_one(
            LvalueRef::bind(this),
        );
        (*(*this).slots_.offset(
            ((((*this).first_).wrapping_add((*this).size_))
                & (((*this).capacity_).wrapping_sub(1_usize))) as isize,
        )) = value;
        (*this).size_.prefix_inc();
    }
    unsafe fn __new_63_const_struct_std_array_int__2__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<[i32; 2]>>,
    ) -> *mut [i32; 2] {
        let this =
            (this.as_ptr() as *mut std_deque_std_array_int__2___std_allocator_std_array_int__2___);
        let args = (args.as_ptr() as *const [i32; 2]);
        return __cpp2rust_new_element_19(
            LvalueRef::bind(&(*this).allocator_),
            LvalueRef::bind(args),
        );
    }
    unsafe fn __append_70_class___gnu_cxx___normal_iterator_struct_std_array_int__2__ptr__class_std_vector_struct_std_array_int__2_____(
        this: LvalueRef<Self>,
        first: ParameterObject<RandomAccessIterator<[i32; 2]>>,
        last: ParameterObject<RandomAccessIterator<[i32; 2]>>,
    ) {
        let first = (first.as_ptr() as *mut RandomAccessIterator<[i32; 2]>);
        let last = (last.as_ptr() as *mut RandomAccessIterator<[i32; 2]>);
        let this =
            (this.as_ptr() as *mut std_deque_std_array_int__2___std_allocator_std_array_int__2___);
        'loop_: while NotEqualComparable::is_not_equal(
            (first).bind_lvalue_const(),
            (last).bind_lvalue_const(),
        ) {
            std_deque_std_array_int__2___std_allocator_std_array_int__2___::push_back_45(
                LvalueRef::bind(this),
                LvalueRef::bind(
                    &(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                        as *mut [i32; 2])),
                ),
            );
            PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
        }
    }
}
impl Destructible for std_deque_std_array_int__2___std_allocator_std_array_int__2___ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =
            (this.as_ptr() as *mut std_deque_std_array_int__2___std_allocator_std_array_int__2___);
        std_deque_std_array_int__2___std_allocator_std_array_int__2___::clear(LvalueRef::bind(
            this,
        ));
        {
            let __p = (*this).slots_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<*mut [i32; 2]>(),
                )))
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
impl std_deque_P__std_allocator_P__ {
    pub unsafe fn constructor_5_1(
        this: *mut Self,
        first: ParameterObject<RandomAccessIterator<P>>,
        last: ParameterObject<RandomAccessIterator<P>>,
        allocator: LvalueRef<Const<CxxAllocator<P>>>,
    ) {
        let first = (first.as_ptr() as *mut RandomAccessIterator<P>);
        let last = (last.as_ptr() as *mut RandomAccessIterator<P>);
        let allocator = (allocator.as_ptr() as *const CxxAllocator<P>);
        (&raw mut (*this).slots_).write(std::ptr::null_mut());
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).first_).write(0_usize);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(Default::default());
        {
            temporary!(__tmp_10: RandomAccessIterator<P> = ZeroInitialization::zero_init());
            temporary!(__tmp_11: RandomAccessIterator<P> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_10,
                    Constructor::construct((&raw mut __tmp_10), ((first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_11,
                    Constructor::construct((&raw mut __tmp_11), ((last).bind_lvalue_const(),))
                );
                std_deque_P__std_allocator_P__::__append_70_class___gnu_cxx___normal_iterator_struct_P_ptr__class_std_vector_struct_P___ ( LvalueRef::bind(this ) , ParameterObject::bind(& mut __tmp_10) , ParameterObject::bind(& mut __tmp_11) , )
            })
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_deque_P__std_allocator_P__ {
    slots_: *mut *mut P,
    capacity_: usize,
    first_: usize,
    size_: usize,
    allocator_: CxxAllocator<P>,
}
impl std_deque_P__std_allocator_P__ {
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_deque_P__std_allocator_P__);
        return (*this).size_;
    }
    pub unsafe fn push_back_45(this: LvalueRef<Self>, value: LvalueRef<Const<P>>) {
        let this = (this.as_ptr() as *mut std_deque_P__std_allocator_P__);
        let value = (value.as_ptr() as *const P);
        ({
            let _value: *mut P = std_deque_P__std_allocator_P__::__new_63_const_struct_P_ref(
                LvalueRef::bind(this),
                LvalueRef::bind(value),
            );
            std_deque_P__std_allocator_P__::__link_back(LvalueRef::bind(this), _value)
        });
    }
    pub unsafe fn pop_front(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_deque_P__std_allocator_P__);
        ({
            let _value: *mut P = (*(*this)
                .slots_
                .offset((((*this).first_) & (((*this).capacity_).wrapping_sub(1_usize))) as isize));
            std_deque_P__std_allocator_P__::__delete(LvalueRef::bind(this), _value)
        });
        (*this).first_.prefix_inc();
        (*this).size_.prefix_dec();
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_deque_P__std_allocator_P__);
        'loop_: while (((*this).size_) > (0_usize)) {
            std_deque_P__std_allocator_P__::pop_front(LvalueRef::bind(this));
        }
    }
    unsafe fn __delete(this: LvalueRef<Self>, mut value: *mut P) {
        let this = (this.as_ptr() as *mut std_deque_P__std_allocator_P__);
        __cpp2rust_delete_26(LvalueRef::bind(&(*this).allocator_), value);
    }
    unsafe fn __reserve_one(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_deque_P__std_allocator_P__);
        if (((*this).size_) < ((*this).capacity_)) {
            return;
        }
        let mut capacity: usize = if (((*this).capacity_) == (0_usize)) {
            8_usize
        } else {
            ((*this).capacity_).wrapping_mul(2_usize)
        };
        let mut slots: *mut *mut P = Box::leak(
            (0..capacity)
                .map(|_| std::ptr::null_mut())
                .collect::<Box<[*mut P]>>(),
        )
        .as_mut_ptr();
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).size_)) {
                'for_body: {
                    (*slots.offset((i) as isize)) = (*(*this).slots_.offset(
                        ((((*this).first_).wrapping_add(i))
                            & (((*this).capacity_).wrapping_sub(1_usize)))
                            as isize,
                    ));
                }
                i.prefix_inc();
            }
        }
        {
            let __p = (*this).slots_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<*mut P>(),
                )))
            }
        };
        (*this).slots_ = slots;
        (*this).capacity_ = capacity;
        (*this).first_ = 0_usize;
    }
    unsafe fn __link_back(this: LvalueRef<Self>, mut value: *mut P) {
        let this = (this.as_ptr() as *mut std_deque_P__std_allocator_P__);
        std_deque_P__std_allocator_P__::__reserve_one(LvalueRef::bind(this));
        (*(*this).slots_.offset(
            ((((*this).first_).wrapping_add((*this).size_))
                & (((*this).capacity_).wrapping_sub(1_usize))) as isize,
        )) = value;
        (*this).size_.prefix_inc();
    }
    unsafe fn __new_63_const_struct_P_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<P>>,
    ) -> *mut P {
        let this = (this.as_ptr() as *mut std_deque_P__std_allocator_P__);
        let args = (args.as_ptr() as *const P);
        return __cpp2rust_new_element_20(
            LvalueRef::bind(&(*this).allocator_),
            LvalueRef::bind(args),
        );
    }
    unsafe fn __append_70_class___gnu_cxx___normal_iterator_struct_P_ptr__class_std_vector_struct_P___(
        this: LvalueRef<Self>,
        first: ParameterObject<RandomAccessIterator<P>>,
        last: ParameterObject<RandomAccessIterator<P>>,
    ) {
        let first = (first.as_ptr() as *mut RandomAccessIterator<P>);
        let last = (last.as_ptr() as *mut RandomAccessIterator<P>);
        let this = (this.as_ptr() as *mut std_deque_P__std_allocator_P__);
        'loop_: while NotEqualComparable::is_not_equal(
            (first).bind_lvalue_const(),
            (last).bind_lvalue_const(),
        ) {
            std_deque_P__std_allocator_P__::push_back_45(
                LvalueRef::bind(this),
                LvalueRef::bind(
                    &(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                        as *mut P)),
                ),
            );
            PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
        }
    }
}
impl Destructible for std_deque_P__std_allocator_P__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_deque_P__std_allocator_P__);
        std_deque_P__std_allocator_P__::clear(LvalueRef::bind(this));
        {
            let __p = (*this).slots_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<*mut P>(),
                )))
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct itimerspec {
    pub it_interval: ::libc::timespec,
    pub it_value: ::libc::timespec,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union sigval {
    pub sival_int: i32,
    pub sival_ptr: *mut ::libc::c_void,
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
        let this = (this.as_ptr() as *const std_type_info);
        return (*this).name_;
    }
    pub unsafe fn before(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_type_info);
        let other = (other.as_ptr() as *const std_type_info);
        return ((std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) < (0));
    }
    pub unsafe fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_type_info);
        let mut hash: usize = (14695981039346656037_u64 as usize);
        {
            let mut c: *const libc::c_char = (*this).name_;
            'loop_: while (((*c) as i32) != (0)) {
                'for_body: {
                    hash = ((((hash) ^ (((*c) as u8) as usize)) as u64)
                        .wrapping_mul((1099511628211_u64 as u64))
                        as usize);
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
        let this = (this.as_ptr() as *const std_type_info);
        let other = (other.as_ptr() as *const std_type_info);
        return ((std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) == (0));
    }
    unsafe fn __compare(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> i32 {
        let this = (this.as_ptr() as *const std_type_info);
        let other = (other.as_ptr() as *const std_type_info);
        let mut a: *const libc::c_char = (*this).name_;
        let mut b: *const libc::c_char = (*other).name_;
        'loop_: while (((*a) as i32) != (0)) && (((*a) as i32) == ((*b) as i32)) {
            a.prefix_inc();
            b.prefix_inc();
        }
        return ((((*a) as u8) as i32) - (((*b) as u8) as i32));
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
impl std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<Vec<libc::c_char>>>) {
        let args = (args.as_ptr() as *const Vec<libc::c_char>);
        (&raw mut (*this).__base).write(<std___cpp2rust_list_link>::default());
        (&raw mut (*this).value).write((*args).clone());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    pub __base: std___cpp2rust_list_link,
    pub value: Vec<libc::c_char>,
}
impl Upcast<std___cpp2rust_list_link>
    for std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    ) -> *mut std___cpp2rust_list_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_list_link)
    }
}
impl Downcast<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___> for std___cpp2rust_list_link { unsafe fn downcast(__p: *mut std___cpp2rust_list_link ) -> *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___  { (derived_ptr!(__p, std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) } }
impl std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        (&raw mut (*this).__base).write((*_a0).__base);
        (&raw mut (*this).value).write(std::mem::replace((&mut (*_a0).value), vec![0]));
    }
}
impl std___cpp2rust_list_node_std_array_int__2__ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<[i32; 2]>>) {
        let args = (args.as_ptr() as *const [i32; 2]);
        (&raw mut (*this).__base).write(<std___cpp2rust_list_link>::default());
        Constructor::construct(
            (&raw mut (*this).value),
            ((&raw const *(args)).bind_lvalue_const(),),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_node_std_array_int__2__ {
    pub __base: std___cpp2rust_list_link,
    pub value: [i32; 2],
}
impl Upcast<std___cpp2rust_list_link> for std___cpp2rust_list_node_std_array_int__2__ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_list_node_std_array_int__2__,
    ) -> *mut std___cpp2rust_list_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_list_link)
    }
}
impl Downcast<std___cpp2rust_list_node_std_array_int__2__> for std___cpp2rust_list_link {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_list_link,
    ) -> *mut std___cpp2rust_list_node_std_array_int__2__ {
        (derived_ptr!(__p, std___cpp2rust_list_node_std_array_int__2__, __base)
            as *mut std___cpp2rust_list_node_std_array_int__2__)
    }
}
impl std___cpp2rust_list_node_P_ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<P>>) {
        let args = (args.as_ptr() as *const P);
        (&raw mut (*this).__base).write(<std___cpp2rust_list_link>::default());
        (&raw mut (*this).value).write((*args).clone());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_list_node_P_ {
    pub __base: std___cpp2rust_list_link,
    pub value: P,
}
impl Upcast<std___cpp2rust_list_link> for std___cpp2rust_list_node_P_ {
    unsafe fn upcast(__p: *mut std___cpp2rust_list_node_P_) -> *mut std___cpp2rust_list_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_list_link)
    }
}
impl Downcast<std___cpp2rust_list_node_P_> for std___cpp2rust_list_link {
    unsafe fn downcast(__p: *mut std___cpp2rust_list_link) -> *mut std___cpp2rust_list_node_P_ {
        (derived_ptr!(__p, std___cpp2rust_list_node_P_, __base) as *mut std___cpp2rust_list_node_P_)
    }
}
impl std___cpp2rust_list_node_P_ {
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std___cpp2rust_list_node_P_>) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_list_node_P_);
        (&raw mut (*this).__base).write((*_a0).__base);
        P::constructor_3(&raw mut (*this).value, RvalueRef::bind(&mut (*_a0).value));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_
{
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_list_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Vec<libc::c_char> > { let this = (this.as_ptr() as *const std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ ); return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) . value ) ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > { let this = (this.as_ptr() as *mut std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ ); ( * this ) . __link_ = ( * ( * this ) . __link_ ) . next ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ ); let mut old : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = ( * this ) ;
;
;
( * this ) . __link_ = ( * ( * this ) . __link_ ) . next ;
return old ;
} pub unsafe fn operator_dec_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > { let this = (this.as_ptr() as *mut std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ ); ( * this ) . __link_ = ( * ( * this ) . __link_ ) . previous ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { type DifferenceType = isize ; type ValueType = Vec<libc::c_char> ; type Pointer = *mut Vec<libc::c_char> ; type Reference = LvalueRef<Vec<libc::c_char> >; type IteratorCategory = BidirectionalIteratorTag ; }
impl std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { pub unsafe fn constructor_3_1(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ ); (&raw mut (*this).__link_).write(( * other ) . __link_ ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_
{
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { }
impl IteratorTraits for std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { type DifferenceType = isize ; type ValueType = Vec<libc::c_char> ; type Pointer = *const Vec<libc::c_char> ; type Reference = LvalueRef<Const<Vec<libc::c_char> >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_iterator_std_array_int__2___false_ {
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_std_array_int__2___false_ {
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_list_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<[i32; 2]> {
        let this = (this.as_ptr() as *const std___cpp2rust_list_iterator_std_array_int__2___false_);
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_list_node_std_array_int__2__,
                __base
            ) as *mut std___cpp2rust_list_node_std_array_int__2__))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_std_array_int__2___false_> {
        let this = (this.as_ptr() as *mut std___cpp2rust_list_iterator_std_array_int__2___false_);
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_list_iterator_std_array_int__2___false_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_list_iterator_std_array_int__2___false_);
        let mut old: std___cpp2rust_list_iterator_std_array_int__2___false_ = (*this);
        (*this).__link_ = (*(*this).__link_).next;
        return old;
    }
    pub unsafe fn operator_dec_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_std_array_int__2___false_> {
        let this = (this.as_ptr() as *mut std___cpp2rust_list_iterator_std_array_int__2___false_);
        (*this).__link_ = (*(*this).__link_).previous;
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_std_array_int__2___false_ {
    type DifferenceType = isize;
    type ValueType = [i32; 2];
    type Pointer = *mut [i32; 2];
    type Reference = LvalueRef<[i32; 2]>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl std___cpp2rust_list_iterator_std_array_int__2___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_list_iterator_std_array_int__2___false_>>,
    ) {
        let other =
            (other.as_ptr() as *const std___cpp2rust_list_iterator_std_array_int__2___false_);
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_iterator_std_array_int__2___true_ {
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_std_array_int__2___true_ {}
impl IteratorTraits for std___cpp2rust_list_iterator_std_array_int__2___true_ {
    type DifferenceType = isize;
    type ValueType = [i32; 2];
    type Pointer = *const [i32; 2];
    type Reference = LvalueRef<Const<[i32; 2]>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_iterator_P__false_ {
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_P__false_ {
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_list_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<P> {
        let this = (this.as_ptr() as *const std___cpp2rust_list_iterator_P__false_);
        return LvalueRef::bind(
            &mut (*(derived_ptr!((*this).__link_, std___cpp2rust_list_node_P_, __base)
                as *mut std___cpp2rust_list_node_P_))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_P__false_> {
        let this = (this.as_ptr() as *mut std___cpp2rust_list_iterator_P__false_);
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_list_iterator_P__false_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_list_iterator_P__false_);
        let mut old: std___cpp2rust_list_iterator_P__false_ = (*this);
        (*this).__link_ = (*(*this).__link_).next;
        return old;
    }
    pub unsafe fn operator_dec_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_P__false_> {
        let this = (this.as_ptr() as *mut std___cpp2rust_list_iterator_P__false_);
        (*this).__link_ = (*(*this).__link_).previous;
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_P__false_ {
    type DifferenceType = isize;
    type ValueType = P;
    type Pointer = *mut P;
    type Reference = LvalueRef<P>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl std___cpp2rust_list_iterator_P__true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_list_iterator_P__false_>>,
    ) {
        let other = (other.as_ptr() as *const std___cpp2rust_list_iterator_P__false_);
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_iterator_P__true_ {
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_P__true_ {}
impl IteratorTraits for std___cpp2rust_list_iterator_P__true_ {
    type DifferenceType = isize;
    type ValueType = P;
    type Pointer = *const P;
    type Reference = LvalueRef<Const<P>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_eq_1(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ );
    let b = (b.as_ptr() as *const std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ );
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_eq_3(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_std_array_int__2___false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_std_array_int__2___false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_list_iterator_std_array_int__2___false_);
    let b = (b.as_ptr() as *const std___cpp2rust_list_iterator_std_array_int__2___false_);
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_eq_5(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_P__false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_P__false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_list_iterator_P__false_);
    let b = (b.as_ptr() as *const std___cpp2rust_list_iterator_P__false_);
    return (((*a).__link_) == ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____
{
    end_: *mut std___cpp2rust_list_link,
    size_: usize,
    allocator_: CxxAllocator<Vec<libc::c_char>>,
}
impl std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_6(this: *mut Self, values: ParameterObject<CxxInitializerList<Vec<libc::c_char>> >, allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>> >>, ) { let values = (values.as_ptr() as *mut CxxInitializerList<Vec<libc::c_char>> ); let allocator = (allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>> ); (&raw mut (*this).end_).write((Box::leak(Box::<std___cpp2rust_list_link >::new(<std___cpp2rust_list_link >::default() )) as *mut std___cpp2rust_list_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).allocator_).write(Default::default() ); std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__reset ( LvalueRef::bind(this ) , ) ;
{ temporary!(__tmp_12: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = ZeroInitialization::zero_init());( { let _position: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = { let mut __v: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_12 = std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_22 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _first: *const Vec<libc::c_char>  = (( * values ) ).begin() ; let _last: *const Vec<libc::c_char>  = (( * values ) ).end() ; std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::insert_52_const_class_std_basic_string_char__ptr_0 ( LvalueRef::bind(this ) , _position , _first , _last , ) } ) } ;
} pub unsafe fn begin_19 ( this: LvalueRef<Self> , ) -> std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = (this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return { let mut __v: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(&raw mut __v, ( * ( * this ) . end_ ) . next ) ;
__v } ;
} pub unsafe fn end_22 ( this: LvalueRef<Self> , ) -> std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = (this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return { let mut __v: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(&raw mut __v, ( * this ) . end_ ) ;
__v } ;
} pub unsafe fn rbegin_25 ( this: LvalueRef<Self> , ) -> std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { let this = (this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return { let mut __v: std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__  = ZeroInitialization::zero_init(); std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__::constructor_2(&raw mut __v, std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_22 ( LvalueRef::bind(this ) , ) ) ;
__v } ;
} pub unsafe fn rend_28 ( this: LvalueRef<Self> , ) -> std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { let this = (this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return { let mut __v: std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__  = ZeroInitialization::zero_init(); std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__::constructor_2(&raw mut __v, std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_19 ( LvalueRef::bind(this ) , ) ) ;
__v } ;
} pub unsafe fn front_36 ( this: LvalueRef<Self> , ) -> LvalueRef<Vec<libc::c_char> > { let this = (this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * ( * this ) . end_ ) . next , std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) . value ) ;
} pub unsafe fn back_38 ( this: LvalueRef<Self> , ) -> LvalueRef<Vec<libc::c_char> > { let this = (this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * ( * this ) . end_ ) . previous , std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) . value ) ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let mut link : *mut std___cpp2rust_list_link = ( * ( * this ) . end_ ) . next ;
;
;
'loop_: while ( ( link ) != ( ( * this ) . end_ ) ) { let mut next : *mut std___cpp2rust_list_link = ( * link ) . next ;
;
;
std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__delete ( LvalueRef::bind(this ) , (derived_ptr!(link , std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) , ) ;
link = next ;
} std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__reset ( LvalueRef::bind(this ) , ) ;
} unsafe fn __delete ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ , ) { let this = (this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); __cpp2rust_delete_21 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); ( * ( * this ) . end_ ) . next = ( * this ) . end_ ;
( * ( * this ) . end_ ) . previous = ( * this ) . end_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __link ( this: LvalueRef<Self> , mut next : *mut std___cpp2rust_list_link , mut link : *mut std___cpp2rust_list_link , ) -> std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = (this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); ( * link ) . next = next ;
( * link ) . previous = ( * next ) . previous ;
( * ( * next ) . previous ) . next = link ;
( * next ) . previous = link ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(&raw mut __v, link ) ;
__v } ;
} pub unsafe fn insert_52_const_class_std_basic_string_char__ptr_0 ( this: LvalueRef<Self> , mut position : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , mut first : *const Vec<libc::c_char> , mut last : *const Vec<libc::c_char> , ) -> std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = (this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let mut before : *mut std___cpp2rust_list_link = ( * position . __link_ ) . previous ;
;
;
'loop_: while ( ( first ) != ( last ) ) { ( { let _link: *mut std___cpp2rust_list_link  = (base_ptr!(std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__new_75_const_class_std_basic_string_char__ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( & ( * first ) ) , ) , __base) as *mut std___cpp2rust_list_link ) ; std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__link ( LvalueRef::bind(this ) , position . __link_ , _link , ) } ) ;
first .prefix_inc() ;
} return { let mut __v: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(&raw mut __v, ( * before ) . next ) ;
__v } ;
} unsafe fn __new_75_const_class_std_basic_string_char__ref ( this: LvalueRef<Self> , args: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ { let this = (this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let args = (args.as_ptr() as *const Vec<libc::c_char> ); return __cpp2rust_new_node_12 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} }
impl Destructible for std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . end_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_list_std_array_int__2___std_allocator_std_array_int__2___ {
    end_: *mut std___cpp2rust_list_link,
    size_: usize,
    allocator_: CxxAllocator<[i32; 2]>,
}
impl std_list_std_array_int__2___std_allocator_std_array_int__2___ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        values: ParameterObject<CxxInitializerList<[i32; 2]>>,
        allocator: LvalueRef<Const<CxxAllocator<[i32; 2]>>>,
    ) {
        let values = (values.as_ptr() as *mut CxxInitializerList<[i32; 2]>);
        let allocator = (allocator.as_ptr() as *const CxxAllocator<[i32; 2]>);
        (&raw mut (*this).end_).write(
            (Box::leak(Box::<std___cpp2rust_list_link>::new(
                <std___cpp2rust_list_link>::default(),
            )) as *mut std___cpp2rust_list_link),
        );
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(Default::default());
        std_list_std_array_int__2___std_allocator_std_array_int__2___::__reset(LvalueRef::bind(
            this,
        ));
        {
            temporary!(__tmp_13: std___cpp2rust_list_iterator_std_array_int__2___false_ = ZeroInitialization::zero_init());
            ({
                let _position: std___cpp2rust_list_iterator_std_array_int__2___true_ = {
                    let mut __v: std___cpp2rust_list_iterator_std_array_int__2___true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_list_iterator_std_array_int__2___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_13 = std_list_std_array_int__2___std_allocator_std_array_int__2___::end_22 ( LvalueRef::bind(this ) , ) ) )) ;
                    __v
                };
                let _first: *const [i32; 2] = (*values).begin();
                let _last: *const [i32; 2] = (*values).end();
                std_list_std_array_int__2___std_allocator_std_array_int__2___::insert_52_const_struct_std_array_int__2__ptr_0 ( LvalueRef::bind(this ) , _position , _first , _last , )
            })
        };
    }
    pub unsafe fn begin_19(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_list_iterator_std_array_int__2___false_ {
        let this =
            (this.as_ptr() as *mut std_list_std_array_int__2___std_allocator_std_array_int__2___);
        return {
            let mut __v: std___cpp2rust_list_iterator_std_array_int__2___false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_std_array_int__2___false_::constructor_2(
                &raw mut __v,
                (*(*this).end_).next,
            );
            __v
        };
    }
    pub unsafe fn end_22(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_list_iterator_std_array_int__2___false_ {
        let this =
            (this.as_ptr() as *mut std_list_std_array_int__2___std_allocator_std_array_int__2___);
        return {
            let mut __v: std___cpp2rust_list_iterator_std_array_int__2___false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_std_array_int__2___false_::constructor_2(
                &raw mut __v,
                (*this).end_,
            );
            __v
        };
    }
    pub unsafe fn rbegin_25(
        this: LvalueRef<Self>,
    ) -> std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__ {
        let this =
            (this.as_ptr() as *mut std_list_std_array_int__2___std_allocator_std_array_int__2___);
        return {
            let mut __v: std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__  = ZeroInitialization::zero_init();
            std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__::constructor_2(&raw mut __v, std_list_std_array_int__2___std_allocator_std_array_int__2___::end_22 ( LvalueRef::bind(this ) , ) ) ;
            __v
        };
    }
    pub unsafe fn rend_28(
        this: LvalueRef<Self>,
    ) -> std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__ {
        let this =
            (this.as_ptr() as *mut std_list_std_array_int__2___std_allocator_std_array_int__2___);
        return {
            let mut __v: std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__  = ZeroInitialization::zero_init();
            std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__::constructor_2(&raw mut __v, std_list_std_array_int__2___std_allocator_std_array_int__2___::begin_19 ( LvalueRef::bind(this ) , ) ) ;
            __v
        };
    }
    pub unsafe fn front_36(this: LvalueRef<Self>) -> LvalueRef<[i32; 2]> {
        let this =
            (this.as_ptr() as *mut std_list_std_array_int__2___std_allocator_std_array_int__2___);
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*(*this).end_).next,
                std___cpp2rust_list_node_std_array_int__2__,
                __base
            ) as *mut std___cpp2rust_list_node_std_array_int__2__))
                .value,
        );
    }
    pub unsafe fn back_38(this: LvalueRef<Self>) -> LvalueRef<[i32; 2]> {
        let this =
            (this.as_ptr() as *mut std_list_std_array_int__2___std_allocator_std_array_int__2___);
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*(*this).end_).previous,
                std___cpp2rust_list_node_std_array_int__2__,
                __base
            ) as *mut std___cpp2rust_list_node_std_array_int__2__))
                .value,
        );
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this =
            (this.as_ptr() as *mut std_list_std_array_int__2___std_allocator_std_array_int__2___);
        let mut link: *mut std___cpp2rust_list_link = (*(*this).end_).next;
        'loop_: while ((link) != ((*this).end_)) {
            let mut next: *mut std___cpp2rust_list_link = (*link).next;
            std_list_std_array_int__2___std_allocator_std_array_int__2___::__delete(
                LvalueRef::bind(this),
                (derived_ptr!(link, std___cpp2rust_list_node_std_array_int__2__, __base)
                    as *mut std___cpp2rust_list_node_std_array_int__2__),
            );
            link = next;
        }
        std_list_std_array_int__2___std_allocator_std_array_int__2___::__reset(LvalueRef::bind(
            this,
        ));
    }
    unsafe fn __delete(
        this: LvalueRef<Self>,
        mut node: *mut std___cpp2rust_list_node_std_array_int__2__,
    ) {
        let this =
            (this.as_ptr() as *mut std_list_std_array_int__2___std_allocator_std_array_int__2___);
        __cpp2rust_delete_23(LvalueRef::bind(&(*this).allocator_), node);
    }
    unsafe fn __reset(this: LvalueRef<Self>) {
        let this =
            (this.as_ptr() as *mut std_list_std_array_int__2___std_allocator_std_array_int__2___);
        (*(*this).end_).next = (*this).end_;
        (*(*this).end_).previous = (*this).end_;
        (*this).size_ = 0_usize;
    }
    unsafe fn __link(
        this: LvalueRef<Self>,
        mut next: *mut std___cpp2rust_list_link,
        mut link: *mut std___cpp2rust_list_link,
    ) -> std___cpp2rust_list_iterator_std_array_int__2___false_ {
        let this =
            (this.as_ptr() as *mut std_list_std_array_int__2___std_allocator_std_array_int__2___);
        (*link).next = next;
        (*link).previous = (*next).previous;
        (*(*next).previous).next = link;
        (*next).previous = link;
        (*this).size_.prefix_inc();
        return {
            let mut __v: std___cpp2rust_list_iterator_std_array_int__2___false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_std_array_int__2___false_::constructor_2(
                &raw mut __v,
                link,
            );
            __v
        };
    }
    pub unsafe fn insert_52_const_struct_std_array_int__2__ptr_0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_std_array_int__2___true_,
        mut first: *const [i32; 2],
        mut last: *const [i32; 2],
    ) -> std___cpp2rust_list_iterator_std_array_int__2___false_ {
        let this =
            (this.as_ptr() as *mut std_list_std_array_int__2___std_allocator_std_array_int__2___);
        let mut before: *mut std___cpp2rust_list_link = (*position.__link_).previous;
        'loop_: while ((first) != (last)) {
            ({
                let _link: *mut std___cpp2rust_list_link  = (base_ptr!(std_list_std_array_int__2___std_allocator_std_array_int__2___::__new_75_const_struct_std_array_int__2__ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( & ( * first ) ) , ) , __base) as *mut std___cpp2rust_list_link ) ;
                std_list_std_array_int__2___std_allocator_std_array_int__2___::__link(
                    LvalueRef::bind(this),
                    position.__link_,
                    _link,
                )
            });
            first.prefix_inc();
        }
        return {
            let mut __v: std___cpp2rust_list_iterator_std_array_int__2___false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_std_array_int__2___false_::constructor_2(
                &raw mut __v,
                (*before).next,
            );
            __v
        };
    }
    unsafe fn __new_75_const_struct_std_array_int__2__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<[i32; 2]>>,
    ) -> *mut std___cpp2rust_list_node_std_array_int__2__ {
        let this =
            (this.as_ptr() as *mut std_list_std_array_int__2___std_allocator_std_array_int__2___);
        let args = (args.as_ptr() as *const [i32; 2]);
        return __cpp2rust_new_node_14(LvalueRef::bind(&(*this).allocator_), LvalueRef::bind(args));
    }
}
impl Destructible for std_list_std_array_int__2___std_allocator_std_array_int__2___ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =
            (this.as_ptr() as *mut std_list_std_array_int__2___std_allocator_std_array_int__2___);
        std_list_std_array_int__2___std_allocator_std_array_int__2___::clear(LvalueRef::bind(this));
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
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_list_P__std_allocator_P__ {
    end_: *mut std___cpp2rust_list_link,
    size_: usize,
    allocator_: CxxAllocator<P>,
}
impl std_list_P__std_allocator_P__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        values: ParameterObject<CxxInitializerList<P>>,
        allocator: LvalueRef<Const<CxxAllocator<P>>>,
    ) {
        let values = (values.as_ptr() as *mut CxxInitializerList<P>);
        let allocator = (allocator.as_ptr() as *const CxxAllocator<P>);
        (&raw mut (*this).end_).write(
            (Box::leak(Box::<std___cpp2rust_list_link>::new(
                <std___cpp2rust_list_link>::default(),
            )) as *mut std___cpp2rust_list_link),
        );
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(Default::default());
        std_list_P__std_allocator_P__::__reset(LvalueRef::bind(this));
        {
            temporary!(__tmp_14: std___cpp2rust_list_iterator_P__false_ = ZeroInitialization::zero_init());
            ({
                let _position: std___cpp2rust_list_iterator_P__true_ = {
                    let mut __v: std___cpp2rust_list_iterator_P__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_list_iterator_P__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_14 =
                                std_list_P__std_allocator_P__::end_22(LvalueRef::bind(this),)
                        )),
                    );
                    __v
                };
                let _first: *const P = (*values).begin();
                let _last: *const P = (*values).end();
                std_list_P__std_allocator_P__::insert_52_const_struct_P_ptr_0(
                    LvalueRef::bind(this),
                    _position,
                    _first,
                    _last,
                )
            })
        };
    }
    pub unsafe fn begin_19(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_P__false_ {
        let this = (this.as_ptr() as *mut std_list_P__std_allocator_P__);
        return {
            let mut __v: std___cpp2rust_list_iterator_P__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_P__false_::constructor_2(
                &raw mut __v,
                (*(*this).end_).next,
            );
            __v
        };
    }
    pub unsafe fn end_22(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_P__false_ {
        let this = (this.as_ptr() as *mut std_list_P__std_allocator_P__);
        return {
            let mut __v: std___cpp2rust_list_iterator_P__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_P__false_::constructor_2(&raw mut __v, (*this).end_);
            __v
        };
    }
    pub unsafe fn rbegin_25(
        this: LvalueRef<Self>,
    ) -> std_reverse_iterator_std___cpp2rust_list_iterator_P__false__ {
        let this = (this.as_ptr() as *mut std_list_P__std_allocator_P__);
        return {
            let mut __v: std_reverse_iterator_std___cpp2rust_list_iterator_P__false__ =
                ZeroInitialization::zero_init();
            std_reverse_iterator_std___cpp2rust_list_iterator_P__false__::constructor_2(
                &raw mut __v,
                std_list_P__std_allocator_P__::end_22(LvalueRef::bind(this)),
            );
            __v
        };
    }
    pub unsafe fn rend_28(
        this: LvalueRef<Self>,
    ) -> std_reverse_iterator_std___cpp2rust_list_iterator_P__false__ {
        let this = (this.as_ptr() as *mut std_list_P__std_allocator_P__);
        return {
            let mut __v: std_reverse_iterator_std___cpp2rust_list_iterator_P__false__ =
                ZeroInitialization::zero_init();
            std_reverse_iterator_std___cpp2rust_list_iterator_P__false__::constructor_2(
                &raw mut __v,
                std_list_P__std_allocator_P__::begin_19(LvalueRef::bind(this)),
            );
            __v
        };
    }
    pub unsafe fn front_36(this: LvalueRef<Self>) -> LvalueRef<P> {
        let this = (this.as_ptr() as *mut std_list_P__std_allocator_P__);
        return LvalueRef::bind(
            &mut (*(derived_ptr!((*(*this).end_).next, std___cpp2rust_list_node_P_, __base)
                as *mut std___cpp2rust_list_node_P_))
                .value,
        );
    }
    pub unsafe fn back_38(this: LvalueRef<Self>) -> LvalueRef<P> {
        let this = (this.as_ptr() as *mut std_list_P__std_allocator_P__);
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*(*this).end_).previous,
                std___cpp2rust_list_node_P_,
                __base
            ) as *mut std___cpp2rust_list_node_P_))
                .value,
        );
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_list_P__std_allocator_P__);
        let mut link: *mut std___cpp2rust_list_link = (*(*this).end_).next;
        'loop_: while ((link) != ((*this).end_)) {
            let mut next: *mut std___cpp2rust_list_link = (*link).next;
            std_list_P__std_allocator_P__::__delete(
                LvalueRef::bind(this),
                (derived_ptr!(link, std___cpp2rust_list_node_P_, __base)
                    as *mut std___cpp2rust_list_node_P_),
            );
            link = next;
        }
        std_list_P__std_allocator_P__::__reset(LvalueRef::bind(this));
    }
    unsafe fn __delete(this: LvalueRef<Self>, mut node: *mut std___cpp2rust_list_node_P_) {
        let this = (this.as_ptr() as *mut std_list_P__std_allocator_P__);
        __cpp2rust_delete_25(LvalueRef::bind(&(*this).allocator_), node);
    }
    unsafe fn __reset(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_list_P__std_allocator_P__);
        (*(*this).end_).next = (*this).end_;
        (*(*this).end_).previous = (*this).end_;
        (*this).size_ = 0_usize;
    }
    unsafe fn __link(
        this: LvalueRef<Self>,
        mut next: *mut std___cpp2rust_list_link,
        mut link: *mut std___cpp2rust_list_link,
    ) -> std___cpp2rust_list_iterator_P__false_ {
        let this = (this.as_ptr() as *mut std_list_P__std_allocator_P__);
        (*link).next = next;
        (*link).previous = (*next).previous;
        (*(*next).previous).next = link;
        (*next).previous = link;
        (*this).size_.prefix_inc();
        return {
            let mut __v: std___cpp2rust_list_iterator_P__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_P__false_::constructor_2(&raw mut __v, link);
            __v
        };
    }
    pub unsafe fn insert_52_const_struct_P_ptr_0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_P__true_,
        mut first: *const P,
        mut last: *const P,
    ) -> std___cpp2rust_list_iterator_P__false_ {
        let this = (this.as_ptr() as *mut std_list_P__std_allocator_P__);
        let mut before: *mut std___cpp2rust_list_link = (*position.__link_).previous;
        'loop_: while ((first) != (last)) {
            ({
                let _link: *mut std___cpp2rust_list_link = (base_ptr!(
                    std_list_P__std_allocator_P__::__new_75_const_struct_P_ref(
                        LvalueRef::bind(this),
                        LvalueRef::bind(&(*first)),
                    ),
                    __base
                )
                    as *mut std___cpp2rust_list_link);
                std_list_P__std_allocator_P__::__link(
                    LvalueRef::bind(this),
                    position.__link_,
                    _link,
                )
            });
            first.prefix_inc();
        }
        return {
            let mut __v: std___cpp2rust_list_iterator_P__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_P__false_::constructor_2(&raw mut __v, (*before).next);
            __v
        };
    }
    unsafe fn __new_75_const_struct_P_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<P>>,
    ) -> *mut std___cpp2rust_list_node_P_ {
        let this = (this.as_ptr() as *mut std_list_P__std_allocator_P__);
        let args = (args.as_ptr() as *const P);
        return __cpp2rust_new_node_16(LvalueRef::bind(&(*this).allocator_), LvalueRef::bind(args));
    }
}
impl Destructible for std_list_P__std_allocator_P__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_list_P__std_allocator_P__);
        std_list_P__std_allocator_P__::clear(LvalueRef::bind(this));
        {
            let __p = (*this).end_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
impl std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Vec<libc::c_char>) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___::__new_block_40_class_std_basic_string_char_ ( p , FalseType , ) );
        std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___::__share_this_44_class_std_basic_string_char_ ( LvalueRef::bind(this ) , p , ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pointer_: *mut Vec<libc::c_char>,
    block_: *mut std___control_block,
}
impl std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Vec<libc::c_char>> {
        let this = (this.as_ptr() as *const std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        return LvalueRef::bind(&mut (*(*this).pointer_));
    }
    unsafe fn __new_block_40_class_std_basic_string_char_(
        mut p: *mut Vec<libc::c_char>,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<Vec<libc::c_char>>()) > (0_usize)),
            "sizeof(U) > 0"
        );;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(
                (base_ptr!(
                    {
                        let __p: *mut std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___  = Box::leak(Box::new(<std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::zero_init()));
                        std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1(__p, p ) ;
                        __p
                    },
                    __base
                ) as *mut std___control_block),
            );
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = p;
                    if !__p.is_null() {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __share_43_class_std_basic_string_char__struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut Vec<libc::c_char>,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
    }
    unsafe fn __share_this_44_class_std_basic_string_char_(
        this: LvalueRef<Self>,
        mut p: *mut Vec<libc::c_char>,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___::__share_43_class_std_basic_string_char__struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this ) , p , FalseType , 0_i64 , ) ;
    }
}
impl Destructible
    for std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        std___control_block::release((*this).block_);
    }
}
impl std_shared_ptr_std_array_int__2__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut [i32; 2]) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(
            std_shared_ptr_std_array_int__2__::__new_block_40_struct_std_array_int__2_(
                p, FalseType,
            ),
        );
        std_shared_ptr_std_array_int__2__::__share_this_44_struct_std_array_int__2_(
            LvalueRef::bind(this),
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_std_array_int__2__ {
    pointer_: *mut [i32; 2],
    block_: *mut std___control_block,
}
impl std_shared_ptr_std_array_int__2__ {
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<[i32; 2]> {
        let this = (this.as_ptr() as *const std_shared_ptr_std_array_int__2__);
        return LvalueRef::bind(&mut (*(*this).pointer_));
    }
    unsafe fn __new_block_40_struct_std_array_int__2_(
        mut p: *mut [i32; 2],
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<[i32; 2]>()) > (0_usize)),
            "sizeof(U) > 0"
        );;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(
                (base_ptr!(
                    {
                        let __p: *mut std___pointer_block_std_array_int__2__ = Box::leak(Box::new(
                            <std___pointer_block_std_array_int__2__>::zero_init(),
                        ));
                        std___pointer_block_std_array_int__2__::constructor_1(__p, p);
                        __p
                    },
                    __base
                ) as *mut std___control_block),
            );
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = p;
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __share_43_struct_std_array_int__2__struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut [i32; 2],
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_std_array_int__2__);
    }
    unsafe fn __share_this_44_struct_std_array_int__2_(
        this: LvalueRef<Self>,
        mut p: *mut [i32; 2],
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_std_array_int__2__);
        std_shared_ptr_std_array_int__2__::__share_43_struct_std_array_int__2__struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this ) , p , FalseType , 0_i64 , ) ;
    }
}
impl Destructible for std_shared_ptr_std_array_int__2__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_shared_ptr_std_array_int__2__);
        std___control_block::release((*this).block_);
    }
}
impl std_shared_ptr_P_ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut P) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(std_shared_ptr_P_::__new_block_40_struct_P(p, FalseType));
        std_shared_ptr_P_::__share_this_44_struct_P(LvalueRef::bind(this), p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_P_ {
    pointer_: *mut P,
    block_: *mut std___control_block,
}
impl std_shared_ptr_P_ {
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<P> {
        let this = (this.as_ptr() as *const std_shared_ptr_P_);
        return LvalueRef::bind(&mut (*(*this).pointer_));
    }
    unsafe fn __new_block_40_struct_P(
        mut p: *mut P,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(((::std::mem::size_of::<P>()) > (0_usize)), "sizeof(U) > 0");;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(
                (base_ptr!(
                    {
                        let __p: *mut std___pointer_block_P_ =
                            Box::leak(Box::new(<std___pointer_block_P_>::zero_init()));
                        std___pointer_block_P_::constructor_1(__p, p);
                        __p
                    },
                    __base
                ) as *mut std___control_block),
            );
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = p;
                    if !__p.is_null() {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __share_43_struct_P_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut P,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = (this.as_ptr() as *mut std_shared_ptr_P_);
    }
    unsafe fn __share_this_44_struct_P(this: LvalueRef<Self>, mut p: *mut P) {
        let this = (this.as_ptr() as *mut std_shared_ptr_P_);
        std_shared_ptr_P_::__share_43_struct_P_struct_std_integral_constant__Bool__false_(
            LvalueRef::bind(this),
            p,
            FalseType,
            0_i64,
        );
    }
}
impl Destructible for std_shared_ptr_P_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_shared_ptr_P_);
        std___control_block::release((*this).block_);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___control_block {
    pub __vptr: VPtr<std___control_block_VTable>,
    pub uses: i64,
    pub weak_uses: i64,
}
pub struct std___control_block_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std___control_block, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___control_block),
    pub __destroy: unsafe fn(*mut std___control_block),
    pub dispose: unsafe fn(LvalueRef<std___control_block>),
    pub deleter: unsafe fn(
        LvalueRef<std___control_block>,
        LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void,
}
impl std___control_block {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___control_block>(c"St15__control_block"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        dispose: |__this| pure_virtual_call(),
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind((__this.as_ptr() as *mut std___control_block)),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___control_block>) {
        let __f = (*(this.as_ptr() as *mut std___control_block))
            .__vptr
            .get()
            .dispose;
        __f(this)
    }
    pub unsafe fn deleter_virtual(
        this: LvalueRef<std___control_block>,
        __a0: LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void {
        let __f = (*(this.as_ptr() as *mut std___control_block))
            .__vptr
            .get()
            .deleter;
        __f(this, __a0)
    }
}
impl Polymorphic for std___control_block {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___control_block) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std___control_block);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___control_block {
    unsafe fn delete_virtual(__p: *mut std___control_block) {
        let __p = (__p as *mut std___control_block);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___control_block {
    unsafe fn destroy_virtual(this: LvalueRef<std___control_block>) {
        let __p = (this.as_ptr() as *mut std___control_block);
        let __p = (__p as *mut std___control_block);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___control_block {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        (&raw mut (*this).uses).write(1_i64);
        (&raw mut (*this).weak_uses).write(1_i64);
    }
    pub unsafe fn deleter(
        this: LvalueRef<Self>,
        _a0: LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void {
        let this = (this.as_ptr() as *mut std___control_block);
        let _a0 = (_a0.as_ptr() as *const std_type_info);
        return std::ptr::null_mut();
    }
    pub unsafe fn acquire(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            (*block).uses = (((*block).uses) + (1_i64));
        }
    }
    pub unsafe fn release(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            (*block).uses = (((*block).uses) - (1_i64));
            if (((*block).uses) == (0_i64)) {
                std___control_block::dispose_virtual(LvalueRef::bind(&raw mut (*block)));
                std___control_block::release_weak(block);
            }
        }
    }
    pub unsafe fn acquire_weak(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            (*block).weak_uses = (((*block).weak_uses) + (1_i64));
        }
    }
    pub unsafe fn release_weak(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            (*block).weak_uses = (((*block).weak_uses) - (1_i64));
            if (((*block).weak_uses) == (0_i64)) {
                {
                    let __p = block;
                    if !__p.is_null() {
                        let __p = (__p as *mut std___control_block);
                        let __f = (*__p).__vptr.get().__delete;
                        __f(__p);
                    }
                };
            }
        }
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___control_block>>) {
        let _a0 = (_a0.as_ptr() as *const std___control_block);
        (&raw mut (*this).__vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        (&raw mut (*this).uses).write((*_a0).uses);
        (&raw mut (*this).weak_uses).write((*_a0).weak_uses);
    }
}
impl Destructible for std___control_block {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___control_block);
        (&raw mut (*this).__vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub __base: std___control_block,
    pointer_: *mut Vec<libc::c_char>,
}
impl std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<
            std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >(
            c"St15__pointer_blockINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEE"
        ),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___>() { return __p.cast(); }
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return (base_ptr!(__p, __base) as *mut std___control_block).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___::dispose(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___control_block ), std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___ )), )
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind((__this.as_ptr() as *mut std___control_block)),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(
        this: LvalueRef<
            std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___ ), __base) as *mut std___control_block )), )
    }
}
impl Upcast<std___control_block>
    for std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn upcast(
        __p: *mut std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    ) -> *mut std___control_block {
        (base_ptr!(__p, __base) as *mut std___control_block)
    }
}
impl
    Downcast<
        std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    > for std___control_block
{
    unsafe fn downcast(
        __p: *mut std___control_block,
    ) -> *mut std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        (derived_ptr!(__p, std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___ )
    }
}
impl Polymorphic
    for std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    unsafe fn delete_virtual(
        __p: *mut std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    ) {
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    unsafe fn destroy_virtual(
        this: LvalueRef<
            std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let __p = (this.as_ptr() as *mut std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut Vec<libc::c_char>) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<
            std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___pointer_block_std_array_int__2__ {
    pub __base: std___control_block,
    pointer_: *mut [i32; 2],
}
impl std___pointer_block_std_array_int__2__ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_std_array_int__2__>(
            c"St15__pointer_blockISt5arrayIiLm2EEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_std_array_int__2__, __base)
                as *mut std___pointer_block_std_array_int__2__);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_std_array_int__2__>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return (base_ptr!(__p, __base) as *mut std___control_block).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_std_array_int__2__, __base)
                as *mut std___pointer_block_std_array_int__2__);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_std_array_int__2__, __base)
                as *mut std___pointer_block_std_array_int__2__);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___pointer_block_std_array_int__2__::dispose(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *mut std___control_block),
                    std___pointer_block_std_array_int__2__,
                    __base
                ) as *mut std___pointer_block_std_array_int__2__),
            ))
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind((__this.as_ptr() as *mut std___control_block)),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_std_array_int__2__>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr() as *mut std___pointer_block_std_array_int__2__),
                __base
            ) as *mut std___control_block),
        ))
    }
}
impl Upcast<std___control_block> for std___pointer_block_std_array_int__2__ {
    unsafe fn upcast(__p: *mut std___pointer_block_std_array_int__2__) -> *mut std___control_block {
        (base_ptr!(__p, __base) as *mut std___control_block)
    }
}
impl Downcast<std___pointer_block_std_array_int__2__> for std___control_block {
    unsafe fn downcast(
        __p: *mut std___control_block,
    ) -> *mut std___pointer_block_std_array_int__2__ {
        (derived_ptr!(__p, std___pointer_block_std_array_int__2__, __base)
            as *mut std___pointer_block_std_array_int__2__)
    }
}
impl Polymorphic for std___pointer_block_std_array_int__2__ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___pointer_block_std_array_int__2__,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___pointer_block_std_array_int__2__ {
    unsafe fn delete_virtual(__p: *mut std___pointer_block_std_array_int__2__) {
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_std_array_int__2__ {
    unsafe fn destroy_virtual(this: LvalueRef<std___pointer_block_std_array_int__2__>) {
        let __p = (this.as_ptr() as *mut std___pointer_block_std_array_int__2__);
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_std_array_int__2__ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut [i32; 2]) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std_array_int__2__::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___pointer_block_std_array_int__2__);
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___pointer_block_std_array_int__2__>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___pointer_block_std_array_int__2__);
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std_array_int__2__::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___pointer_block_std_array_int__2__>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___pointer_block_std_array_int__2__);
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std_array_int__2__::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___pointer_block_P_ {
    pub __base: std___control_block,
    pointer_: *mut P,
}
impl std___pointer_block_P_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_P_>(c"St15__pointer_blockI1PE"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_P_, __base)
                as *mut std___pointer_block_P_);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_P_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return (base_ptr!(__p, __base) as *mut std___control_block).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_P_, __base)
                as *mut std___pointer_block_P_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___pointer_block_P_, __base)
                as *mut std___pointer_block_P_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___pointer_block_P_::dispose(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *mut std___control_block),
                    std___pointer_block_P_,
                    __base
                ) as *mut std___pointer_block_P_),
            ))
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind((__this.as_ptr() as *mut std___control_block)),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_P_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *mut std___pointer_block_P_), __base)
                as *mut std___control_block),
        ))
    }
}
impl Upcast<std___control_block> for std___pointer_block_P_ {
    unsafe fn upcast(__p: *mut std___pointer_block_P_) -> *mut std___control_block {
        (base_ptr!(__p, __base) as *mut std___control_block)
    }
}
impl Downcast<std___pointer_block_P_> for std___control_block {
    unsafe fn downcast(__p: *mut std___control_block) -> *mut std___pointer_block_P_ {
        (derived_ptr!(__p, std___pointer_block_P_, __base) as *mut std___pointer_block_P_)
    }
}
impl Polymorphic for std___pointer_block_P_ {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___pointer_block_P_) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___pointer_block_P_ {
    unsafe fn delete_virtual(__p: *mut std___pointer_block_P_) {
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_P_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___pointer_block_P_>) {
        let __p = (this.as_ptr() as *mut std___pointer_block_P_);
        let __p = (base_ptr!(__p, __base) as *mut std___control_block);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_P_ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut P) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_P_::__VTABLE_0));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___pointer_block_P_);
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___pointer_block_P_>>) {
        let _a0 = (_a0.as_ptr() as *const std___pointer_block_P_);
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_P_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___pointer_block_P_>) {
        let _a0 = (_a0.as_ptr() as *mut std___pointer_block_P_);
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_P_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
}
impl std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_shared_ptr_std_array_int__2__ {}
impl std_shared_ptr_P_ {}
pub unsafe fn make_shared_27(
    __return: *mut std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    args: LvalueRef<Vec<libc::c_char>>,
) {
    let args = (args.as_ptr() as *mut Vec<libc::c_char>);
    let mut p: *mut Vec<libc::c_char> =
        (Box::leak(Box::new((*args).clone())) as *mut Vec<libc::c_char>);
    std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_3_1(__return, p ) ;
    return;
}
pub unsafe fn make_shared_28(
    __return: *mut std_shared_ptr_std_array_int__2__,
    args: LvalueRef<[i32; 2]>,
) {
    let args = (args.as_ptr() as *mut [i32; 2]);
    let mut p: *mut [i32; 2] = {
        let __p: *mut [i32; 2] = Box::leak(Box::new(<[i32; 2]>::zero_init()));
        Constructor::construct((__p), ((&raw const *(args)).bind_lvalue_const(),));
        __p
    };
    std_shared_ptr_std_array_int__2__::constructor_3_1(__return, p);
    return;
}
pub unsafe fn make_shared_29(__return: *mut std_shared_ptr_P_, args: LvalueRef<P>) {
    let args = (args.as_ptr() as *mut P);
    let mut p: *mut P = (Box::leak(Box::new((*args).clone())) as *mut P);
    std_shared_ptr_P_::constructor_3_1(__return, p);
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_nullopt_t {
    __empty: u8,
}
impl std_nullopt_t {
    pub unsafe fn constructor_1(this: *mut Self, mut _a0: i32) {
        (&raw mut (*this).__empty).write(0);
    }
}
impl std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_6_1(this: *mut Self, value: LvalueRef<Vec<libc::c_char>>) {
        let value = (value.as_ptr() as *mut Vec<libc::c_char>);
        (&raw mut (*this).value_)
            .write((Box::leak(Box::new((*value).clone())) as *mut Vec<libc::c_char>));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    value_: *mut Vec<libc::c_char>,
}
impl std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn operator_deref_26(this: LvalueRef<Self>) -> LvalueRef<Vec<libc::c_char>> {
        let this = (this.as_ptr() as *mut std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        return LvalueRef::bind(&mut (*(*this).value_));
    }
    pub unsafe fn operator_assign_16_class_std_basic_string_char__ref_0(
        this: LvalueRef<Self>,
        value: LvalueRef<Vec<libc::c_char>>,
    ) -> LvalueRef<std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___>
    {
        let this = (this.as_ptr() as *mut std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        let value = (value.as_ptr() as *mut Vec<libc::c_char>);
        if !(((*this).value_).is_null()) {
            {
                (*(*this).value_) = ((*value).clone());
            };
        } else {
            (*this).value_ = (Box::leak(Box::new((*value).clone())) as *mut Vec<libc::c_char>);
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible
    for std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        {
            let __p = (*this).value_;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl std_optional_std_array_int__2__ {
    pub unsafe fn constructor_6_1(this: *mut Self, value: LvalueRef<[i32; 2]>) {
        let value = (value.as_ptr() as *mut [i32; 2]);
        (&raw mut (*this).value_).write({
            let __p: *mut [i32; 2] = Box::leak(Box::new(<[i32; 2]>::zero_init()));
            Constructor::construct((__p), ((&raw const *(value)).bind_lvalue_const(),));
            __p
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_optional_std_array_int__2__ {
    value_: *mut [i32; 2],
}
impl std_optional_std_array_int__2__ {
    pub unsafe fn operator_deref_26(this: LvalueRef<Self>) -> LvalueRef<[i32; 2]> {
        let this = (this.as_ptr() as *mut std_optional_std_array_int__2__);
        return LvalueRef::bind(&mut (*(*this).value_));
    }
    pub unsafe fn operator_assign_16_struct_std_array_int__2__ref_0(
        this: LvalueRef<Self>,
        value: LvalueRef<[i32; 2]>,
    ) -> LvalueRef<std_optional_std_array_int__2__> {
        let this = (this.as_ptr() as *mut std_optional_std_array_int__2__);
        let value = (value.as_ptr() as *mut [i32; 2]);
        if !(((*this).value_).is_null()) {
            {
                for __i in 0..2 {
                    assign!((*(&mut (*this)).value_)[__i] = (&(*value))[__i]);
                }
            };
        } else {
            (*this).value_ = {
                let __p: *mut [i32; 2] = Box::leak(Box::new(<[i32; 2]>::zero_init()));
                Constructor::construct((__p), ((&raw const *(value)).bind_lvalue_const(),));
                __p
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for std_optional_std_array_int__2__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_optional_std_array_int__2__);
        {
            let __p = (*this).value_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl std_optional_P_ {
    pub unsafe fn constructor_6_1(this: *mut Self, value: LvalueRef<P>) {
        let value = (value.as_ptr() as *mut P);
        (&raw mut (*this).value_).write((Box::leak(Box::new((*value).clone())) as *mut P));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_optional_P_ {
    value_: *mut P,
}
impl std_optional_P_ {
    pub unsafe fn operator_deref_26(this: LvalueRef<Self>) -> LvalueRef<P> {
        let this = (this.as_ptr() as *mut std_optional_P_);
        return LvalueRef::bind(&mut (*(*this).value_));
    }
    pub unsafe fn operator_assign_16_struct_P_ref_0(
        this: LvalueRef<Self>,
        value: LvalueRef<P>,
    ) -> LvalueRef<std_optional_P_> {
        let this = (this.as_ptr() as *mut std_optional_P_);
        let value = (value.as_ptr() as *mut P);
        if !(((*this).value_).is_null()) {
            assign!((*(*this).value_) = (*value));
        } else {
            (*this).value_ = (Box::leak(Box::new((*value).clone())) as *mut P);
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for std_optional_P_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_optional_P_);
        {
            let __p = (*this).value_;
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
pub struct std_cpp2rust_optional_unusable {
    __empty: u8,
}
impl std_cpp2rust_optional_unusable {}
impl std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_optional_std_array_int__2__ {}
impl std_optional_P_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct P {
    pub x: i32,
    pub s: Vec<libc::c_char>,
}
impl P {
    pub unsafe fn operator_lt(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<P>>) -> bool {
        let this = (this.as_ptr() as *const P);
        let o = (o.as_ptr() as *const P);
        return (((*this).x) < ((*o).x));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<P>) {
        let _a0 = (_a0.as_ptr() as *mut P);
        (&raw mut (*this).x).write((*_a0).x);
        (&raw mut (*this).s).write(std::mem::replace((&mut (*_a0).s), vec![0]));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).x).write(0_i32);
        (&raw mut (*this).s).write(vec![0]);
    }
}
pub unsafe fn copies_30(
    a: ParameterObject<Vec<libc::c_char>>,
    b: ParameterObject<Vec<libc::c_char>>,
) -> i32 {
    let a = (a.as_ptr() as *mut Vec<libc::c_char>);
    let b = (b.as_ptr() as *mut Vec<libc::c_char>);
    object!(l, (std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ), |l| { temporary!(__tmp_16: [ Vec<libc::c_char> ; 2] = ZeroInitialization::zero_init());temporary!(__tmp_15: CxxInitializerList<Vec<libc::c_char>> = ZeroInitialization::zero_init());temporary!(__tmp_17: CxxAllocator<Vec<libc::c_char>> = ZeroInitialization::zero_init());std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_6(l, ParameterObject::bind(temporary!(__tmp_15 = CxxInitializerList::new(((temporary!(__tmp_16 = [ (( * a ) ).clone() , (( * b ) ).clone() , ] )  as *const Vec<libc::c_char> )), 2) )) , LvalueRef::bind(temporary!(__tmp_17 = CxxAllocator::zero_init() ) ))  });
    object!(v, (CxxVector<Vec<libc::c_char>>), |v| {
        temporary!(__tmp_18: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_19: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = ZeroInitialization::zero_init());
        {
            Constructor::construct((v), ());
            let mut __pos = (*(v)).end();
            CxxVector::<Vec<libc::c_char> , CxxAllocator<Vec<libc::c_char>> >::insert_iterators( (v).bind_lvalue(), ParameterObject::bind(&raw mut __pos), (temporary!(__tmp_18 = std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_19 ( LvalueRef::bind(&raw mut l ) , ) )).bind_parameter_object(), (temporary!(__tmp_19 = std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_22 ( LvalueRef::bind(&raw mut l ) , ) )).bind_parameter_object(), );
        }
    });
    CxxVector::reserve((&mut v).bind_lvalue(), (64_usize));
    CxxVector::assign_iterators((& mut v ).bind_lvalue(), (& mut (std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_19 ( LvalueRef::bind(&raw mut l ) , ) )).bind_parameter_object(), (& mut (std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_22 ( LvalueRef::bind(&raw mut l ) , ) )).bind_parameter_object()) ;
    CxxVector::assign_iterators((& mut v ).bind_lvalue(), (& mut (std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::rbegin_25 ( LvalueRef::bind(&raw mut l ) , ) )).bind_parameter_object(), (& mut (std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::rend_28 ( LvalueRef::bind(&raw mut l ) , ) )).bind_parameter_object()) ;
    {
        temporary!(__tmp_21: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_20: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        CxxVector::insert_iterators((& mut v ).bind_lvalue(), (temporary!(__tmp_20, Constructor::construct((&raw mut __tmp_20), ((temporary!(__tmp_21, Addition::addition((&raw mut __tmp_21), (& mut ((v ).begin() )).bind_lvalue_const(), (&(1_isize )).bind_lvalue_const()) )).bind_lvalue_const(),)) )).bind_parameter_object(), (& mut (std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_19 ( LvalueRef::bind(&raw mut l ) , ) )).bind_parameter_object(), (& mut (std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_22 ( LvalueRef::bind(&raw mut l ) , ) )).bind_parameter_object())
    };
    let r: *mut Vec<libc::c_char> = &mut (*(v).element((0_usize)));
    CxxVector::push_back((&mut v).bind_lvalue(), (r).bind_lvalue_const());
    &mut *CxxVector::emplace_back(
        (&mut v).bind_lvalue(),
        (<LvalueRef<Vec<libc::c_char>>>::bind(r),),
    );
    let c: *const Vec<libc::c_char> = r;
    &mut *CxxVector::emplace_back(
        (&mut v).bind_lvalue(),
        (<LvalueRef<Const<Vec<libc::c_char>>>>::bind(c),),
    );
    &mut *CxxVector::emplace_back(
        (&mut v).bind_lvalue(),
        (<RvalueRef<Vec<libc::c_char>>>::bind(r),),
    );
    {
        temporary!(__tmp_22: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        CxxVector::insert(
            (&mut v).bind_lvalue(),
            (temporary!(
                __tmp_22,
                Constructor::construct(
                    (&raw mut __tmp_22),
                    ((&mut ((v).begin())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (b).bind_lvalue_const(),
        )
    };
    {
        temporary!(__tmp_23: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        CxxVector::insert_fill(
            (&mut v).bind_lvalue(),
            (temporary!(
                __tmp_23,
                Constructor::construct(
                    (&raw mut __tmp_23),
                    ((&mut ((v).end())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (2_usize),
            (a).bind_lvalue_const(),
        )
    };
    object!(d, (std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ), |d| { temporary!(__tmp_24: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());temporary!(__tmp_25: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());temporary!(__tmp_26: CxxAllocator<Vec<libc::c_char>> = ZeroInitialization::zero_init());std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_5_1(d, ParameterObject::bind(temporary!(__tmp_24 = (v ).begin() )) , ParameterObject::bind(temporary!(__tmp_25 = (v ).end() )) , LvalueRef::bind(temporary!(__tmp_26 = CxxAllocator::zero_init() ) ))  });
    let mut p : (Vec<libc::c_char>, Vec<libc::c_char>) = (((( * ((std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::front_36 ( LvalueRef::bind(&raw mut l ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ).clone()), ((( * ((std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::back_38 ( LvalueRef::bind(&raw mut l ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ).clone())) ;
    let _dtor_p = DestroyGuard::new(&raw mut p);
    object!(o, std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_6_1(LvalueRef::bind(& mut (p ).0 )));
    std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_16_class_std_basic_string_char__ref_0 ( LvalueRef::bind(&raw mut o ) , LvalueRef ::bind ( & mut (p ).1 ) , ) ;
    object!(
        t,
        (std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_),
        |t| {
            temporary!(__tmp_27: i32 = ZeroInitialization::zero_init());
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::constructor_3_1(t, LvalueRef::bind(& mut ( * ((std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_26 ( LvalueRef::bind(&raw mut o ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ), RvalueRef::bind(temporary!(__tmp_27 = 1 ) ))
        }
    );
    object!(w, (CxxVector<(Vec<libc::c_char>, i32)>), |w| {
        Constructor::construct((w), ())
    });
    &mut *CxxVector::emplace_back(
        (&mut w).bind_lvalue(),
        (
            <LvalueRef<Vec<libc::c_char>>>::bind(a),
            <RvalueRef<i32>>::bind(&mut (1)),
        ),
    );
    &mut *CxxVector::emplace_back(
        (&mut w).bind_lvalue(),
        (
            <LvalueRef<Vec<libc::c_char>>>::bind(
                ((get_9(LvalueRef::bind(&mut t))).as_ptr() as *mut Vec<libc::c_char>),
            ),
            <RvalueRef<i32>>::bind(&mut (2)),
        ),
    );
    object!(
        sp,
        (std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___),
        |sp| make_shared_27(sp, LvalueRef::bind(a),)
    );
    let mut arr : [ Vec<libc::c_char> ; 2] = [ (( * a ) ).clone() , (( * ((std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref ( LvalueRef::bind(&raw const sp ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ).clone() , ] ;
    let _dtor_arr = DestroyGuard::new(&raw mut arr);
    swap(
        (&mut arr[(0) as usize]).bind_lvalue(),
        (&mut arr[(1) as usize]).bind_lvalue(),
    );
    return ( ( ( ( (v ).size() ) . wrapping_add ( std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::size ( LvalueRef::bind(&raw const d ) , ) ) ) . wrapping_add ( (w ).size() ) ) as i32 ) ;
}
pub unsafe fn copies_31(a: ParameterObject<[i32; 2]>, b: ParameterObject<[i32; 2]>) -> i32 {
    let a = (a.as_ptr() as *mut [i32; 2]);
    let b = (b.as_ptr() as *mut [i32; 2]);
    object!(
        l,
        (std_list_std_array_int__2___std_allocator_std_array_int__2___),
        |l| {
            temporary!(__tmp_29: [ [i32; 2] ; 2] = ZeroInitialization::zero_init());
            temporary!(__tmp_28: CxxInitializerList<[i32; 2]> = ZeroInitialization::zero_init());
            temporary!(__tmp_30: CxxAllocator<[i32; 2]> = ZeroInitialization::zero_init());
            std_list_std_array_int__2___std_allocator_std_array_int__2___::constructor_6(
                l,
                ParameterObject::bind(temporary!(
                    __tmp_28 = CxxInitializerList::new(
                        (temporary!(__tmp_29, {
                            Constructor::construct(
                                (&raw mut (*&raw mut __tmp_29)[0]),
                                ((&raw const *(a)).bind_lvalue_const(),),
                            );
                            Constructor::construct(
                                (&raw mut (*&raw mut __tmp_29)[1]),
                                ((&raw const *(b)).bind_lvalue_const(),),
                            );
                        }) as *const [i32; 2]),
                        2
                    )
                )),
                LvalueRef::bind(temporary!(__tmp_30 = CxxAllocator::zero_init())),
            )
        }
    );
    object!(v, (CxxVector<[i32; 2]>), |v| {
        temporary!(__tmp_31: std___cpp2rust_list_iterator_std_array_int__2___false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_32: std___cpp2rust_list_iterator_std_array_int__2___false_ = ZeroInitialization::zero_init());
        {
            Constructor::construct((v), ());
            let mut __pos = (*(v)).end();
            CxxVector::<[i32; 2], CxxAllocator<[i32; 2]>>::insert_iterators(
                (v).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(
                    __tmp_31 =
                        std_list_std_array_int__2___std_allocator_std_array_int__2___::begin_19(
                            LvalueRef::bind(&raw mut l),
                        )
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_32 =
                        std_list_std_array_int__2___std_allocator_std_array_int__2___::end_22(
                            LvalueRef::bind(&raw mut l),
                        )
                ))
                .bind_parameter_object(),
            );
        }
    });
    CxxVector::reserve((&mut v).bind_lvalue(), (64_usize));
    CxxVector::assign_iterators(
        (&mut v).bind_lvalue(),
        (&mut (std_list_std_array_int__2___std_allocator_std_array_int__2___::begin_19(
            LvalueRef::bind(&raw mut l),
        )))
            .bind_parameter_object(),
        (&mut (std_list_std_array_int__2___std_allocator_std_array_int__2___::end_22(
            LvalueRef::bind(&raw mut l),
        )))
            .bind_parameter_object(),
    );
    CxxVector::assign_iterators(
        (&mut v).bind_lvalue(),
        (&mut (std_list_std_array_int__2___std_allocator_std_array_int__2___::rbegin_25(
            LvalueRef::bind(&raw mut l),
        )))
            .bind_parameter_object(),
        (&mut (std_list_std_array_int__2___std_allocator_std_array_int__2___::rend_28(
            LvalueRef::bind(&raw mut l),
        )))
            .bind_parameter_object(),
    );
    {
        temporary!(__tmp_34: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        temporary!(__tmp_33: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        CxxVector::insert_iterators(
            (&mut v).bind_lvalue(),
            (temporary!(
                __tmp_33,
                Constructor::construct(
                    (&raw mut __tmp_33),
                    ((temporary!(
                        __tmp_34,
                        Addition::addition(
                            (&raw mut __tmp_34),
                            (&mut ((v).begin())).bind_lvalue_const(),
                            (&(1_isize)).bind_lvalue_const()
                        )
                    ))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (&mut (std_list_std_array_int__2___std_allocator_std_array_int__2___::begin_19(
                LvalueRef::bind(&raw mut l),
            )))
                .bind_parameter_object(),
            (&mut (std_list_std_array_int__2___std_allocator_std_array_int__2___::end_22(
                LvalueRef::bind(&raw mut l),
            )))
                .bind_parameter_object(),
        )
    };
    let r: *mut [i32; 2] = &mut (*(v).element((0_usize)));
    CxxVector::push_back((&mut v).bind_lvalue(), ((*r).clone()));
    &mut *CxxVector::emplace_back((&mut v).bind_lvalue(), {
        let mut __v: [i32; 2] = ZeroInitialization::zero_init();
        Constructor::construct((&raw mut __v), ((&raw const *(r)).bind_lvalue_const(),));
        __v
    });
    let c: *const [i32; 2] = r;
    &mut *CxxVector::emplace_back((&mut v).bind_lvalue(), {
        let mut __v: [i32; 2] = ZeroInitialization::zero_init();
        Constructor::construct((&raw mut __v), ((&raw const *(c)).bind_lvalue_const(),));
        __v
    });
    &mut *CxxVector::emplace_back((&mut v).bind_lvalue(), {
        let mut __v: [i32; 2] = ZeroInitialization::zero_init();
        for __i in 0..2 {
            Constructor::construct(
                &raw mut (*(&raw mut __v))[__i],
                ((&raw mut (&mut (*r))[__i]).bind_rvalue(),),
            );
        }
        __v
    });
    {
        temporary!(__tmp_35: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        CxxVector::insert(
            (&mut v).bind_lvalue(),
            (temporary!(
                __tmp_35,
                Constructor::construct(
                    (&raw mut __tmp_35),
                    ((&mut ((v).begin())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            ((*b).clone()),
        )
    };
    {
        temporary!(__tmp_36: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
        CxxVector::insert_fill(
            (&mut v).bind_lvalue(),
            (temporary!(
                __tmp_36,
                Constructor::construct(
                    (&raw mut __tmp_36),
                    ((&mut ((v).end())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (2_usize),
            (a).bind_lvalue_const(),
        )
    };
    object!(
        d,
        (std_deque_std_array_int__2___std_allocator_std_array_int__2___),
        |d| {
            temporary!(__tmp_37: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
            temporary!(__tmp_38: RandomAccessIterator<[i32; 2]> = ZeroInitialization::zero_init());
            temporary!(__tmp_39: CxxAllocator<[i32; 2]> = ZeroInitialization::zero_init());
            std_deque_std_array_int__2___std_allocator_std_array_int__2___::constructor_5_1(
                d,
                ParameterObject::bind(temporary!(__tmp_37 = (v).begin())),
                ParameterObject::bind(temporary!(__tmp_38 = (v).end())),
                LvalueRef::bind(temporary!(__tmp_39 = CxxAllocator::zero_init())),
            )
        }
    );
    let mut p: ([i32; 2], [i32; 2]) = (
        ((*((std_list_std_array_int__2___std_allocator_std_array_int__2___::front_36(
            LvalueRef::bind(&raw mut l),
        ))
        .as_ptr() as *mut [i32; 2]))
            .clone()),
        ((*((std_list_std_array_int__2___std_allocator_std_array_int__2___::back_38(
            LvalueRef::bind(&raw mut l),
        ))
        .as_ptr() as *mut [i32; 2]))
            .clone()),
    );
    object!(
        o,
        std_optional_std_array_int__2__::constructor_6_1(LvalueRef::bind(&mut (p).0))
    );
    std_optional_std_array_int__2__::operator_assign_16_struct_std_array_int__2__ref_0(
        LvalueRef::bind(&raw mut o),
        LvalueRef::bind(&mut (p).1),
    );
    object!(t, (std_tuple_std_array_int__2___int_), |t| {
        temporary!(__tmp_40: i32 = ZeroInitialization::zero_init());
        std_tuple_std_array_int__2___int_::constructor_3_1(
            t,
            LvalueRef::bind(
                &mut (*((std_optional_std_array_int__2__::operator_deref_26(LvalueRef::bind(
                    &raw mut o,
                )))
                .as_ptr() as *mut [i32; 2])),
            ),
            RvalueRef::bind(temporary!(__tmp_40 = 1)),
        )
    });
    object!(w, (CxxVector<([i32; 2], i32)>), |w| Constructor::construct(
        (w),
        ()
    ));
    &mut *CxxVector::emplace_back(
        (&mut w).bind_lvalue(),
        (
            <LvalueRef<[i32; 2]>>::bind(a),
            <RvalueRef<i32>>::bind(&mut (1)),
        ),
    );
    &mut *CxxVector::emplace_back(
        (&mut w).bind_lvalue(),
        (
            <LvalueRef<[i32; 2]>>::bind(
                ((get_10(LvalueRef::bind(&mut t))).as_ptr() as *mut [i32; 2]),
            ),
            <RvalueRef<i32>>::bind(&mut (2)),
        ),
    );
    object!(
        sp,
        (std_shared_ptr_std_array_int__2__),
        |sp| make_shared_28(sp, LvalueRef::bind(a),)
    );
    let mut arr: [[i32; 2]; 2] = ZeroInitialization::zero_init();
    {
        Constructor::construct(
            (&raw mut (*&raw mut arr)[0]),
            ((&raw const *(a)).bind_lvalue_const(),),
        );
        Constructor::construct(
            (&raw mut (*&raw mut arr)[1]),
            (
                (&raw const *((std_shared_ptr_std_array_int__2__::operator_deref(LvalueRef::bind(
                    &raw const sp,
                )))
                .as_ptr() as *mut [i32; 2]))
                    .bind_lvalue_const(),
            ),
        );
    };
    swap(
        (&mut arr[(0) as usize]).bind_lvalue(),
        (&mut arr[(1) as usize]).bind_lvalue(),
    );
    return (((((v).size()).wrapping_add(
        std_deque_std_array_int__2___std_allocator_std_array_int__2___::size(LvalueRef::bind(
            &raw const d,
        )),
    ))
    .wrapping_add((w).size())) as i32);
}
pub unsafe fn copies_32(a: ParameterObject<P>, b: ParameterObject<P>) -> i32 {
    let a = (a.as_ptr() as *mut P);
    let b = (b.as_ptr() as *mut P);
    object!(l, (std_list_P__std_allocator_P__), |l| {
        temporary!(__tmp_42: [ P ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_41: CxxInitializerList<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_43: CxxAllocator<P> = ZeroInitialization::zero_init());
        std_list_P__std_allocator_P__::constructor_6(
            l,
            ParameterObject::bind(temporary!(
                __tmp_41 = CxxInitializerList::new(
                    (temporary!(__tmp_42 = [(*a).clone(), (*b).clone(),]) as *const P),
                    2
                )
            )),
            LvalueRef::bind(temporary!(__tmp_43 = CxxAllocator::zero_init())),
        )
    });
    object!(v, (CxxVector<P>), |v| {
        temporary!(__tmp_44: std___cpp2rust_list_iterator_P__false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_45: std___cpp2rust_list_iterator_P__false_ = ZeroInitialization::zero_init());
        {
            Constructor::construct((v), ());
            let mut __pos = (*(v)).end();
            CxxVector::<P, CxxAllocator<P>>::insert_iterators(
                (v).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(
                    __tmp_44 =
                        std_list_P__std_allocator_P__::begin_19(LvalueRef::bind(&raw mut l),)
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_45 = std_list_P__std_allocator_P__::end_22(LvalueRef::bind(&raw mut l),)
                ))
                .bind_parameter_object(),
            );
        }
    });
    CxxVector::reserve((&mut v).bind_lvalue(), (64_usize));
    CxxVector::assign_iterators(
        (&mut v).bind_lvalue(),
        (&mut (std_list_P__std_allocator_P__::begin_19(LvalueRef::bind(&raw mut l))))
            .bind_parameter_object(),
        (&mut (std_list_P__std_allocator_P__::end_22(LvalueRef::bind(&raw mut l))))
            .bind_parameter_object(),
    );
    CxxVector::assign_iterators(
        (&mut v).bind_lvalue(),
        (&mut (std_list_P__std_allocator_P__::rbegin_25(LvalueRef::bind(&raw mut l))))
            .bind_parameter_object(),
        (&mut (std_list_P__std_allocator_P__::rend_28(LvalueRef::bind(&raw mut l))))
            .bind_parameter_object(),
    );
    {
        temporary!(__tmp_47: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_46: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        CxxVector::insert_iterators(
            (&mut v).bind_lvalue(),
            (temporary!(
                __tmp_46,
                Constructor::construct(
                    (&raw mut __tmp_46),
                    ((temporary!(
                        __tmp_47,
                        Addition::addition(
                            (&raw mut __tmp_47),
                            (&mut ((v).begin())).bind_lvalue_const(),
                            (&(1_isize)).bind_lvalue_const()
                        )
                    ))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (&mut (std_list_P__std_allocator_P__::begin_19(LvalueRef::bind(&raw mut l))))
                .bind_parameter_object(),
            (&mut (std_list_P__std_allocator_P__::end_22(LvalueRef::bind(&raw mut l))))
                .bind_parameter_object(),
        )
    };
    let r: *mut P = &mut (*(v).element((0_usize)));
    CxxVector::push_back((&mut v).bind_lvalue(), (r).bind_lvalue_const());
    &mut *CxxVector::emplace_back((&mut v).bind_lvalue(), (<LvalueRef<P>>::bind(r),));
    let c: *const P = r;
    &mut *CxxVector::emplace_back((&mut v).bind_lvalue(), (<LvalueRef<Const<P>>>::bind(c),));
    &mut *CxxVector::emplace_back((&mut v).bind_lvalue(), (<RvalueRef<P>>::bind(r),));
    {
        temporary!(__tmp_48: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        CxxVector::insert(
            (&mut v).bind_lvalue(),
            (temporary!(
                __tmp_48,
                Constructor::construct(
                    (&raw mut __tmp_48),
                    ((&mut ((v).begin())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (b).bind_lvalue_const(),
        )
    };
    {
        temporary!(__tmp_49: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        CxxVector::insert_fill(
            (&mut v).bind_lvalue(),
            (temporary!(
                __tmp_49,
                Constructor::construct(
                    (&raw mut __tmp_49),
                    ((&mut ((v).end())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (2_usize),
            (a).bind_lvalue_const(),
        )
    };
    object!(d, (std_deque_P__std_allocator_P__), |d| {
        temporary!(__tmp_50: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_51: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_52: CxxAllocator<P> = ZeroInitialization::zero_init());
        std_deque_P__std_allocator_P__::constructor_5_1(
            d,
            ParameterObject::bind(temporary!(__tmp_50 = (v).begin())),
            ParameterObject::bind(temporary!(__tmp_51 = (v).end())),
            LvalueRef::bind(temporary!(__tmp_52 = CxxAllocator::zero_init())),
        )
    });
    object!(p, ((P, P)), |p| ({
        let _first: *mut P = ((std_list_P__std_allocator_P__::front_36(LvalueRef::bind(&raw mut l)))
            .as_ptr() as *mut P);
        let _second: *mut P = ((std_list_P__std_allocator_P__::back_38(LvalueRef::bind(&raw mut l)))
            .as_ptr() as *mut P);
        pair_construct_33(p, LvalueRef::bind(_first), LvalueRef::bind(_second))
    }));
    object!(
        o,
        std_optional_P_::constructor_6_1(LvalueRef::bind(&mut (p).0))
    );
    std_optional_P_::operator_assign_16_struct_P_ref_0(
        LvalueRef::bind(&raw mut o),
        LvalueRef::bind(&mut (p).1),
    );
    object!(t, (std_tuple_P__int_), |t| {
        temporary!(__tmp_53: i32 = ZeroInitialization::zero_init());
        std_tuple_P__int_::constructor_3_1(
            t,
            LvalueRef::bind(
                &mut (*((std_optional_P_::operator_deref_26(LvalueRef::bind(&raw mut o))).as_ptr()
                    as *mut P)),
            ),
            RvalueRef::bind(temporary!(__tmp_53 = 1)),
        )
    });
    object!(w, (CxxVector<(P, i32)>), |w| Constructor::construct(
        (w),
        ()
    ));
    &mut *CxxVector::emplace_back(
        (&mut w).bind_lvalue(),
        (<LvalueRef<P>>::bind(a), <RvalueRef<i32>>::bind(&mut (1))),
    );
    &mut *CxxVector::emplace_back(
        (&mut w).bind_lvalue(),
        (
            <LvalueRef<P>>::bind(((get_11(LvalueRef::bind(&mut t))).as_ptr() as *mut P)),
            <RvalueRef<i32>>::bind(&mut (2)),
        ),
    );
    object!(sp, (std_shared_ptr_P_), |sp| make_shared_29(
        sp,
        LvalueRef::bind(a),
    ));
    let mut arr: [P; 2] = [
        (*a).clone(),
        (*((std_shared_ptr_P_::operator_deref(LvalueRef::bind(&raw const sp))).as_ptr() as *mut P))
            .clone(),
    ];
    let _dtor_arr = DestroyGuard::new(&raw mut arr);
    swap(
        (&mut arr[(0) as usize]).bind_lvalue(),
        (&mut arr[(1) as usize]).bind_lvalue(),
    );
    return (((((v).size()).wrapping_add(std_deque_P__std_allocator_P__::size(LvalueRef::bind(
        &raw const d,
    ))))
    .wrapping_add((w).size())) as i32);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        temporary!(__tmp_57: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_58: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_59: [i32; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_60: [i32; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_61: P = ZeroInitialization::zero_init());
        temporary!(__tmp_62: P = ZeroInitialization::zero_init());
        {
            match ((match (({
                let mut __tmp_56 = {
                    ({
                        temporary!(
                            __tmp_57 = std::slice::from_raw_parts(
                                (c"a".as_ptr()),
                                (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
                            )
                            .to_vec()
                        );
                        temporary!(
                            __tmp_58 = std::slice::from_raw_parts(
                                (c"b".as_ptr()),
                                (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count() + 1
                            )
                            .to_vec()
                        );
                        copies_30(
                            ParameterObject::bind(&mut __tmp_57),
                            ParameterObject::bind(&mut __tmp_58),
                        )
                    })
                };
                {
                    (*libcc2rs::cout_unsafe()).put((__tmp_56));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_55,) => {
                    (*__tmp_55).put(
                        ({
                            temporary!(__tmp_59 = ([1, 2,]));
                            temporary!(__tmp_60 = std::array::from_fn::<_, 2, _>(|_| 0_i32));
                            copies_31(
                                ParameterObject::bind(&mut __tmp_59),
                                ParameterObject::bind(&mut __tmp_60),
                            )
                        }),
                    );
                    &raw mut (*__tmp_55)
                }
            } as *mut Stream),)
            {
                (__tmp_54,) => {
                    (*__tmp_54).put(
                        ({
                            temporary!(
                                __tmp_61 = P {
                                    x: 1,
                                    s: std::slice::from_raw_parts(
                                        (c"p".as_ptr()),
                                        (0..).take_while(|&i| *(c"p".as_ptr()).add(i) != 0).count()
                                            + 1
                                    )
                                    .to_vec(),
                                }
                            );
                            temporary!(
                                __tmp_62 = P {
                                    x: 2,
                                    s: std::slice::from_raw_parts(
                                        (c"q".as_ptr()),
                                        (0..).take_while(|&i| *(c"q".as_ptr()).add(i) != 0).count()
                                            + 1
                                    )
                                    .to_vec(),
                                }
                            );
                            copies_32(
                                ParameterObject::bind(&mut __tmp_61),
                                ParameterObject::bind(&mut __tmp_62),
                            )
                        }),
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    0
}
pub unsafe fn pair_construct_33(__return: *mut (P, P), first: LvalueRef<P>, second: LvalueRef<P>) {
    let first = (first.as_ptr() as *mut P);
    let second = (second.as_ptr() as *mut P);
    {
        (&raw mut (*__return).0).write((*first).clone());
        (&raw mut (*__return).1).write((*second).clone());
    };
    return;
}
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<Vec<libc::c_char>>,
        (LvalueRef<Vec<libc::c_char>>,),
        OrphanRuleMarker,
    > for Vec<libc::c_char>
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
        p: *mut Vec<libc::c_char>,
        __args: (LvalueRef<Vec<libc::c_char>>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
        let args = (args.as_ptr() as *mut Vec<libc::c_char>);
        &({
            let __p: *mut Vec<libc::c_char> = (p as *mut ::libc::c_void).cast();
            (__p).write((*args).clone());
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<Vec<libc::c_char>>,
        (LvalueRef<Const<Vec<libc::c_char>>>,),
        OrphanRuleMarker,
    > for Vec<libc::c_char>
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
        p: *mut Vec<libc::c_char>,
        __args: (LvalueRef<Const<Vec<libc::c_char>>>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
        let args = (args.as_ptr() as *const Vec<libc::c_char>);
        &({
            let __p: *mut Vec<libc::c_char> = (p as *mut ::libc::c_void).cast();
            (__p).write((*args).clone());
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<Vec<libc::c_char>>,
        (RvalueRef<Vec<libc::c_char>>,),
        OrphanRuleMarker,
    > for Vec<libc::c_char>
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
        p: *mut Vec<libc::c_char>,
        __args: (RvalueRef<Vec<libc::c_char>>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
        let args = (args.as_ptr() as *mut Vec<libc::c_char>);
        &({
            let __p: *mut Vec<libc::c_char> = (p as *mut ::libc::c_void).cast();
            (__p).write(std::mem::replace((&mut (*args)), vec![0]));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Vec<libc::c_char>, i32)>,
        (LvalueRef<Vec<libc::c_char>>, RvalueRef<i32>),
        OrphanRuleMarker,
    > for (Vec<libc::c_char>, i32)
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Vec<libc::c_char>, i32)>>,
        p: *mut (Vec<libc::c_char>, i32),
        __args: (LvalueRef<Vec<libc::c_char>>, RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, i32)>);
        let args_2 = (args_2.as_ptr() as *mut Vec<libc::c_char>);
        let args_3 = (args_3.as_ptr() as *mut i32);
        &({
            let __p: *mut (Vec<libc::c_char>, i32) = (p as *mut ::libc::c_void).cast();
            (__p).write((((*args_2).clone()), (*args_3)));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<([i32; 2], i32)>,
        (LvalueRef<[i32; 2]>, RvalueRef<i32>),
        OrphanRuleMarker,
    > for ([i32; 2], i32)
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<([i32; 2], i32)>>,
        p: *mut ([i32; 2], i32),
        __args: (LvalueRef<[i32; 2]>, RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<([i32; 2], i32)>);
        let args_2 = (args_2.as_ptr() as *mut [i32; 2]);
        let args_3 = (args_3.as_ptr() as *mut i32);
        &({
            let __p: *mut ([i32; 2], i32) = (p as *mut ::libc::c_void).cast();
            (__p).write((((*args_2).clone()), (*args_3)));
            __p
        });
    }
}
impl AssignableFrom<LvalueRef<Self>> for P {
    unsafe fn assign_from(lhs: LvalueRef<Self>, rhs: LvalueRef<Self>) -> LvalueRef<Self> {
        let lhs = (lhs.as_ptr() as *mut Self);
        let rhs = (rhs.as_ptr() as *mut Self);
        LvalueRef::bind(&mut (*((assign!((*lhs) = (*rhs))).as_ptr() as *mut Self)))
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (LvalueRef<Self>,), OrphanRuleMarker> for P {
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: *mut Self,
        __args: (LvalueRef<Self>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<Self>);
        let args = (args.as_ptr() as *mut Self);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            (__p).write((*args).clone());
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (LvalueRef<Const<Self>>,), OrphanRuleMarker>
    for P
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: *mut Self,
        __args: (LvalueRef<Const<Self>>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<Self>);
        let args = (args.as_ptr() as *const Self);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            (__p).write((*args).clone());
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<Self>,), OrphanRuleMarker> for P {
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: *mut Self,
        __args: (RvalueRef<Self>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<Self>);
        let args = (args.as_ptr() as *mut Self);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            P::constructor_3(__p, RvalueRef::bind(args));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(P, i32)>,
        (LvalueRef<P>, RvalueRef<i32>),
        OrphanRuleMarker,
    > for (P, i32)
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(P, i32)>>,
        p: *mut (P, i32),
        __args: (LvalueRef<P>, RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(P, i32)>);
        let args_2 = (args_2.as_ptr() as *mut P);
        let args_3 = (args_3.as_ptr() as *mut i32);
        &({
            let __p: *mut (P, i32) = (p as *mut ::libc::c_void).cast();
            (__p).write((((*args_2).clone()), (*args_3)));
            __p
        });
    }
}
impl Constructor<(RvalueRef<Self>,)> for P {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        P::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(LvalueRef<Self>,)> for P {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args).clone());
    }
}
impl Swappable for std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = (t.as_ptr() as *mut Self ); let u = (u.as_ptr() as *mut Self ); swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { type IndirectionResult = LvalueRef<Vec<libc::c_char> >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<Vec<libc::c_char> > { let a = (a.as_ptr() as *const Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = (a.as_ptr() as *mut Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a = (a.as_ptr() as *mut Self ); __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Swappable for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = (t.as_ptr() as *mut Self ); let u = (u.as_ptr() as *mut Self ); swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { type IndirectionResult = LvalueRef<Vec<libc::c_char> >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<Vec<libc::c_char> > { let a = (a.as_ptr() as *const Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = (a.as_ptr() as *mut Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_8 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a = (a.as_ptr() as *mut Self ); __return .write ( Self :: operator_post_inc_9 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Swappable for std___cpp2rust_list_iterator_std_array_int__2___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_list_iterator_std_array_int__2___false_
{
    type IndirectionResult = LvalueRef<[i32; 2]>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<[i32; 2]> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut [i32; 2])),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_std_array_int__2___false_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = (a.as_ptr() as *mut Self);
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_std_array_int__2___false_ {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__
{
    type IndirectionResult = LvalueRef<[i32; 2]>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<[i32; 2]> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut [i32; 2])),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__
{
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = (a.as_ptr() as *mut Self);
        LvalueRef::bind(
            &mut (*((Self::operator_inc_8(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_9(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_list_iterator_P__false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_list_iterator_P__false_ {
    type IndirectionResult = LvalueRef<P>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<P> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr() as *mut P)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_P__false_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = (a.as_ptr() as *mut Self);
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_P__false_ {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std_reverse_iterator_std___cpp2rust_list_iterator_P__false__ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std_reverse_iterator_std___cpp2rust_list_iterator_P__false__
{
    type IndirectionResult = LvalueRef<P>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<P> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr() as *mut P)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std_reverse_iterator_std___cpp2rust_list_iterator_P__false__
{
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = (a.as_ptr() as *mut Self);
        LvalueRef::bind(
            &mut (*((Self::operator_inc_8(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std_reverse_iterator_std___cpp2rust_list_iterator_P__false__
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_9(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for P {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args).clone());
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); __return .write ( ( * args ) ) ;
} }
impl Cpp17EqualityComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { type EqualResult = bool ; unsafe fn equal ( __return: *mut bool , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = (a.as_ptr() as *const Self ); let b = (b.as_ptr() as *const Self ); __return .write ( ( { let _a: *const Self  = a ; operator_eq_1 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( b ) , ) } ) ) ;
} }
impl NotEqualComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { type NotEqualResult = bool ; unsafe fn not_equal ( __return: *mut bool , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = (a.as_ptr() as *const Self ); let b = (b.as_ptr() as *const Self ); __return .write ( ! ( ( { let _a: *const Self  = a ; operator_eq_1 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( b ) , ) } ) ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); __return .write ( ( * args ) ) ;
} }
impl Cpp17EqualityComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { type EqualResult = bool ; unsafe fn equal ( __return: *mut bool , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = (a.as_ptr() as *const Self ); let b = (b.as_ptr() as *const Self ); __return .write ( ( { let _a: *const Self  = a ; operator_eq_0 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( b ) , ) } ) ) ;
} }
impl NotEqualComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { type NotEqualResult = bool ; unsafe fn not_equal ( __return: *mut bool , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = (a.as_ptr() as *const Self ); let b = (b.as_ptr() as *const Self ); __return .write ( ! ( ( { let _a: *const Self  = a ; operator_eq_0 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( b ) , ) } ) ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_list_iterator_std_array_int__2___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_list_iterator_std_array_int__2___false_
{
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(
            ({
                let _a: *const Self = a;
                operator_eq_3(LvalueRef::bind(_a), LvalueRef::bind(b))
            }),
        );
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_list_iterator_std_array_int__2___false_
{
    type NotEqualResult = bool;
    unsafe fn not_equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(
            !({
                let _a: *const Self = a;
                operator_eq_3(LvalueRef::bind(_a), LvalueRef::bind(b))
            }),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__
{
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(
            ({
                let _a: *const Self = a;
                operator_eq_2(LvalueRef::bind(_a), LvalueRef::bind(b))
            }),
        );
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__
{
    type NotEqualResult = bool;
    unsafe fn not_equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(
            !({
                let _a: *const Self = a;
                operator_eq_2(LvalueRef::bind(_a), LvalueRef::bind(b))
            }),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_list_iterator_P__false_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_list_iterator_P__false_
{
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(
            ({
                let _a: *const Self = a;
                operator_eq_5(LvalueRef::bind(_a), LvalueRef::bind(b))
            }),
        );
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_list_iterator_P__false_
{
    type NotEqualResult = bool;
    unsafe fn not_equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(
            !({
                let _a: *const Self = a;
                operator_eq_5(LvalueRef::bind(_a), LvalueRef::bind(b))
            }),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_reverse_iterator_std___cpp2rust_list_iterator_P__false__
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_reverse_iterator_std___cpp2rust_list_iterator_P__false__
{
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(
            ({
                let _a: *const Self = a;
                operator_eq_4(LvalueRef::bind(_a), LvalueRef::bind(b))
            }),
        );
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_reverse_iterator_std___cpp2rust_list_iterator_P__false__
{
    type NotEqualResult = bool;
    unsafe fn not_equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(
            !({
                let _a: *const Self = a;
                operator_eq_4(LvalueRef::bind(_a), LvalueRef::bind(b))
            }),
        );
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_list_iterator_std_array_int__2___false_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_list_iterator_P__false_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_reverse_iterator_std___cpp2rust_list_iterator_P__false__
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl CopyAssignable for std_deque_P__std_allocator_P__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_deque_P__std_allocator_P__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_deque_P__std_allocator_P__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_deque_P__std_allocator_P__::move_assign is never defined")
    }
}
impl CopyAssignable for std_deque_std_array_int__2___std_allocator_std_array_int__2___ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_deque_std_array_int__2___std_allocator_std_array_int__2___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_deque_std_array_int__2___std_allocator_std_array_int__2___ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_deque_std_array_int__2___std_allocator_std_array_int__2___::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::copy_assign is never defined") } }
impl MoveAssignable for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::move_assign is never defined") } }
impl CopyAssignable for std_list_P__std_allocator_P__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_list_P__std_allocator_P__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_list_P__std_allocator_P__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_list_P__std_allocator_P__::move_assign is never defined")
    }
}
impl CopyAssignable for std_list_std_array_int__2___std_allocator_std_array_int__2___ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_list_std_array_int__2___std_allocator_std_array_int__2___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_list_std_array_int__2___std_allocator_std_array_int__2___ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_list_std_array_int__2___std_allocator_std_array_int__2___::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::copy_assign is never defined") } }
impl MoveAssignable for std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::move_assign is never defined") } }
impl CopyAssignable for std_optional_P_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_optional_P_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_optional_P_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_optional_P_::move_assign is never defined")
    }
}
impl CopyAssignable for std_optional_std_array_int__2__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_optional_std_array_int__2__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_optional_std_array_int__2__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_optional_std_array_int__2__::move_assign is never defined")
    }
}
impl CopyAssignable
    for std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_shared_ptr_P_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_P_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_P_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_P_::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_std_array_int__2__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_std_array_int__2__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_std_array_int__2__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_std_array_int__2__::move_assign is never defined")
    }
}
impl CopyAssignable
    for std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_tuple_P__int_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_P__int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_P__int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_P__int_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_std_array_int__2___int_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_std_array_int__2___int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_std_array_int__2___int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_std_array_int__2___int_::move_assign is never defined")
    }
}
impl CopyAssignable
    for std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::move_assign is never defined"
        )
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
