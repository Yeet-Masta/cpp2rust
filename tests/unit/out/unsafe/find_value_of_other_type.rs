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
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__ {
    base_: std___cpp2rust_list_iterator_std_basic_string_char___false_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__
{
    type DifferenceType = isize;
    type ValueType = Vec<libc::c_char>;
    type Pointer = *mut Vec<libc::c_char>;
    type Reference = LvalueRef<Vec<libc::c_char>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___true__ {
    base_: std___cpp2rust_list_iterator_std_basic_string_char___true_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___true__
{
    type DifferenceType = isize;
    type ValueType = Vec<libc::c_char>;
    type Pointer = *const Vec<libc::c_char>;
    type Reference = LvalueRef<Const<Vec<libc::c_char>>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn begin_0(arr_: *const [Vec<libc::c_char>; 2]) -> *const Vec<libc::c_char> {
    return (*arr_).as_ptr();
}
pub unsafe fn end_1(arr_: *const [Vec<libc::c_char>; 2]) -> *const Vec<libc::c_char> {
    return (*arr_).as_ptr().offset((2_u64) as isize);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: EmptyObject,
}
pub unsafe fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: LvalueRef<Vec<libc::c_char>>,
) -> *mut std___cpp2rust_list_node_std_basic_string_char__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *mut Vec<libc::c_char>;
    {
        return {
            let __p: *mut std___cpp2rust_list_node_std_basic_string_char__ = Box::leak(Box::new(
                <std___cpp2rust_list_node_std_basic_string_char__>::zero_init(),
            ));
            std___cpp2rust_list_node_std_basic_string_char__::constructor_1_1(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_3(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    mut object: *mut std___cpp2rust_list_node_std_basic_string_char__,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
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
                        char_traits_lt_5(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    } {
                        return -1_i32;
                    }
                    if {
                        let _a: *const libc::c_char = &(*other.data_.offset((i) as isize));
                        let _b: *const libc::c_char = &(*(*this).data_.offset((i) as isize));
                        char_traits_lt_5(LvalueRef::bind(_a), LvalueRef::bind(_b))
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
            temporary!(__tmp_0: libc::c_char = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_0 = 0 as libc::c_char);
                char_traits_eq_6(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_0),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
}
pub unsafe fn operator_eq_7(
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
impl std___cpp2rust_list_node_std_basic_string_char__ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Vec<libc::c_char>>) {
        let args = args.as_ptr() as *mut Vec<libc::c_char>;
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
pub struct std___cpp2rust_list_node_std_basic_string_char__ {
    pub __base: std___cpp2rust_list_link,
    pub value: Vec<libc::c_char>,
}
impl std___cpp2rust_list_node_std_basic_string_char__ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_list_node_std_basic_string_char__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_list_node_std_basic_string_char__;
        (&raw mut (*this).__base).write((*_a0).__base);
        (&raw mut (*this).value).write(std::mem::replace(&mut (*_a0).value, vec![0]));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_iterator_std_basic_string_char___false_ {
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_std_basic_string_char___false_ {
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_list_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Vec<libc::c_char>> {
        let this =
            this.as_ptr() as *const std___cpp2rust_list_iterator_std_basic_string_char___false_;
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_list_node_std_basic_string_char__,
                __base
            ) as *mut std___cpp2rust_list_node_std_basic_string_char__))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_std_basic_string_char___false_> {
        let this =
            this.as_ptr() as *mut std___cpp2rust_list_iterator_std_basic_string_char___false_;
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_std_basic_string_char___false_ {
    type DifferenceType = isize;
    type ValueType = Vec<libc::c_char>;
    type Pointer = *mut Vec<libc::c_char>;
    type Reference = LvalueRef<Vec<libc::c_char>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl std___cpp2rust_list_iterator_std_basic_string_char___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char___false_>>,
    ) {
        let other =
            other.as_ptr() as *const std___cpp2rust_list_iterator_std_basic_string_char___false_;
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_iterator_std_basic_string_char___true_ {
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_std_basic_string_char___true_ {}
impl IteratorTraits for std___cpp2rust_list_iterator_std_basic_string_char___true_ {
    type DifferenceType = isize;
    type ValueType = Vec<libc::c_char>;
    type Pointer = *const Vec<libc::c_char>;
    type Reference = LvalueRef<Const<Vec<libc::c_char>>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_eq_9(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char___false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char___false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_list_iterator_std_basic_string_char___false_;
    let b = b.as_ptr() as *const std___cpp2rust_list_iterator_std_basic_string_char___false_;
    return ((*a).__link_) == ((*b).__link_);
}
pub unsafe fn operator_ne_10(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char___false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char___false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_list_iterator_std_basic_string_char___false_;
    let b = b.as_ptr() as *const std___cpp2rust_list_iterator_std_basic_string_char___false_;
    return ((*a).__link_) != ((*b).__link_);
}
impl std_list_std_basic_string_char___std_allocator_std_basic_string_char___ {
    pub unsafe fn constructor_5_1(
        this: *mut Self,
        first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
        last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
        allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    ) {
        let first = first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
        let last = last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
        let allocator = allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
        (&raw mut (*this).end_).write(Box::leak(Box::<std___cpp2rust_list_link>::new(
            <std___cpp2rust_list_link>::default(),
        )) as *mut std___cpp2rust_list_link);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(Default::default());
        std_list_std_basic_string_char___std_allocator_std_basic_string_char___::__reset(
            LvalueRef::bind(this),
        );
        {
            temporary!(__tmp_1: std___cpp2rust_list_iterator_std_basic_string_char___false_ = ZeroInitialization::zero_init());
            temporary!(__tmp_2: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_3: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            {
                let __object = this;
                let _position: std___cpp2rust_list_iterator_std_basic_string_char___true_ = {
                    let mut __v: std___cpp2rust_list_iterator_std_basic_string_char___true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_list_iterator_std_basic_string_char___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_1 = std_list_std_basic_string_char___std_allocator_std_basic_string_char___::end_22 ( LvalueRef::bind(this ) , ) ) )) ;
                    __v
                };
                temporary!(
                    __tmp_2,
                    Constructor::construct(&raw mut __tmp_2, ((first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_3,
                    Constructor::construct(&raw mut __tmp_3, ((last).bind_lvalue_const(),))
                );
                std_list_std_basic_string_char___std_allocator_std_basic_string_char___::insert_52_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______0 ( LvalueRef::bind(__object) , _position , ParameterObject::bind(& mut __tmp_2) , ParameterObject::bind(& mut __tmp_3) , )
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_list_std_basic_string_char___std_allocator_std_basic_string_char___ {
    end_: *mut std___cpp2rust_list_link,
    size_: usize,
    allocator_: CxxAllocator<Vec<libc::c_char>>,
}
impl std_list_std_basic_string_char___std_allocator_std_basic_string_char___ {
    pub unsafe fn begin_19(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_list_iterator_std_basic_string_char___false_ {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___std_allocator_std_basic_string_char___;
        return {
            let mut __v: std___cpp2rust_list_iterator_std_basic_string_char___false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_std_basic_string_char___false_::constructor_2(
                &raw mut __v,
                (*(*this).end_).next,
            );
            __v
        };
    }
    pub unsafe fn end_22(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_list_iterator_std_basic_string_char___false_ {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___std_allocator_std_basic_string_char___;
        return {
            let mut __v: std___cpp2rust_list_iterator_std_basic_string_char___false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_std_basic_string_char___false_::constructor_2(
                &raw mut __v,
                (*this).end_,
            );
            __v
        };
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___std_allocator_std_basic_string_char___;
        let mut link: *mut std___cpp2rust_list_link = (*(*this).end_).next;
        'loop_: while (link) != ((*this).end_) {
            let mut next: *mut std___cpp2rust_list_link = (*link).next;
            std_list_std_basic_string_char___std_allocator_std_basic_string_char___::__delete(
                LvalueRef::bind(this),
                derived_ptr!(
                    link,
                    std___cpp2rust_list_node_std_basic_string_char__,
                    __base
                ) as *mut std___cpp2rust_list_node_std_basic_string_char__,
            );
            link = next;
        }
        std_list_std_basic_string_char___std_allocator_std_basic_string_char___::__reset(
            LvalueRef::bind(this),
        );
    }
    unsafe fn __delete(
        this: LvalueRef<Self>,
        mut node: *mut std___cpp2rust_list_node_std_basic_string_char__,
    ) {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___std_allocator_std_basic_string_char___;
        __cpp2rust_delete_3(LvalueRef::bind(&(*this).allocator_), node);
    }
    unsafe fn __reset(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___std_allocator_std_basic_string_char___;
        (*(*this).end_).next = (*this).end_;
        (*(*this).end_).previous = (*this).end_;
        (*this).size_ = 0_usize;
    }
    unsafe fn __link(
        this: LvalueRef<Self>,
        mut next: *mut std___cpp2rust_list_link,
        mut link: *mut std___cpp2rust_list_link,
    ) -> std___cpp2rust_list_iterator_std_basic_string_char___false_ {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___std_allocator_std_basic_string_char___;
        (*link).next = next;
        (*link).previous = (*next).previous;
        (*(*next).previous).next = link;
        (*next).previous = link;
        (*this).size_.prefix_inc();
        return {
            let mut __v: std___cpp2rust_list_iterator_std_basic_string_char___false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_std_basic_string_char___false_::constructor_2(
                &raw mut __v,
                link,
            );
            __v
        };
    }
    pub unsafe fn insert_52_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_std_basic_string_char___true_,
        first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
        last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    ) -> std___cpp2rust_list_iterator_std_basic_string_char___false_ {
        let first = first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
        let last = last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___std_allocator_std_basic_string_char___;
        let mut before: *mut std___cpp2rust_list_link = (*position.__link_).previous;
        'loop_: while NotEqualComparable::is_not_equal(
            (first).bind_lvalue_const(),
            (last).bind_lvalue_const(),
        ) {
            {
                let __object = this;
                let _link: *mut std___cpp2rust_list_link  =  base_ptr!(std_list_std_basic_string_char___std_allocator_std_basic_string_char___::__new_75_class_std_basic_string_char__ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut ( * ((Indirection::indirection((first ).bind_lvalue_const())).as_ptr() as *mut Vec<libc::c_char> ) ) ) , ) , __base) as *mut std___cpp2rust_list_link   ;
                std_list_std_basic_string_char___std_allocator_std_basic_string_char___::__link(
                    LvalueRef::bind(__object),
                    position.__link_,
                    _link,
                )
            };
            PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
        }
        return {
            let mut __v: std___cpp2rust_list_iterator_std_basic_string_char___false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_std_basic_string_char___false_::constructor_2(
                &raw mut __v,
                (*before).next,
            );
            __v
        };
    }
    unsafe fn __new_75_class_std_basic_string_char__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Vec<libc::c_char>>,
    ) -> *mut std___cpp2rust_list_node_std_basic_string_char__ {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___std_allocator_std_basic_string_char___;
        let args = args.as_ptr() as *mut Vec<libc::c_char>;
        return __cpp2rust_new_node_2(LvalueRef::bind(&(*this).allocator_), LvalueRef::bind(args));
    }
}
impl Destructible for std_list_std_basic_string_char___std_allocator_std_basic_string_char___ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___std_allocator_std_basic_string_char___;
        std_list_std_basic_string_char___std_allocator_std_basic_string_char___::clear(
            LvalueRef::bind(this),
        );
        {
            let __p = (*this).end_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
pub unsafe fn operator_eq_11(p: LvalueRef<Const<P>>, mut x: i32) -> bool {
    let p = p.as_ptr() as *const P;
    return ((*p).a) == (x);
}
pub unsafe fn operator_eq_12(p: LvalueRef<Const<P>>, q: LvalueRef<Const<P>>) -> bool {
    let p = p.as_ptr() as *const P;
    let q = q.as_ptr() as *const P;
    return (((*p).a) == ((*q).a)) && (((*p).b) == ((*q).b));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct P {
    pub a: i32,
    pub b: i32,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, CxxVector<Vec<libc::c_char>>, |v| {
        temporary!(__tmp_4: [ Vec<libc::c_char> ; 3] = ZeroInitialization::zero_init());
        Constructor::construct(
            v,
            ((&mut (CxxInitializerList::new(
                temporary!(
                    __tmp_4 = [
                        std::slice::from_raw_parts(
                            c"a".as_ptr(),
                            (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec(),
                        std::slice::from_raw_parts(
                            c"b".as_ptr(),
                            (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count() + 1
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
        temporary!(__tmp_8: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_12: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_13: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        {
            match ({
                let mut __tmp_6 = {
                    (match (
                        temporary!(__tmp_8, {
                            temporary!(__tmp_9 = (v).begin());
                            temporary!(__tmp_10 = (v).end());
                            find_13(
                                &raw mut __tmp_8,
                                ParameterObject::bind(&mut __tmp_9),
                                ParameterObject::bind(&mut __tmp_10),
                                &std::mem::transmute(*b"b\0"),
                            )
                        })
                            as *const RandomAccessIterator<Vec<libc::c_char>>,
                        &mut ((v).begin()) as *const RandomAccessIterator<Vec<libc::c_char>>,
                    ) {
                        (__tmp_7, __tmp_11) => {
                            let mut __r: isize = 0;
                            Subtraction::subtraction(
                                &raw mut __r,
                                (__tmp_7).bind_lvalue_const(),
                                (__tmp_11).bind_lvalue_const(),
                            );
                            __r
                        }
                    }) as i64
                };
                {
                    (*libcc2rs::cout_unsafe()).put(__tmp_6);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_5,) => {
                    (*__tmp_5).put(
                        ({
                            temporary!(__tmp_12 = (v).begin());
                            temporary!(__tmp_13 = (v).end());
                            count_14(
                                ParameterObject::bind(&mut __tmp_12),
                                ParameterObject::bind(&mut __tmp_13),
                                &std::mem::transmute(*b"c\0"),
                            )
                        }) as i64,
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    object!(
        l,
        std_list_std_basic_string_char___std_allocator_std_basic_string_char___,
        |l| {
            temporary!(__tmp_14: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_15: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_16: CxxAllocator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            std_list_std_basic_string_char___std_allocator_std_basic_string_char___::constructor_5_1(
                l,
                ParameterObject::bind(temporary!(__tmp_14 = (v).begin())),
                ParameterObject::bind(temporary!(__tmp_15 = (v).end())),
                LvalueRef::bind(temporary!(__tmp_16 = CxxAllocator::zero_init())),
            )
        }
    );
    {
        temporary!(__tmp_18: std___cpp2rust_list_iterator_std_basic_string_char___false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_20: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
        temporary!(__tmp_19: std___cpp2rust_list_iterator_std_basic_string_char___false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_21: std___cpp2rust_list_iterator_std_basic_string_char___false_ = ZeroInitialization::zero_init());
        {
            match ({
                ( *libcc2rs::cout_unsafe()  ).put_str(&string_bytes( &( * ((std___cpp2rust_list_iterator_std_basic_string_char___false_ :: operator_deref ( LvalueRef::bind(& ( * (temporary!(__tmp_18 =   { let _first: std___cpp2rust_list_iterator_std_basic_string_char___false_  = std_list_std_basic_string_char___std_allocator_std_basic_string_char___::begin_19 ( LvalueRef::bind(&raw mut l ) , ) ; let _last: std___cpp2rust_list_iterator_std_basic_string_char___false_  = std_list_std_basic_string_char___std_allocator_std_basic_string_char___::end_22 ( LvalueRef::bind(&raw mut l ) , ) ; find_15 ( _first , _last , & std::mem::transmute(*b"c\0") , ) }   ) ) ) ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) )  ));
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream,)
            {
                (__tmp_17,) => {
                    (  * __tmp_17   ).put(     { temporary!(__tmp_19 =   { let _first: std___cpp2rust_list_iterator_std_basic_string_char___false_  = std_list_std_basic_string_char___std_allocator_std_basic_string_char___::begin_19 ( LvalueRef::bind(&raw mut l ) , ) ; let _last: std___cpp2rust_list_iterator_std_basic_string_char___false_  = std_list_std_basic_string_char___std_allocator_std_basic_string_char___::end_22 ( LvalueRef::bind(&raw mut l ) , ) ; temporary!(__tmp_20, std_basic_string_view_char__std_char_traits_char__::constructor_4(&raw mut __tmp_20, c"zz" .as_ptr() ) ); find_16 ( _first , _last , LvalueRef ::bind ( & mut __tmp_20 ) , ) }   ); temporary!(__tmp_21 = std_list_std_basic_string_char___std_allocator_std_basic_string_char___::end_22 ( LvalueRef::bind(&raw mut l ) , ) ); operator_eq_9 ( LvalueRef ::bind ( & mut __tmp_19 ) , LvalueRef ::bind ( & mut __tmp_21 ) , ) }      );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    let mut k: *const libc::c_char = c"b".as_ptr();
    {
        temporary!(__tmp_23: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_24: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_22: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        {
            {
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                    &(*((Indirection::indirection(
                        (temporary!(__tmp_22, {
                            temporary!(__tmp_23 = (v).begin());
                            temporary!(__tmp_24 = (v).end());
                            find_17(
                                &raw mut __tmp_22,
                                ParameterObject::bind(&mut __tmp_23),
                                ParameterObject::bind(&mut __tmp_24),
                                LvalueRef::bind(&k),
                            )
                        }))
                        .bind_lvalue_const(),
                    ))
                    .as_ptr() as *mut Vec<libc::c_char>)),
                ));
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    object!(ps, CxxVector<P>, |ps| Constructor::construct(
        ps,
        ((&mut (CxxInitializerList::new(
            &mut ([P { a: 1, b: 2 }, P { a: 3, b: 4 },]) as *const P,
            2
        )))
            .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_28: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_29: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_30: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_27: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_33: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_34: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_31: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        {
            match ({
                let mut __tmp_26 = {
                    (*Indirection::indirection(
                        (temporary!(__tmp_27, {
                            temporary!(__tmp_28 = (ps).begin());
                            temporary!(__tmp_29 = (ps).end());
                            temporary!(__tmp_30 = 3);
                            find_18(
                                &raw mut __tmp_27,
                                ParameterObject::bind(&mut __tmp_28),
                                ParameterObject::bind(&mut __tmp_29),
                                LvalueRef::bind(&mut __tmp_30),
                            )
                        }))
                        .bind_lvalue_const(),
                    )
                    .as_ptr())
                    .b
                };
                {
                    (*libcc2rs::cout_unsafe()).put(__tmp_26);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_25,) => {
                    (*__tmp_25).put(Cpp17EqualityComparable::is_equal(
                        (temporary!(
                            __tmp_31,
                            match (&mut (P { a: 3, b: 5 }) as *const P,) {
                                (__tmp_32,) => {
                                    {
                                        let __it = (temporary!(__tmp_33 = (ps).begin()))
                                            .bind_parameter_object()
                                            .as_ptr();
                                        let __last = (temporary!(__tmp_34 = (ps).end()))
                                            .bind_parameter_object()
                                            .as_ptr();
                                        while NotEqualComparable::is_not_equal(
                                            __it.bind_lvalue_const(),
                                            __last.bind_lvalue_const(),
                                        ) && !Cpp17EqualityComparable::is_equal(
                                            Indirection::indirection(__it.bind_lvalue_const()),
                                            (&(*__tmp_32)).bind_lvalue_const(),
                                        ) {
                                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                        }
                                        Constructor::construct(
                                            &raw mut __tmp_31,
                                            (__it.bind_rvalue(),),
                                        );
                                    }
                                }
                            }
                        ))
                        .bind_lvalue_const(),
                        (&mut ((ps).end())).bind_lvalue_const(),
                    ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    object!(n, CxxVector<i64>, |n| Constructor::construct(
        n,
        (
            (&mut (CxxInitializerList::new(&mut ([1_i64, 2_i64, 3_i64,]) as *const i64, 3)))
                .bind_parameter_object(),
        )
    ));
    {
        temporary!(__tmp_39: RandomAccessIterator<i64> = ZeroInitialization::zero_init());
        temporary!(__tmp_40: RandomAccessIterator<i64> = ZeroInitialization::zero_init());
        temporary!(__tmp_41: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_38: RandomAccessIterator<i64> = ZeroInitialization::zero_init());
        temporary!(__tmp_44: RandomAccessIterator<i64> = ZeroInitialization::zero_init());
        temporary!(__tmp_45: RandomAccessIterator<i64> = ZeroInitialization::zero_init());
        temporary!(__tmp_46: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_43: RandomAccessIterator<i64> = ZeroInitialization::zero_init());
        {
            match ({
                let mut __tmp_36 = {
                    (match (
                        temporary!(__tmp_38, {
                            temporary!(__tmp_39 = (n).begin());
                            temporary!(__tmp_40 = (n).end());
                            temporary!(__tmp_41 = 2);
                            find_19(
                                &raw mut __tmp_38,
                                ParameterObject::bind(&mut __tmp_39),
                                ParameterObject::bind(&mut __tmp_40),
                                LvalueRef::bind(&mut __tmp_41),
                            )
                        }) as *const RandomAccessIterator<i64>,
                        &mut ((n).begin()) as *const RandomAccessIterator<i64>,
                    ) {
                        (__tmp_37, __tmp_42) => {
                            let mut __r: isize = 0;
                            Subtraction::subtraction(
                                &raw mut __r,
                                (__tmp_37).bind_lvalue_const(),
                                (__tmp_42).bind_lvalue_const(),
                            );
                            __r
                        }
                    }) as i64
                };
                {
                    (*libcc2rs::cout_unsafe()).put(__tmp_36);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_35,) => {
                    (*__tmp_35).put(Cpp17EqualityComparable::is_equal(
                        (temporary!(__tmp_43, {
                            temporary!(__tmp_44 = (n).begin());
                            temporary!(__tmp_45 = (n).end());
                            temporary!(__tmp_46 = 2.5_f64);
                            find_20(
                                &raw mut __tmp_43,
                                ParameterObject::bind(&mut __tmp_44),
                                ParameterObject::bind(&mut __tmp_45),
                                LvalueRef::bind(&mut __tmp_46),
                            )
                        }))
                        .bind_lvalue_const(),
                        (&mut ((n).end())).bind_lvalue_const(),
                    ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    let mut arr: [Vec<libc::c_char>; 2] = [
        std::slice::from_raw_parts(
            c"x".as_ptr(),
            (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count() + 1,
        )
        .to_vec(),
        std::slice::from_raw_parts(
            c"y".as_ptr(),
            (0..).take_while(|&i| *(c"y".as_ptr()).add(i) != 0).count() + 1,
        )
        .to_vec(),
    ];
    let _dtor_arr = DestroyGuard::new(&raw mut arr);
    {
        {
            let mut __tmp_47 = {
                ((({
                    let _first: *const Vec<libc::c_char> = begin_0(&arr);
                    let _last: *const Vec<libc::c_char> = end_1(&arr);
                    find_21(_first, _last, &std::mem::transmute(*b"y\0"))
                }) as usize)
                    .wrapping_sub(arr.as_ptr() as usize)
                    .cast_signed()
                    / ::std::mem::size_of::<Vec<libc::c_char>>().cast_signed())
                    as i64
            };
            (*libcc2rs::cout_unsafe()).put(__tmp_47);
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    let mut buf: [libc::c_char; 6] = std::mem::transmute(*b"hello\0");
    {
        temporary!(__tmp_50: *mut libc::c_char = ZeroInitialization::zero_init());
        temporary!(__tmp_51: *mut libc::c_char = ZeroInitialization::zero_init());
        {
            {
                let mut __tmp_48 = {
                    (({
                        let mut __v: *mut libc::c_char = ZeroInitialization::zero_init();
                        match (&mut ('l' as libc::c_char) as *const libc::c_char,) {
                            (__tmp_49,) => {
                                let __it = (temporary!(__tmp_50 = buf.as_mut_ptr()))
                                    .bind_parameter_object()
                                    .as_ptr();
                                let __last =
                                    (temporary!(__tmp_51 = buf.as_mut_ptr().offset((5) as isize)))
                                        .bind_parameter_object()
                                        .as_ptr();
                                while NotEqualComparable::is_not_equal(
                                    __it.bind_lvalue_const(),
                                    __last.bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                    (&(*__tmp_49)).bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                }
                                Constructor::construct(&raw mut __v, (__it.bind_rvalue(),));
                            }
                        };
                        __v
                    } as usize)
                        .wrapping_sub(buf.as_mut_ptr() as usize)
                        .cast_signed()
                        / ::std::mem::size_of::<libc::c_char>().cast_signed())
                        as i64
                };
                (*libcc2rs::cout_unsafe()).put(__tmp_48);
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    0
}
pub unsafe fn find_13(
    __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    value: *const [libc::c_char; 2],
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    'loop_: while (NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && (!(match (
        ((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut Vec<libc::c_char>)
            as *const Vec<libc::c_char>,
        { (*value).as_ptr() },
    ) {
        (__tmp_52, mut __tmp_53) => {
            (*__tmp_52) == {
                std::slice::from_raw_parts(
                    __tmp_53,
                    (0..).take_while(|&i| *(__tmp_53).add(i) != 0).count() + 1,
                )
                .to_vec()
            }
        }
    })) {
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((first).bind_rvalue(),));
    return;
}
pub unsafe fn find_15(
    mut first: std___cpp2rust_list_iterator_std_basic_string_char___false_,
    mut last: std___cpp2rust_list_iterator_std_basic_string_char___false_,
    value: *const [libc::c_char; 2],
) -> std___cpp2rust_list_iterator_std_basic_string_char___false_ {
    'loop_: while ({
        let _a: *const std___cpp2rust_list_iterator_std_basic_string_char___false_ = &first;
        operator_ne_10(LvalueRef::bind(_a), LvalueRef::bind(&last))
    }) && (!(match (
        ((std___cpp2rust_list_iterator_std_basic_string_char___false_::operator_deref(
            LvalueRef::bind(&raw const first),
        ))
        .as_ptr() as *mut Vec<libc::c_char>) as *const Vec<libc::c_char>,
        { (*value).as_ptr() },
    ) {
        (__tmp_54, mut __tmp_55) => {
            (*__tmp_54) == {
                std::slice::from_raw_parts(
                    __tmp_55,
                    (0..).take_while(|&i| *(__tmp_55).add(i) != 0).count() + 1,
                )
                .to_vec()
            }
        }
    })) {
        std___cpp2rust_list_iterator_std_basic_string_char___false_::operator_inc_6(
            LvalueRef::bind(&raw mut first),
        );
    }
    return first;
}
pub unsafe fn find_16(
    mut first: std___cpp2rust_list_iterator_std_basic_string_char___false_,
    mut last: std___cpp2rust_list_iterator_std_basic_string_char___false_,
    value: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
) -> std___cpp2rust_list_iterator_std_basic_string_char___false_ {
    let value = value.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
    'loop_: while ({
        let _a: *const std___cpp2rust_list_iterator_std_basic_string_char___false_ = &first;
        operator_ne_10(LvalueRef::bind(_a), LvalueRef::bind(&last))
    }) && (!({
        let _a: std_basic_string_view_char__std_char_traits_char__ =
            basic_string_convert_22(LvalueRef::bind(
                &(*((std___cpp2rust_list_iterator_std_basic_string_char___false_::operator_deref(
                    LvalueRef::bind(&raw const first),
                ))
                .as_ptr() as *mut Vec<libc::c_char>)),
            ));
        operator_eq_7(_a, *value)
    })) {
        std___cpp2rust_list_iterator_std_basic_string_char___false_::operator_inc_6(
            LvalueRef::bind(&raw mut first),
        );
    }
    return first;
}
pub unsafe fn find_17(
    __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    value: LvalueRef<Const<*const libc::c_char>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let value = value.as_ptr() as *const *const libc::c_char;
    'loop_: while (NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && (!((*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
        as *mut Vec<libc::c_char>))
        == {
            std::slice::from_raw_parts(
                *value,
                (0..).take_while(|&i| *(*value).add(i) != 0).count() + 1,
            )
            .to_vec()
        }))
    {
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((first).bind_rvalue(),));
    return;
}
pub unsafe fn find_18(
    __return: *mut RandomAccessIterator<P>,
    first: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
    value: LvalueRef<Const<i32>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<P>;
    let last = last.as_ptr() as *mut RandomAccessIterator<P>;
    let value = value.as_ptr() as *const i32;
    'loop_: while (NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && (!({
        let _p: *const P =
            &(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut P));
        operator_eq_11(LvalueRef::bind(_p), *value)
    })) {
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((first).bind_rvalue(),));
    return;
}
pub unsafe fn find_19(
    __return: *mut RandomAccessIterator<i64>,
    first: ParameterObject<RandomAccessIterator<i64>>,
    last: ParameterObject<RandomAccessIterator<i64>>,
    value: LvalueRef<Const<i32>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i64>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i64>;
    let value = value.as_ptr() as *const i32;
    'loop_: while (NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && (!((*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
        as *mut i64))
        == ((*value) as i64)))
    {
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((first).bind_rvalue(),));
    return;
}
pub unsafe fn find_20(
    __return: *mut RandomAccessIterator<i64>,
    first: ParameterObject<RandomAccessIterator<i64>>,
    last: ParameterObject<RandomAccessIterator<i64>>,
    value: LvalueRef<Const<f64>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i64>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i64>;
    let value = value.as_ptr() as *const f64;
    'loop_: while (NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && (!(((*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
        as *mut i64)) as f64)
        == (*value)))
    {
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((first).bind_rvalue(),));
    return;
}
pub unsafe fn find_21(
    mut first: *const Vec<libc::c_char>,
    mut last: *const Vec<libc::c_char>,
    value: *const [libc::c_char; 2],
) -> *const Vec<libc::c_char> {
    'loop_: while ((first) != (last))
        && (!({
            let mut __tmp_56 = { (*value).as_ptr() };
            (*first) == {
                std::slice::from_raw_parts(
                    __tmp_56,
                    (0..).take_while(|&i| *(__tmp_56).add(i) != 0).count() + 1,
                )
                .to_vec()
            }
        }))
    {
        first.prefix_inc();
    }
    return first;
}
pub unsafe fn count_14(
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    value: *const [libc::c_char; 2],
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if match (
                ((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                    as *mut Vec<libc::c_char>) as *const Vec<libc::c_char>,
                { (*value).as_ptr() },
            ) {
                (__tmp_57, mut __tmp_58) => {
                    (*__tmp_57) == {
                        std::slice::from_raw_parts(
                            __tmp_58,
                            (0..).take_while(|&i| *(__tmp_58).add(i) != 0).count() + 1,
                        )
                        .to_vec()
                    }
                }
            } {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return n;
}
pub unsafe fn allocator_allocate_23(
    self_: LvalueRef<CxxAllocator<P>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut P {
    let self_ = self_.as_ptr() as *mut CxxAllocator<P>;
    return <CxxAllocator<P> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_24(
    self_: LvalueRef<CxxAllocator<i64>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i64 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i64>;
    return <CxxAllocator<i64> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_25(
    self_: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Vec<libc::c_char> {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    return <CxxAllocator<Vec<libc::c_char>> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_26(_a0: LvalueRef<Const<CxxAllocator<P>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<P>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<P>() as u64) as usize;
}
pub unsafe fn allocator_max_size_27(_a0: LvalueRef<Const<CxxAllocator<i64>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i64>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i64>() as u64) as usize;
}
pub unsafe fn allocator_max_size_28(
    _a0: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Vec<libc::c_char>>() as u64) as usize;
}
pub unsafe fn allocator_construct_29(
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
pub unsafe fn allocator_construct_30(
    _a0: LvalueRef<CxxAllocator<P>>,
    mut object: *mut P,
    args: LvalueRef<Const<P>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<P>;
    let args = args.as_ptr() as *const P;
    {
        let __p: *mut P = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_31(
    _a0: LvalueRef<CxxAllocator<i64>>,
    mut object: *mut i64,
    args: LvalueRef<Const<i64>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i64>;
    let args = args.as_ptr() as *const i64;
    {
        let __p: *mut i64 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_32(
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
pub unsafe fn allocator_construct_33(
    _a0: LvalueRef<CxxAllocator<P>>,
    mut object: *mut P,
    args: RvalueRef<P>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<P>;
    let args = args.as_ptr() as *mut P;
    {
        let __p: *mut P = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_34(
    _a0: LvalueRef<CxxAllocator<i64>>,
    mut object: *mut i64,
    args: RvalueRef<i64>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i64>;
    let args = args.as_ptr() as *mut i64;
    {
        let __p: *mut i64 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_35(_a0: LvalueRef<CxxAllocator<P>>, mut object: *mut P) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<P>;
}
pub unsafe fn allocator_destroy_36(_a0: LvalueRef<CxxAllocator<i64>>, mut object: *mut i64) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i64>;
}
pub unsafe fn allocator_destroy_37(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn basic_string_convert_22(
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
pub unsafe fn char_traits_eq_6(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let a = a.as_ptr() as *const libc::c_char;
    let b = b.as_ptr() as *const libc::c_char;
    return ((*a) as i32) == ((*b) as i32);
}
pub unsafe fn char_traits_lt_5(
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
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Const<Self>>> for P {
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Self>, b: LvalueRef<Const<Self>>) {
        let a = a.as_ptr() as *mut Self;
        let b = b.as_ptr() as *const Self;
        __return.write({
            let _p: *const Self = a;
            operator_eq_12(LvalueRef::bind(_p), LvalueRef::bind(b))
        });
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for P {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for P {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl CopyAssignable for std_list_std_basic_string_char___std_allocator_std_basic_string_char___ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_list_std_basic_string_char___std_allocator_std_basic_string_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_list_std_basic_string_char___std_allocator_std_basic_string_char___ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_list_std_basic_string_char___std_allocator_std_basic_string_char___::move_assign is never defined"
        )
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
