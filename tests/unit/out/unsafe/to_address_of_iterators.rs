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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_sentinel_t {
    __empty: EmptyObject,
}
pub static mut default_sentinel_0: std::cell::LazyCell<std_default_sentinel_t> =
    std::cell::LazyCell::new(|| unsafe { <std_default_sentinel_t>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_int_ptr_ {
    base_: *mut i32,
}
impl std_reverse_iterator_int_ptr_ {}
impl IteratorTraits for std_reverse_iterator_int_ptr_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub static mut in_place_index_1: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
pub static mut disable_sized_range_2: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut enable_borrowed_range_3: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_int_ {
    __empty: EmptyObject,
}
impl std_default_delete_int_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut i32) {
        let this = this.as_ptr() as *const std_default_delete_int_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((::std::mem::size_of::<i32>()) > (0_usize), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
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
pub struct std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub pointer_: *mut i32,
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut i32) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut i32) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        let mut deleter: std_default_delete_int_ = <std_default_delete_int_>::default();
        std_default_delete_int_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut i32) {
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_2(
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
pub struct std_unique_ptr_int__std_default_delete_int__ {
    data_: std___unique_ptr_data_int_ptr__std_default_delete_int___true_,
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__;
        return (*this).data_.pointer_;
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut i32 = (*this).data_.pointer_;
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
pub unsafe fn make_unique_4(
    __return: *mut std_unique_ptr_int__std_default_delete_int__,
    args: RvalueRef<i32>,
) {
    let args = args.as_ptr() as *mut i32;
    std_unique_ptr_int__std_default_delete_int__::constructor_3_1(
        __return,
        Box::leak(Box::new(*args)) as *mut i32,
    );
    return;
}
pub static mut dynamic_extent_5: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
impl std_span_int__18446744073709551615_ {
    pub unsafe fn constructor_2_1(this: *mut Self, mut first: *mut i32, mut count: usize) {
        (&raw mut (*this).data_).write(if (count) == (0_usize) {
            std::ptr::null_mut()
        } else {
            to_address_6(first)
        });
        (&raw mut (*this).size_).write(count);
        std_span_int__18446744073709551615_::__check(count);
    }
}
impl std_span_int__18446744073709551615_ {
    pub unsafe fn constructor_3_2(this: *mut Self, mut first: *mut i32, mut last: *mut i32) {
        (&raw mut (*this).data_).write(if (first) == (last) {
            std::ptr::null_mut()
        } else {
            to_address_6(first)
        });
        (&raw mut (*this).size_).write(
            (((last as usize).wrapping_sub(first as usize).cast_signed()
                / ::std::mem::size_of::<i32>().cast_signed()) as i64) as usize,
        );
        std_span_int__18446744073709551615_::__check((*this).size_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_span_int__18446744073709551615_ {
    data_: *mut i32,
    size_: usize,
}
impl std_span_int__18446744073709551615_ {
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_span_int__18446744073709551615_;
        return (*this).size_;
    }
    pub unsafe fn back(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const std_span_int__18446744073709551615_;
        return LvalueRef::bind(
            &mut (*(({
                let _i: usize = ((*this).size_).wrapping_sub(1_usize);
                std_span_int__18446744073709551615_::operator_index(
                    LvalueRef::bind(&raw const (*this)),
                    _i,
                )
            })
            .as_ptr() as *mut i32)),
        );
    }
    pub unsafe fn operator_index(this: LvalueRef<Const<Self>>, mut i: usize) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const std_span_int__18446744073709551615_;
        if (i) >= ((*this).size_) {
            std::process::abort();
        }
        return LvalueRef::bind(&mut (*(*this).data_.offset((i) as isize)));
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr() as *const std_span_int__18446744073709551615_;
        return (*this).data_;
    }
    pub unsafe fn begin(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr() as *const std_span_int__18446744073709551615_;
        return (*this).data_;
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr() as *const std_span_int__18446744073709551615_;
        return (*this).data_.offset(((*this).size_) as isize);
    }
    unsafe fn __check(mut count: usize) {
        {}
    }
}
impl std_span_int__18446744073709551615_ {}
impl std_span_int__18446744073709551615_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__Counted {
    __empty: EmptyObject,
}
impl std_ranges_views__Counted {
    pub unsafe fn operator_call_1_int_ptr(
        this: LvalueRef<Const<Self>>,
        mut i_: *mut i32,
        mut n_: isize,
    ) -> std_span_int__18446744073709551615_ {
        let this = this.as_ptr() as *const std_ranges_views__Counted;
        {
            return {
                let mut __v: std_span_int__18446744073709551615_ = ZeroInitialization::zero_init();
                std_span_int__18446744073709551615_::constructor_2_1(
                    &raw mut __v,
                    __to_address_8(i_),
                    n_ as usize,
                );
                __v
            };
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___(
        this: LvalueRef<Const<Self>>,
        i_: ParameterObject<RandomAccessIterator<i32>>,
        mut n_: i64,
    ) -> std_span_int__18446744073709551615_ {
        let i_ = i_.as_ptr() as *mut RandomAccessIterator<i32>;
        let this = this.as_ptr() as *const std_ranges_views__Counted;
        {
            return {
                let mut __v: std_span_int__18446744073709551615_ = ZeroInitialization::zero_init();
                std_span_int__18446744073709551615_::constructor_2_1(
                    &raw mut __v,
                    __normal_iterator_std___to_address_9(LvalueRef::bind(i_)),
                    n_ as usize,
                );
                __v
            };
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut counted_10: std::cell::LazyCell<std_ranges_views__Counted> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Counted>::default() });
pub static mut elements_11: std::cell::LazyCell<std_ranges_views__Elements_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Elements_0_>::default() });
pub static mut elements_12: std::cell::LazyCell<std_ranges_views__Elements_1_> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Elements_1_>::default() });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut x: [i32; 5] = [1, 2, 3, 4, 5];
    object!(
        r,
        std_span_int__18446744073709551615_::constructor_3_2(
            x.as_mut_ptr(),
            x.as_mut_ptr().offset((5) as isize)
        )
    );
    let mut v: std_span_int__18446744073709551615_ =
        std_ranges_views__Counted::operator_call_1_int_ptr(
            LvalueRef::bind(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut counted_10)),
            ),
            std_span_int__18446744073709551615_::begin(LvalueRef::bind(&raw const r)),
            4_isize,
        );
    libc::printf(
        c"%zu %d\n".as_ptr() as *const libc::c_char,
        std_span_int__18446744073709551615_::size(LvalueRef::bind(&raw const v)),
        *((std_span_int__18446744073709551615_::back(LvalueRef::bind(&raw const v))).as_ptr()
            as *mut i32),
    );
    object!(w, CxxVector<i32>, |w| Constructor::construct(
        w,
        (
            (&mut (CxxInitializerList::new(&mut ([5, 6,]) as *const i32, 2)))
                .bind_parameter_object(),
        )
    ));
    {
        temporary!(__tmp_1: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_0: std_span_int__18446744073709551615_ = ZeroInitialization::zero_init());
        libc:: printf ( c"%d\n" .as_ptr() as *const libc::c_char ,     * ((std_span_int__18446744073709551615_::back ( LvalueRef::bind(& ( * (temporary!(__tmp_0 =   { let __object = &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut counted_10)) ; temporary!(__tmp_1 = (w ).begin() ); std_ranges_views__Counted :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(__object) , ParameterObject::bind(& mut __tmp_1) , 2_i64 , ) }   ) ) ) ) , ) ).as_ptr() as *mut i32 )     , )
    };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        *to_address_6(std_span_int__18446744073709551615_::begin(LvalueRef::bind(
            &raw const r,
        ))),
    );
    let mut s: Vec<libc::c_char> = std::slice::from_raw_parts(
        c"abc".as_ptr(),
        (0..)
            .take_while(|&i| *(c"abc".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_s = DestroyGuard::new(&raw mut s);
    {
        temporary!(__tmp_2: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        libc::printf(c"%s\n".as_ptr() as *const libc::c_char, {
            temporary!(__tmp_2 = RandomAccessIterator::Vec((s).as_mut_ptr()));
            to_address_13(LvalueRef::bind(&mut __tmp_2))
        })
    };
    object!(p, std_unique_ptr_int__std_default_delete_int__, |p| {
        temporary!(__tmp_3: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_3 = 4);
            make_unique_4(p, RvalueRef::bind(&mut __tmp_3))
        }
    });
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        *to_address_14(LvalueRef::bind(&p)),
    );
    0
}
pub unsafe fn to_address_6(mut p: *mut i32) -> *mut i32 {
    return p;
}
pub unsafe fn to_address_15(mut p: *mut libc::c_char) -> *mut libc::c_char {
    return p;
}
pub unsafe fn to_address_13(
    p: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
) -> *mut libc::c_char {
    let p = p.as_ptr() as *const RandomAccessIterator<libc::c_char>;
    {
        return to_address_15(Indirection::indirection((p).bind_lvalue_const()).as_ptr());
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn to_address_14(
    p: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
) -> *mut i32 {
    let p = p.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__;
    {
        return to_address_6(
            std_unique_ptr_int__std_default_delete_int__::operator_arrow(LvalueRef::bind(
                &raw const (*p),
            )),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __to_address_8(mut p: *mut i32) -> *mut i32 {
    return p;
}
pub unsafe fn __normal_iterator_std___to_address_9(
    it: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> *mut i32 {
    let it = it.as_ptr() as *const RandomAccessIterator<i32>;
    return (Indirection::indirection((it).bind_lvalue_const())).as_ptr() as *mut i32;
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_ranges_views__Elements_1_;
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_ranges_views__Elements_0_;
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_int__std_default_delete_int__::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const default_sentinel_0);
    std::cell::LazyCell::force(&*&raw const in_place_index_1);
    std::cell::LazyCell::force(&*&raw const disable_sized_range_2);
    std::cell::LazyCell::force(&*&raw const enable_borrowed_range_3);
    std::cell::LazyCell::force(&*&raw const dynamic_extent_5);
    std::cell::LazyCell::force(&*&raw const counted_10);
    std::cell::LazyCell::force(&*&raw const elements_11);
    std::cell::LazyCell::force(&*&raw const elements_12);
}
