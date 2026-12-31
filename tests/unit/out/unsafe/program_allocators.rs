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
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std_exception {
    pub __vptr: VPtr<std_exception_VTable>,
}
pub struct std_exception_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std_exception, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std_exception),
    pub __destroy: unsafe fn(*mut std_exception),
    pub what: unsafe fn(LvalueRef<Const<std_exception>>) -> *const libc::c_char,
}
impl std_exception {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_exception>(c"St9exception"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_exception::what(LvalueRef::bind((__this.as_ptr() as *const std_exception)))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_exception>>) -> *const libc::c_char {
        let __f = (*(this.as_ptr() as *const std_exception)).__vptr.get().what;
        __f(this)
    }
}
impl Polymorphic for std_exception {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_exception) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_exception {
    unsafe fn delete_virtual(__p: *mut std_exception) {
        let __p = (__p as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_exception {
    unsafe fn destroy_virtual(this: LvalueRef<std_exception>) {
        let __p = (this.as_ptr() as *mut std_exception);
        let __p = (__p as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_exception {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_exception>>) {
        let _a0 = (_a0.as_ptr() as *const std_exception);
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_exception);
        return c"std::exception".as_ptr();
    }
}
impl Destructible for std_exception {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_exception);
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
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
pub struct std_bad_alloc {
    pub __base: std_exception,
}
impl std_bad_alloc {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_alloc>(c"St9bad_alloc"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std_bad_alloc, __base) as *mut std_bad_alloc);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_alloc>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (base_ptr!(__p, __base) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_bad_alloc, __base) as *mut std_bad_alloc);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_bad_alloc, __base) as *mut std_bad_alloc);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_alloc::what(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_exception),
                    std_bad_alloc,
                    __base
                ) as *const std_bad_alloc),
            ))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_bad_alloc>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const std_bad_alloc), __base) as *const std_exception),
        ))
    }
}
impl Upcast<std_exception> for std_bad_alloc {
    unsafe fn upcast(__p: *mut std_bad_alloc) -> *mut std_exception {
        (base_ptr!(__p, __base) as *mut std_exception)
    }
}
impl Downcast<std_bad_alloc> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_bad_alloc {
        (derived_ptr!(__p, std_bad_alloc, __base) as *mut std_bad_alloc)
    }
}
impl Polymorphic for std_bad_alloc {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_bad_alloc) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_bad_alloc {
    unsafe fn delete_virtual(__p: *mut std_bad_alloc) {
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_alloc {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_alloc>) {
        let __p = (this.as_ptr() as *mut std_bad_alloc);
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_alloc {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_bad_alloc);
        return c"std::bad_alloc".as_ptr();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_alloc>>) {
        let _a0 = (_a0.as_ptr() as *const std_bad_alloc);
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_alloc>) {
        let _a0 = (_a0.as_ptr() as *mut std_bad_alloc);
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_exception::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __pthread_internal_list {
    pub __prev: *mut __pthread_internal_list,
    pub __next: *mut __pthread_internal_list,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __pthread_mutex_s {
    pub __lock: i32,
    pub __count: u32,
    pub __owner: i32,
    pub __nusers: u32,
    pub __kind: i32,
    pub __spins: i16,
    pub __elision: i16,
    pub __list: __pthread_internal_list,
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_Pool_Noisy__Slotarrarr_ {
    __empty: u8,
}
impl std_default_delete_Pool_Noisy__Slotarrarr_ {
    pub unsafe fn operator_call_3_union_Pool_struct_Noisy__Slot(
        this: LvalueRef<Const<Self>>,
        mut p: *mut Pool_Noisy__Slot,
    ) {
        let this = (this.as_ptr() as *const std_default_delete_Pool_Noisy__Slotarrarr_);
        const _: () = assert!(
            ((::std::mem::size_of::<Pool_Noisy__Slot>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                let __n = libcc2rs::take_array_length(__p);
                for __i in (0..__n).rev() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p.add(__i)));
                }
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(__p, __n)))
            }
        };
    }
}
impl std___unique_ptr_data_Pool_Noisy__Slot_ptr__std_default_delete_Pool_Noisy__Slotarrarr___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut Pool_Noisy__Slot,
        _a1: LvalueRef<std___unique_ptr_data_Pool_Noisy__Slot_ptr__std_default_delete_Pool_Noisy__Slotarrarr___true_ >,
        mut _a2: TrueType,
    ) {
        let _a1 = (_a1.as_ptr() as *mut std___unique_ptr_data_Pool_Noisy__Slot_ptr__std_default_delete_Pool_Noisy__Slotarrarr___true_ );
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Pool_Noisy__Slot_ptr__std_default_delete_Pool_Noisy__Slotarrarr___true_
{
    pub pointer_: *mut Pool_Noisy__Slot,
}
impl std___unique_ptr_data_Pool_Noisy__Slot_ptr__std_default_delete_Pool_Noisy__Slotarrarr___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Pool_Noisy__Slot) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Pool_Noisy__Slot) {
        let this = (this.as_ptr() as *mut std___unique_ptr_data_Pool_Noisy__Slot_ptr__std_default_delete_Pool_Noisy__Slotarrarr___true_ );
        let mut deleter: std_default_delete_Pool_Noisy__Slotarrarr_ =
            <std_default_delete_Pool_Noisy__Slotarrarr_>::default();
        std_default_delete_Pool_Noisy__Slotarrarr_::operator_call_3_union_Pool_struct_Noisy__Slot(
            LvalueRef::bind(&raw const deleter),
            p,
        );
    }
}
impl std___unique_ptr_data_Noisy_ptr__Pool_Noisy__Del__false_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        mut p: *mut Noisy,
        deleter: RvalueRef<Pool_Noisy__Del>,
    ) {
        let deleter = (deleter.as_ptr() as *mut Pool_Noisy__Del);
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).deleter_).write((*deleter));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Noisy_ptr__Pool_Noisy__Del__false_ {
    pub pointer_: *mut Noisy,
    pub deleter_: Pool_Noisy__Del,
}
impl std___unique_ptr_data_Noisy_ptr__Pool_Noisy__Del__false_ {
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Noisy) {
        let this = (this.as_ptr() as *mut std___unique_ptr_data_Noisy_ptr__Pool_Noisy__Del__false_);
        Pool_Noisy__Del::operator_call(LvalueRef::bind(&raw const (*this).deleter_), p);
    }
}
impl std_unique_ptr_Pool_Noisy__Slotarrarr__std_default_delete_Pool_Noisy__Slotarrarr__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Pool_Noisy__Slot) {
        std___unique_ptr_data_Pool_Noisy__Slot_ptr__std_default_delete_Pool_Noisy__Slotarrarr___true_::constructor_2(&raw mut (*this).data_, p ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_unique_ptr_Pool_Noisy__Slotarrarr__std_default_delete_Pool_Noisy__Slotarrarr__ { data_ : std___unique_ptr_data_Pool_Noisy__Slot_ptr__std_default_delete_Pool_Noisy__Slotarrarr___true_ , }
impl std_unique_ptr_Pool_Noisy__Slotarrarr__std_default_delete_Pool_Noisy__Slotarrarr__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<
            std_unique_ptr_Pool_Noisy__Slotarrarr__std_default_delete_Pool_Noisy__Slotarrarr__,
        >,
    ) {
        let other = (other.as_ptr() as *mut std_unique_ptr_Pool_Noisy__Slotarrarr__std_default_delete_Pool_Noisy__Slotarrarr__ );
        std___unique_ptr_data_Pool_Noisy__Slot_ptr__std_default_delete_Pool_Noisy__Slotarrarr___true_::constructor_4_1(&raw mut (*this).data_, std_unique_ptr_Pool_Noisy__Slotarrarr__std_default_delete_Pool_Noisy__Slotarrarr__::release ( LvalueRef::bind(&raw mut ( * other ) ) , ) , LvalueRef::bind(& mut ( * other ) . data_ ), TrueType ) ;
    }
    pub unsafe fn operator_index(
        this: LvalueRef<Const<Self>>,
        mut i: usize,
    ) -> LvalueRef<Pool_Noisy__Slot> {
        let this = (this.as_ptr() as *const std_unique_ptr_Pool_Noisy__Slotarrarr__std_default_delete_Pool_Noisy__Slotarrarr__ );
        return LvalueRef::bind(&mut (*(*this).data_.pointer_.offset((i) as isize)));
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut Pool_Noisy__Slot {
        let this = (this.as_ptr() as *mut std_unique_ptr_Pool_Noisy__Slotarrarr__std_default_delete_Pool_Noisy__Slotarrarr__ );
        let mut p: *mut Pool_Noisy__Slot = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible
    for std_unique_ptr_Pool_Noisy__Slotarrarr__std_default_delete_Pool_Noisy__Slotarrarr__
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_Pool_Noisy__Slotarrarr__std_default_delete_Pool_Noisy__Slotarrarr__ );
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut Pool_Noisy__Slot = (*this).data_.pointer_;
                std___unique_ptr_data_Pool_Noisy__Slot_ptr__std_default_delete_Pool_Noisy__Slotarrarr___true_::__destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_Noisy__Pool_Noisy__Del_ {
    pub unsafe fn constructor_5_1(
        this: *mut Self,
        mut p: *mut Noisy,
        deleter: RvalueRef<Pool_Noisy__Del>,
    ) {
        let deleter = (deleter.as_ptr() as *mut Pool_Noisy__Del);
        std___unique_ptr_data_Noisy_ptr__Pool_Noisy__Del__false_::constructor_3_1(
            &raw mut (*this).data_,
            p,
            RvalueRef::bind(deleter),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_unique_ptr_Noisy__Pool_Noisy__Del_ {
    data_: std___unique_ptr_data_Noisy_ptr__Pool_Noisy__Del__false_,
}
impl std_unique_ptr_Noisy__Pool_Noisy__Del_ {
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Noisy {
        let this = (this.as_ptr() as *const std_unique_ptr_Noisy__Pool_Noisy__Del_);
        return (*this).data_.pointer_;
    }
}
impl Destructible for std_unique_ptr_Noisy__Pool_Noisy__Del_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_Noisy__Pool_Noisy__Del_);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut Noisy = (*this).data_.pointer_;
                std___unique_ptr_data_Noisy_ptr__Pool_Noisy__Del__false_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
pub unsafe fn make_unique_0(
    __return: *mut std_unique_ptr_Pool_Noisy__Slotarrarr__std_default_delete_Pool_Noisy__Slotarrarr__,
    mut size: usize,
) {
    std_unique_ptr_Pool_Noisy__Slotarrarr__std_default_delete_Pool_Noisy__Slotarrarr__::constructor_3_1(__return, libcc2rs::leak_array( { let __n = (size ) as usize; let __p: &mut [Pool_Noisy__Slot] = Box::leak((0..__n).map(|_| <Pool_Noisy__Slot>::zero_init()).collect::<Box<[Pool_Noisy__Slot]>>()); for __i in 0..__n { Pool_Noisy__Slot::constructor_1(&raw mut __p[__i]) ;
} __p } ) ) ;
    return;
}
#[repr(C, align(16))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
struct Arena_Block {
    pub next: *mut Arena_Block,
    pub used: usize,
    pub cap: usize,
    __pad0: [u8; 8],
    pub data: [u8; 1],
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
struct Arena_Fin {
    pub f: Option<unsafe fn(*mut ::libc::c_void)>,
    pub p: *mut ::libc::c_void,
    pub next: *mut Arena_Fin,
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Arena {
    h_: *mut Arena_Block,
    fin_: *mut Arena_Fin,
}
impl Arena {
    unsafe fn raw_(this: LvalueRef<Self>, mut n: usize, mut al: usize) -> *mut ::libc::c_void {
        let this = (this.as_ptr() as *mut Arena);
        if !((*this).h_).is_null() {
            let mut o: usize = (((((*(*this).h_).used).wrapping_add(al)).wrapping_sub(1_usize))
                & (!((al).wrapping_sub(1_usize))));
            if (((o).wrapping_add(n)) <= ((*(*this).h_).cap)) {
                (*(*this).h_).used = (o).wrapping_add(n);
                return ((*(*this).h_).data.as_mut_ptr().offset((o) as isize)
                    as *mut ::libc::c_void);
            }
        }
        let mut cap: usize = (({
            temporary!(__tmp_0: u64 = ZeroInitialization::zero_init());
            temporary!(__tmp_1: u64 = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_0 = ((n).wrapping_add(al) as u64));
                temporary!(__tmp_1 = 256_u64);
                (*{
                    let __a: *const _ = (&mut __tmp_0);
                    let __b: *const _ = (&mut __tmp_1);
                    if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                })
            }
        }) as usize);
        let mut b: *mut Arena_Block = ((c_malloc(
            ((::std::mem::size_of::<Arena_Block>() as u64).wrapping_add((cap as u64)) as usize),
        )) as *mut Arena_Block);
        if !(!(b).is_null()) {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_bad_alloc = Box::leak(Box::new(<std_bad_alloc>::zero_init()));
                    std_bad_alloc::constructor_1(__p);
                    __p
                },
                "std::bad_alloc",
                [
                    ("St9bad_alloc", |__p| Box::new(__p)),
                    ("St9exception", |__p| {
                        Box::new((base_ptr!(__p, __base) as *mut std_exception))
                    }),
                ],
            );
        }
        (*b).next = (*this).h_;
        (*b).used = 0_usize;
        (*b).cap = cap;
        (*this).h_ = b;
        return Arena::raw_(LvalueRef::bind(this), n, al);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn make_5_struct_Noisy_int_const_char__ref_arr4arr(
        this: LvalueRef<Self>,
        a_0: RvalueRef<i32>,
        a_1: *const [libc::c_char; 4],
    ) -> *mut Noisy {
        let this = (this.as_ptr() as *mut Arena);
        let a_0 = (a_0.as_ptr() as *mut i32);
        let mut p: *mut Noisy = {
            let __p: *mut Noisy = (Arena::raw_(
                LvalueRef::bind(this),
                ::std::mem::size_of::<Noisy>(),
                ::std::mem::align_of::<Noisy>(),
            ))
            .cast();
            {
                temporary!(__tmp_2: Vec<libc::c_char> = ZeroInitialization::zero_init());
                Noisy::constructor_1(
                    __p,
                    (*a_0),
                    ParameterObject::bind(temporary!(
                        __tmp_2 = {
                            let mut __tmp_3 = { (*a_1).as_ptr() };
                            std::slice::from_raw_parts(
                                (__tmp_3),
                                (0..).take_while(|&i| *(__tmp_3).add(i) != 0).count() + 1,
                            )
                            .to_vec()
                        }
                    )),
                )
            };
            __p
        };
        {
            (*this).fin_ = {
                let __p: *mut Arena_Fin = (Arena::raw_(
                    LvalueRef::bind(this),
                    ::std::mem::size_of::<Arena_Fin>(),
                    ::std::mem::align_of::<Arena_Fin>(),
                ))
                .cast();
                (__p).write(Arena_Fin {
                    f: Some(|mut q: *mut ::libc::c_void| unsafe {
                        <Noisy as Destructible>::destroy(LvalueRef::bind(
                            &raw mut (*(q as *mut Noisy)),
                        ));
                    }),
                    p: (p as *mut ::libc::c_void),
                    next: (*this).fin_,
                });
                __p
            };
        }
        return p;
    }
    pub unsafe fn make_5_struct_std_array_int__60_(this: LvalueRef<Self>) -> *mut [i32; 60] {
        let this = (this.as_ptr() as *mut Arena);
        let mut p: *mut [i32; 60] = {
            let __p: *mut [i32; 60] = (Arena::raw_(
                LvalueRef::bind(this),
                ::std::mem::size_of::<[i32; 60]>(),
                ::std::mem::align_of::<[i32; 60]>(),
            ))
            .cast();
            (__p).write(std::array::from_fn::<_, 60, _>(|_| 0_i32));
            __p
        };
        {}
        return p;
    }
    pub unsafe fn make_5_double_double(this: LvalueRef<Self>, a: RvalueRef<f64>) -> *mut f64 {
        let this = (this.as_ptr() as *mut Arena);
        let a = (a.as_ptr() as *mut f64);
        let mut p: *mut f64 = {
            let __p: *mut f64 = (Arena::raw_(
                LvalueRef::bind(this),
                ::std::mem::size_of::<f64>(),
                ::std::mem::align_of::<f64>(),
            ))
            .cast();
            (__p).write((*a));
            __p
        };
        {}
        return p;
    }
}
impl Destructible for Arena {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Arena);
        'loop_: while !((*this).fin_).is_null() {
            'for_body: {
                ({
                    let _arg0: *mut ::libc::c_void = (*(*this).fin_).p;
                    ((*(*this).fin_).f).unwrap()(_arg0)
                });
            }
            (*this).fin_ = (*(*this).fin_).next;
        }
        'loop_: while !((*this).h_).is_null() {
            c_free(
                (({
                    let _object: *mut *mut Arena_Block = &mut (*this).h_;
                    let _value: *mut *mut Arena_Block = &mut (*(*this).h_).next;
                    exchange_1(LvalueRef::bind(_object), LvalueRef::bind(_value))
                }) as *mut ::libc::c_void),
            );
        }
    }
}
impl Default for Arena {
    fn default() -> Self {
        unsafe {
            Arena {
                h_: std::ptr::null_mut(),
                fin_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Noisy {
    pub id: i32,
    pub s: Vec<libc::c_char>,
}
impl Noisy {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut i: i32,
        s: ParameterObject<Vec<libc::c_char>>,
    ) {
        let s = (s.as_ptr() as *mut Vec<libc::c_char>);
        (&raw mut (*this).id).write(i);
        (&raw mut (*this).s).write(std::mem::replace((&mut (*s)), vec![0]));
    }
}
impl Destructible for Noisy {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Noisy);
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put(('~' as libc::c_char));
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put(((*this).id));
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&(*this).s)));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).s));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub union Pool_Noisy__Slot {
    pub v: ::std::mem::ManuallyDrop<Noisy>,
    pub next: *mut Pool_Noisy__Slot,
}
impl Pool_Noisy__Slot {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(Pool_Noisy__Slot {
            next: std::ptr::null_mut(),
        });
    }
}
impl Destructible for Pool_Noisy__Slot {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Pool_Noisy__Slot);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Pool_Noisy__Del {
    pub p: *mut Pool_Noisy_,
}
impl Pool_Noisy__Del {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut t: *mut Noisy) {
        let this = (this.as_ptr() as *const Pool_Noisy__Del);
        <Noisy as Destructible>::destroy(LvalueRef::bind(&raw mut (*t)));
        let mut s: *mut Pool_Noisy__Slot = (t as *mut Pool_Noisy__Slot);
        (*s).next = (*(*this).p).free_;
        (*(*this).p).free_ = s;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct Pool_Noisy_ {
    chunks_: CxxVector<
        std_unique_ptr_Pool_Noisy__Slotarrarr__std_default_delete_Pool_Noisy__Slotarrarr__,
    >,
    free_: *mut Pool_Noisy__Slot,
}
impl Pool_Noisy_ {
    pub unsafe fn chunks(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const Pool_Noisy_);
        return ((*this).chunks_).size();
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Pool_Noisy_>) {
        let _a0 = (_a0.as_ptr() as *mut Pool_Noisy_);
        Constructor::construct(
            (&raw mut (*this).chunks_),
            ((&mut (*_a0).chunks_).bind_rvalue(),),
        );
        (&raw mut (*this).free_).write((*_a0).free_);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct((&raw mut (*this).chunks_), ());
        (&raw mut (*this).free_).write(std::ptr::null_mut());
    }
    pub unsafe fn get_1_int_const_char__ref_arr2arr(
        this: LvalueRef<Self>,
        __return: *mut std_unique_ptr_Noisy__Pool_Noisy__Del_,
        a_0: RvalueRef<i32>,
        a_1: *const [libc::c_char; 2],
    ) {
        let this = (this.as_ptr() as *mut Pool_Noisy_);
        let a_0 = (a_0.as_ptr() as *mut i32);
        if !(!((*this).free_).is_null()) {
            {
                temporary!(__tmp_4: std_unique_ptr_Pool_Noisy__Slotarrarr__std_default_delete_Pool_Noisy__Slotarrarr__ = ZeroInitialization::zero_init());
                CxxVector::push_back(
                    (&mut (*this).chunks_).bind_lvalue(),
                    (temporary!(__tmp_4, make_unique_0(&raw mut __tmp_4, 4_usize,))).bind_rvalue(),
                )
            };
            {
                let mut i: i32 = 0;
                'loop_: while ((i) < (4)) {
                    'for_body: {
                        let s : *mut Pool_Noisy__Slot = & mut ( * ((std_unique_ptr_Pool_Noisy__Slotarrarr__std_default_delete_Pool_Noisy__Slotarrarr__ :: operator_index ( LvalueRef::bind(&raw const (*(( * this ) . chunks_ ).back()) ) , ( i as usize ) , ) ).as_ptr() as *mut Pool_Noisy__Slot ) ) ;
                        (*s).next = (*this).free_;
                        (*this).free_ = (s);
                    }
                    i.prefix_inc();
                }
            }
        }
        let mut s: *mut Pool_Noisy__Slot = (*this).free_;
        (*this).free_ = (*s).next;
        {
            temporary!(__tmp_7: Pool_Noisy__Del = ZeroInitialization::zero_init());
            std_unique_ptr_Noisy__Pool_Noisy__Del_::constructor_5_1(
                __return,
                {
                    let __p: *mut Noisy = ((&mut (*(&raw const (*s).v).cast_mut().cast::<Noisy>())
                        as *mut Noisy)
                        as *mut ::libc::c_void)
                        .cast();
                    {
                        temporary!(__tmp_5: Vec<libc::c_char> = ZeroInitialization::zero_init());
                        Noisy::constructor_1(
                            __p,
                            (*a_0),
                            ParameterObject::bind(temporary!(
                                __tmp_5 = {
                                    let mut __tmp_6 = { (*a_1).as_ptr() };
                                    std::slice::from_raw_parts(
                                        (__tmp_6),
                                        (0..).take_while(|&i| *(__tmp_6).add(i) != 0).count() + 1,
                                    )
                                    .to_vec()
                                }
                            )),
                        )
                    };
                    __p
                },
                RvalueRef::bind(temporary!(__tmp_7 = Pool_Noisy__Del { p: this })),
            )
        };
        return;
    }
}
impl Any {
    pub unsafe fn constructor_2_1(this: *mut Self, v: RvalueRef<i32>) {
        let v = (v.as_ptr() as *mut i32);
        (&raw mut (*this).buf_).write([Default::default(); 32]);
        (&raw mut (*this).p_).write(std::ptr::null_mut());
        {
            (*this).p_ = (base_ptr!(
                {
                    let __p: *mut Any_Model_int_ =
                        ((*this).buf_.as_mut_ptr() as *mut ::libc::c_void).cast();
                    Any_Model_int_::constructor_1(__p, (*v));
                    __p
                },
                __base
            ) as *mut Any_Base);
        }
    }
}
impl Any {
    pub unsafe fn constructor_2_2(this: *mut Self, v: RvalueRef<Vec<libc::c_char>>) {
        let v = (v.as_ptr() as *mut Vec<libc::c_char>);
        (&raw mut (*this).buf_).write([Default::default(); 32]);
        (&raw mut (*this).p_).write(std::ptr::null_mut());
        {
            (*this).p_ = (base_ptr!(
                {
                    let __p: *mut Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___  = Box::leak(Box::new(<Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::zero_init()));
                    {
                        temporary!(__tmp_8: Vec<libc::c_char> = ZeroInitialization::zero_init());
                        Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1(__p, ParameterObject::bind(temporary!(__tmp_8 = std::mem::replace((&mut ( * v ) ), vec![0]) )) )
                    };
                    __p
                },
                __base
            ) as *mut Any_Base);
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
struct Any_Base {
    pub __vptr: VPtr<Any_Base_VTable>,
}
pub struct Any_Base_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Any_Base, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Any_Base),
    pub __destroy: unsafe fn(*mut Any_Base),
    pub clone: unsafe fn(LvalueRef<Const<Any_Base>>, *mut ::libc::c_void) -> *mut Any_Base,
    pub type_: unsafe fn(LvalueRef<Const<Any_Base>>) -> LvalueRef<Const<std_type_info>>,
}
impl Any_Base {
    const __VTABLE_0: Any_Base_VTable = Any_Base_VTable {
        __type: TypeInfo::of::<Any_Base>(c"N3Any4BaseE"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Any_Base>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        clone: |__this, __a0| pure_virtual_call(),
        type_: |__this| pure_virtual_call(),
    };
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<Any_Base>>,
        __a0: *mut ::libc::c_void,
    ) -> *mut Any_Base {
        let __f = (*(this.as_ptr() as *const Any_Base)).__vptr.get().clone;
        __f(this, __a0)
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<Any_Base>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = (*(this.as_ptr() as *const Any_Base)).__vptr.get().type_;
        __f(this)
    }
}
impl Polymorphic for Any_Base {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Any_Base) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut Any_Base);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Any_Base {
    unsafe fn delete_virtual(__p: *mut Any_Base) {
        let __p = (__p as *mut Any_Base);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Any_Base {
    unsafe fn destroy_virtual(this: LvalueRef<Any_Base>) {
        let __p = (this.as_ptr() as *mut Any_Base);
        let __p = (__p as *mut Any_Base);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Any_Base {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Any_Base>>) {
        let _a0 = (_a0.as_ptr() as *const Any_Base);
        (&raw mut (*this).__vptr).write(VPtr::new(&Any_Base::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Any_Base::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct Any_Model_int_ {
    pub __base: Any_Base,
    pub v: i32,
}
impl Any_Model_int_ {
    const __VTABLE_0: Any_Base_VTable = Any_Base_VTable {
        __type: TypeInfo::of::<Any_Model_int_>(c"N3Any5ModelIiEE"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, Any_Model_int_, __base) as *mut Any_Model_int_);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Any_Model_int_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Any_Base>() {
                return (base_ptr!(__p, __base) as *mut Any_Base).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, Any_Model_int_, __base) as *mut Any_Model_int_);
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, Any_Model_int_, __base) as *mut Any_Model_int_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        clone: |__this, __a0| unsafe {
            Any_Model_int_::clone(
                LvalueRef::bind(
                    (derived_ptr!((__this.as_ptr() as *const Any_Base), Any_Model_int_, __base)
                        as *const Any_Model_int_),
                ),
                __a0,
            )
        },
        type_: |__this| unsafe {
            Any_Model_int_::type_(LvalueRef::bind(
                (derived_ptr!((__this.as_ptr() as *const Any_Base), Any_Model_int_, __base)
                    as *const Any_Model_int_),
            ))
        },
    };
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<Any_Model_int_>>,
        __a0: *mut ::libc::c_void,
    ) -> *mut Any_Base {
        Any_Base::clone_virtual(
            LvalueRef::bind(
                (base_ptr!((this.as_ptr() as *const Any_Model_int_), __base) as *const Any_Base),
            ),
            __a0,
        )
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<Any_Model_int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        Any_Base::type__virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const Any_Model_int_), __base) as *const Any_Base),
        ))
    }
}
impl Upcast<Any_Base> for Any_Model_int_ {
    unsafe fn upcast(__p: *mut Any_Model_int_) -> *mut Any_Base {
        (base_ptr!(__p, __base) as *mut Any_Base)
    }
}
impl Downcast<Any_Model_int_> for Any_Base {
    unsafe fn downcast(__p: *mut Any_Base) -> *mut Any_Model_int_ {
        (derived_ptr!(__p, Any_Model_int_, __base) as *mut Any_Model_int_)
    }
}
impl Polymorphic for Any_Model_int_ {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Any_Model_int_) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut Any_Base);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Any_Model_int_ {
    unsafe fn delete_virtual(__p: *mut Any_Model_int_) {
        let __p = (base_ptr!(__p, __base) as *mut Any_Base);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Any_Model_int_ {
    unsafe fn destroy_virtual(this: LvalueRef<Any_Model_int_>) {
        let __p = (this.as_ptr() as *mut Any_Model_int_);
        let __p = (base_ptr!(__p, __base) as *mut Any_Base);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Any_Model_int_ {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        Any_Base::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Any_Model_int_::__VTABLE_0));
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn clone(this: LvalueRef<Const<Self>>, mut b: *mut ::libc::c_void) -> *mut Any_Base {
        let this = (this.as_ptr() as *const Any_Model_int_);
        return (base_ptr!(
            if ((::std::mem::size_of::<Any_Model_int_>()) <= (32_usize)) {
                {
                    let __p: *mut Any_Model_int_ = (b).cast();
                    Any_Model_int_::constructor_1(__p, (*this).v);
                    __p
                }
            } else {
                {
                    let __p: *mut Any_Model_int_ =
                        Box::leak(Box::new(<Any_Model_int_>::zero_init()));
                    Any_Model_int_::constructor_1(__p, (*this).v);
                    __p
                }
            },
            __base
        ) as *mut Any_Base);
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = (this.as_ptr() as *const Any_Model_int_);
        return LvalueRef::bind(((type_info_of_2(c"i".as_ptr())).as_ptr() as *const std_type_info));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<Any_Model_int_>>) {
        let _a0 = (_a0.as_ptr() as *const Any_Model_int_);
        Any_Base::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Any_Model_int_::__VTABLE_0));
        (&raw mut (*this).v).write((*_a0).v);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Any_Model_int_>) {
        let _a0 = (_a0.as_ptr() as *mut Any_Model_int_);
        Any_Base::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Any_Model_int_::__VTABLE_0));
        (&raw mut (*this).v).write((*_a0).v);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub __base: Any_Base,
    pub v: Vec<libc::c_char>,
}
impl Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    const __VTABLE_0: Any_Base_VTable = Any_Base_VTable {
        __type: TypeInfo::of::<
            Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >(c"N3Any5ModelINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEEE"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<
                    Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___,
                >()
            {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Any_Base>() {
                return (base_ptr!(__p, __base) as *mut Any_Base).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        clone: |__this, __a0| unsafe {
            Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___::clone(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const Any_Base ), Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *const Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___ )), __a0,)
        },
        type_: |__this| unsafe {
            Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___::type_(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const Any_Base ), Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *const Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___ )), )
        },
    };
    pub unsafe fn clone_virtual(
        this: LvalueRef<
            Const<Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
        >,
        __a0: *mut ::libc::c_void,
    ) -> *mut Any_Base {
        Any_Base::clone_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___ ), __base) as *const Any_Base )), __a0,)
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<
            Const<Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        Any_Base::type__virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___ ), __base) as *const Any_Base )), )
    }
}
impl Upcast<Any_Base>
    for Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn upcast(
        __p: *mut Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    ) -> *mut Any_Base {
        (base_ptr!(__p, __base) as *mut Any_Base)
    }
}
impl Downcast<Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___>
    for Any_Base
{
    unsafe fn downcast(
        __p: *mut Any_Base,
    ) -> *mut Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
        (derived_ptr!(
            __p,
            Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___,
            __base
        )
            as *mut Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___)
    }
}
impl Polymorphic for Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut Any_Base);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    unsafe fn delete_virtual(
        __p: *mut Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    ) {
        let __p = (base_ptr!(__p, __base) as *mut Any_Base);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    unsafe fn destroy_virtual(
        this: LvalueRef<
            Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let __p = (this.as_ptr()
            as *mut Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___);
        let __p = (base_ptr!(__p, __base) as *mut Any_Base);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_1(this: *mut Self, v: ParameterObject<Vec<libc::c_char>>) {
        let v = (v.as_ptr() as *mut Vec<libc::c_char>);
        Any_Base::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0));
        (&raw mut (*this).v).write(std::mem::replace((&mut (*v)), vec![0]));
    }
    pub unsafe fn clone(this: LvalueRef<Const<Self>>, mut b: *mut ::libc::c_void) -> *mut Any_Base {
        let this = (this.as_ptr() as *const Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        return (base_ptr!(
            if ((::std::mem::size_of::<
                Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___,
            >()) <= (32_usize))
            {
                {
                    let __p: *mut Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___  = (b ).cast();
                    {
                        temporary!(__tmp_9: Vec<libc::c_char> = ZeroInitialization::zero_init());
                        Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1(__p, ParameterObject::bind(temporary!(__tmp_9 = (( * this ) . v ).clone() )) )
                    };
                    __p
                }
            } else {
                {
                    let __p: *mut Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___  = Box::leak(Box::new(<Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::zero_init()));
                    {
                        temporary!(__tmp_10: Vec<libc::c_char> = ZeroInitialization::zero_init());
                        Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1(__p, ParameterObject::bind(temporary!(__tmp_10 = (( * this ) . v ).clone() )) )
                    };
                    __p
                }
            },
            __base
        ) as *mut Any_Base);
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = (this.as_ptr() as *const Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        return LvalueRef::bind(
            ((type_info_of_2(c"NSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE".as_ptr()))
                .as_ptr() as *const std_type_info),
        );
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *const Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        Any_Base::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0));
        (&raw mut (*this).v).write(((*_a0).v).clone());
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<
            Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___);
        Any_Base::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0));
        (&raw mut (*this).v).write(std::mem::replace((&mut (*_a0).v), vec![0]));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, MoveAssignable)]
pub struct Any {
    buf_: [u8; 32],
    p_: *mut Any_Base,
}
impl Any {
    unsafe fn local(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const Any);
        return (((*this).p_ as *const u8) == ((*this).buf_.as_ptr()));
    }
    unsafe fn reset(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Any);
        if !(!((*this).p_).is_null()) {
            return;
        }
        if Any::local(LvalueRef::bind((this).cast_const())) {
        } else {
            {
                let __p = (*this).p_;
                if !__p.is_null() {
                    let __p = (__p as *mut Any_Base);
                    let __f = (*__p).__vptr.get().__delete;
                    __f(__p);
                }
            };
        }
        (*this).p_ = std::ptr::null_mut();
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, o: LvalueRef<Const<Any>>) {
        let o = (o.as_ptr() as *const Any);
        (&raw mut (*this).buf_).write([Default::default(); 32]);
        (&raw mut (*this).p_).write(if !((*o).p_).is_null() {
            Any_Base::clone_virtual(
                LvalueRef::bind(&raw const (*((*o).p_).cast_const())),
                ((*this).buf_.as_mut_ptr() as *mut ::libc::c_void),
            )
        } else {
            std::ptr::null_mut()
        });
    }
    pub unsafe fn get_8_class_std_basic_string_char_(
        this: LvalueRef<Self>,
    ) -> *mut Vec<libc::c_char> {
        let this = (this.as_ptr() as *mut Any);
        return if (!((*this).p_).is_null())
            && (std_type_info::operator_eq(
                LvalueRef::bind(
                    &raw const (*((Any_Base::type__virtual(LvalueRef::bind(
                        &raw const (*((*this).p_).cast_const()),
                    )))
                    .as_ptr() as *const std_type_info)),
                ),
                LvalueRef::bind(
                    ((type_info_of_2(
                        c"NSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE".as_ptr(),
                    ))
                    .as_ptr() as *const std_type_info),
                ),
            )) {
            ( & mut ( * (derived_ptr!(( * this ) . p_ , Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) . v as *mut Vec<libc::c_char> )
        } else {
            std::ptr::null_mut()
        };
    }
    pub unsafe fn get_8_int(this: LvalueRef<Self>) -> *mut i32 {
        let this = (this.as_ptr() as *mut Any);
        return if (!((*this).p_).is_null())
            && (std_type_info::operator_eq(
                LvalueRef::bind(
                    &raw const (*((Any_Base::type__virtual(LvalueRef::bind(
                        &raw const (*((*this).p_).cast_const()),
                    )))
                    .as_ptr() as *const std_type_info)),
                ),
                LvalueRef::bind(((type_info_of_2(c"i".as_ptr())).as_ptr() as *const std_type_info)),
            )) {
            (&mut (*(derived_ptr!((*this).p_, Any_Model_int_, __base) as *mut Any_Model_int_)).v
                as *mut i32)
        } else {
            std::ptr::null_mut()
        };
    }
}
impl CopyAssignable for Any {
    unsafe fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<Any>>) -> LvalueRef<Any> {
        let this = (this.as_ptr() as *mut Any);
        let o = (o.as_ptr() as *const Any);
        if (((this).cast_const()) != (o)) {
            Any::reset(LvalueRef::bind(this));
            (*this).p_ = if !((*o).p_).is_null() {
                Any_Base::clone_virtual(
                    LvalueRef::bind(&raw const (*((*o).p_).cast_const())),
                    ((*this).buf_.as_mut_ptr() as *mut ::libc::c_void),
                )
            } else {
                std::ptr::null_mut()
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for Any {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Any);
        Any::reset(LvalueRef::bind(this));
    }
}
impl Default for Any {
    fn default() -> Self {
        unsafe {
            Any {
                buf_: [Default::default(); 32],
                p_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Trivial)]
struct Shared_Noisy___lambda_at_program_allocators_cpp_220_16___C {
    pub n: i32,
    pub d: FnPtr<fn(*mut Noisy)>,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct Shared_Noisy___lambda_at_program_allocators_cpp_220_16__ {
    p_: *mut Noisy,
    c_: *mut Shared_Noisy___lambda_at_program_allocators_cpp_220_16___C,
}
impl Shared_Noisy___lambda_at_program_allocators_cpp_220_16__ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut Noisy, mut d: FnPtr<fn(*mut Noisy)>) {
        (&raw mut (*this).p_).write(p);
        (&raw mut (*this).c_).write(
            (Box::leak(Box::new(
                Shared_Noisy___lambda_at_program_allocators_cpp_220_16___C {
                    n: 1,
                    d: d.copy_from(),
                },
            )) as *mut Shared_Noisy___lambda_at_program_allocators_cpp_220_16___C),
        );
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        o: LvalueRef<Const<Shared_Noisy___lambda_at_program_allocators_cpp_220_16__>>,
    ) {
        let o = (o.as_ptr() as *const Shared_Noisy___lambda_at_program_allocators_cpp_220_16__);
        (&raw mut (*this).p_).write((*o).p_);
        (&raw mut (*this).c_).write((*o).c_);
        (*(*this).c_).n.prefix_inc();
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        o: RvalueRef<Shared_Noisy___lambda_at_program_allocators_cpp_220_16__>,
    ) {
        let o = (o.as_ptr() as *mut Shared_Noisy___lambda_at_program_allocators_cpp_220_16__);
        (&raw mut (*this).p_).write(std::ptr::null_mut());
        (&raw mut (*this).c_).write(std::ptr::null_mut());
        swap(
            (&mut (*this).p_).bind_lvalue(),
            (&mut (*o).p_).bind_lvalue(),
        );
        swap(
            (&mut (*this).c_).bind_lvalue(),
            (&mut (*o).c_).bind_lvalue(),
        );
    }
    pub unsafe fn copy_assign(
        this: LvalueRef<Self>,
        o: ParameterObject<Shared_Noisy___lambda_at_program_allocators_cpp_220_16__>,
    ) -> LvalueRef<Shared_Noisy___lambda_at_program_allocators_cpp_220_16__> {
        let o = (o.as_ptr() as *mut Shared_Noisy___lambda_at_program_allocators_cpp_220_16__);
        let this = (this.as_ptr() as *mut Shared_Noisy___lambda_at_program_allocators_cpp_220_16__);
        swap(
            (&mut (*this).p_).bind_lvalue(),
            (&mut (*o).p_).bind_lvalue(),
        );
        swap(
            (&mut (*this).c_).bind_lvalue(),
            (&mut (*o).c_).bind_lvalue(),
        );
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Noisy {
        let this =
            (this.as_ptr() as *const Shared_Noisy___lambda_at_program_allocators_cpp_220_16__);
        return (*this).p_;
    }
    pub unsafe fn count(this: LvalueRef<Const<Self>>) -> i32 {
        let this =
            (this.as_ptr() as *const Shared_Noisy___lambda_at_program_allocators_cpp_220_16__);
        return (*(*this).c_).n;
    }
}
impl Destructible for Shared_Noisy___lambda_at_program_allocators_cpp_220_16__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Shared_Noisy___lambda_at_program_allocators_cpp_220_16__);
        if (!((*this).c_).is_null()) && ((*(*(*this).c_).n.prefix_dec()) == (0)) {
            ({
                let _n: *mut Noisy = (*this).p_;
                (*(*this).c_).d.call(_n)
            });
            {
                let __p = (*this).c_;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
        }
    }
}
impl CopyAssignable for Shared_Noisy___lambda_at_program_allocators_cpp_220_16__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        object!(
            __o,
            Shared_Noisy___lambda_at_program_allocators_cpp_220_16__::constructor_2(
                LvalueRef::bind(
                    (src.as_ptr()
                        as *const Shared_Noisy___lambda_at_program_allocators_cpp_220_16__)
                )
            )
        );
        Shared_Noisy___lambda_at_program_allocators_cpp_220_16__::copy_assign(
            this,
            ParameterObject::bind(&raw mut __o),
        );
        this
    }
}
impl MoveAssignable for Shared_Noisy___lambda_at_program_allocators_cpp_220_16__ {
    unsafe fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        object!(
            __o,
            Shared_Noisy___lambda_at_program_allocators_cpp_220_16__::constructor_3(
                RvalueRef::bind(
                    (src.as_ptr() as *mut Shared_Noisy___lambda_at_program_allocators_cpp_220_16__)
                )
            )
        );
        Shared_Noisy___lambda_at_program_allocators_cpp_220_16__::copy_assign(
            this,
            ParameterObject::bind(&raw mut __o),
        );
        this
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        let mut a: Arena = <Arena>::default();
        let _dtor_a = DestroyGuard::new(&raw mut a);
        let mut n: *mut Noisy = {
            temporary!(__tmp_11: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_11 = 1);
                Arena::make_5_struct_Noisy_int_const_char__ref_arr4arr(
                    LvalueRef::bind(&raw mut a),
                    RvalueRef::bind(&mut __tmp_11),
                    &std::mem::transmute(*b"one\0"),
                )
            })
        };
        let mut arr: *mut [i32; 60] =
            Arena::make_5_struct_std_array_int__60_(LvalueRef::bind(&raw mut a));
        (&mut (*arr))[(59_usize)] = 5;
        {
            temporary!(__tmp_12: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_12 = 2);
                Arena::make_5_struct_Noisy_int_const_char__ref_arr4arr(
                    LvalueRef::bind(&raw mut a),
                    RvalueRef::bind(&mut __tmp_12),
                    &std::mem::transmute(*b"two\0"),
                )
            })
        };
        let mut d: *mut f64 = {
            temporary!(__tmp_13: f64 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_13 = 2.5_f64);
                Arena::make_5_double_double(
                    LvalueRef::bind(&raw mut a),
                    RvalueRef::bind(&mut __tmp_13),
                )
            })
        };
        {
            {
                {
                    match (({
                        (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&(*n).s)));
                        &raw mut (*libcc2rs::cout_unsafe())
                    } as *mut Stream),)
                    {
                        (__tmp_14,) => {
                            (*__tmp_14).put(((&mut (*arr))[(59_usize)]));
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put((*d));
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(
                        (((d as usize) as u64)
                            .wrapping_rem((::std::mem::align_of::<f64>() as u64))),
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        };
    }
    {
        (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
    };
    {
        object!(p, Pool_Noisy_::constructor_1());
        object!(x, (std_unique_ptr_Noisy__Pool_Noisy__Del_), |x| {
            temporary!(__tmp_15: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_15 = 3);
                Pool_Noisy_::get_1_int_const_char__ref_arr2arr(
                    LvalueRef::bind(&raw mut p),
                    x,
                    RvalueRef::bind(&mut __tmp_15),
                    &std::mem::transmute(*b"x\0"),
                )
            })
        });
        {
            object!(y, (std_unique_ptr_Noisy__Pool_Noisy__Del_), |y| {
                temporary!(__tmp_16: i32 = ZeroInitialization::zero_init());
                ({
                    temporary!(__tmp_16 = 4);
                    Pool_Noisy_::get_1_int_const_char__ref_arr2arr(
                        LvalueRef::bind(&raw mut p),
                        y,
                        RvalueRef::bind(&mut __tmp_16),
                        &std::mem::transmute(*b"y\0"),
                    )
                })
            });
        }
        object!(z, (std_unique_ptr_Noisy__Pool_Noisy__Del_), |z| {
            temporary!(__tmp_17: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_17 = 5);
                Pool_Noisy_::get_1_int_const_char__ref_arr2arr(
                    LvalueRef::bind(&raw mut p),
                    z,
                    RvalueRef::bind(&mut __tmp_17),
                    &std::mem::transmute(*b"z\0"),
                )
            })
        });
        {
            match ((match (({
                let mut __tmp_20 = { (Pool_Noisy_::chunks(LvalueRef::bind(&raw const p)) as u64) };
                {
                    (*libcc2rs::cout_unsafe()).put((__tmp_20));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_19,) => {
                    (*__tmp_19).put_str(&string_bytes(
                        (&(*std_unique_ptr_Noisy__Pool_Noisy__Del_::operator_arrow(
                            LvalueRef::bind(&raw const x),
                        ))
                        .s),
                    ));
                    &raw mut (*__tmp_19)
                }
            } as *mut Stream),)
            {
                (__tmp_18,) => {
                    (*__tmp_18).put_str(&string_bytes(
                        (&(*std_unique_ptr_Noisy__Pool_Noisy__Del_::operator_arrow(
                            LvalueRef::bind(&raw const z),
                        ))
                        .s),
                    ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        };
    }
    {
        (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
    };
    object!(a, (Any), |a| {
        temporary!(__tmp_21: i32 = ZeroInitialization::zero_init());
        Any::constructor_2_1(a, RvalueRef::bind(temporary!(__tmp_21 = 5)))
    });
    object!(b, (Any), |b| {
        temporary!(__tmp_22: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Any::constructor_2_2(
            b,
            RvalueRef::bind(temporary!(
                __tmp_22 = std::slice::from_raw_parts(
                    (c"a long string that is on the heap for sure".as_ptr()),
                    (0..)
                        .take_while(
                            |&i| *(c"a long string that is on the heap for sure".as_ptr()).add(i)
                                != 0
                        )
                        .count()
                        + 1
                )
                .to_vec()
            )),
        )
    });
    object!(c, Any::constructor_3(LvalueRef::bind(&b)));
    match (
        (Any::get_8_class_std_basic_string_char_(LvalueRef::bind(&raw mut c))
            as *mut Vec<libc::c_char>),
    ) {
        (__tmp_23,) => {
            let __s = ::std::slice::from_raw_parts((c"!".as_ptr()), libc::strlen((c"!".as_ptr())))
                .to_vec();
            (*__tmp_23).append_chars(&__s);
        }
    };
    assign!(a = c);
    {
        match ((match (({
            let mut __tmp_26 = {
                (((*(Any::get_8_class_std_basic_string_char_(LvalueRef::bind(&raw mut a)))
                    .cast_const())
                .len()
                    - 1) as u64)
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_26));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_25,) => {
                (*__tmp_25).put(((Any::get_8_int(LvalueRef::bind(&raw mut b))).is_null()));
                &raw mut (*__tmp_25)
            }
        } as *mut Stream),)
        {
            (__tmp_24,) => {
                (*__tmp_24).put(
                    (*match ({
                        Any::get_8_class_std_basic_string_char_(LvalueRef::bind(&raw mut b))
                    },)
                    {
                        (mut __tmp_27,) => {
                            let __n = (*__tmp_27).len() - 2;
                            &mut (&mut (*__tmp_27))[__n]
                        }
                    }),
                );
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    {
        let mut del: FnPtr<fn(*mut Noisy)> =
            FnPtr::<fn(*mut Noisy)>::new(|mut n: *mut Noisy| unsafe {
                {
                    (*libcc2rs::cout_unsafe()).put_str(
                        ::std::ffi::CStr::from_ptr((c"del".as_ptr()) as *const libc::c_char)
                            .to_bytes(),
                    );
                };
                {
                    let __p = n;
                    if !__p.is_null() {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
            });
        object!(
            s,
            Shared_Noisy___lambda_at_program_allocators_cpp_220_16__::constructor_1(
                {
                    let __p: *mut Noisy = Box::leak(Box::new(<Noisy>::zero_init()));
                    {
                        temporary!(__tmp_28: Vec<libc::c_char> = ZeroInitialization::zero_init());
                        Noisy::constructor_1(
                            __p,
                            6,
                            ParameterObject::bind(temporary!(
                                __tmp_28 = std::slice::from_raw_parts(
                                    (c"s".as_ptr()),
                                    (0..).take_while(|&i| *(c"s".as_ptr()).add(i) != 0).count() + 1
                                )
                                .to_vec()
                            )),
                        )
                    };
                    __p
                },
                del.copy_from()
            )
        );
        object!(
            t,
            Shared_Noisy___lambda_at_program_allocators_cpp_220_16__::constructor_2(
                LvalueRef::bind(&s)
            )
        );
        object!(
            u,
            Shared_Noisy___lambda_at_program_allocators_cpp_220_16__::constructor_3(
                RvalueRef::bind(&mut s)
            )
        );
        {
            temporary!(__tmp_29: Shared_Noisy___lambda_at_program_allocators_cpp_220_16__ = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_29,
                    Shared_Noisy___lambda_at_program_allocators_cpp_220_16__::constructor_2(
                        &raw mut __tmp_29,
                        LvalueRef::bind(&u)
                    )
                );
                Shared_Noisy___lambda_at_program_allocators_cpp_220_16__::copy_assign(
                    LvalueRef::bind(&raw mut t),
                    ParameterObject::bind(&mut __tmp_29),
                )
            })
        };
        {
            match (({
                let mut __tmp_31 = {
                    Shared_Noisy___lambda_at_program_allocators_cpp_220_16__::count(
                        LvalueRef::bind(&raw const t),
                    )
                };
                {
                    (*libcc2rs::cout_unsafe()).put((__tmp_31));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_30,) => {
                    (( * __tmp_30 ) ).put((( * Shared_Noisy___lambda_at_program_allocators_cpp_220_16__ :: operator_arrow ( LvalueRef::bind(&raw const u ) , ) ) . id ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        };
    }
    {
        (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
    };
    let mut raw_: [u8; 16] = [Default::default(); 16];
    let mut v: u32 = 16909060_u32;
    {
        let mut __tmp_32 = { (raw_.as_mut_ptr().offset((1) as isize) as *mut ::libc::c_void) };
        let mut __tmp_33 = { ((&mut v as *mut u32) as *const ::libc::c_void) };
        if (4_usize) != 0 {
            ::std::ptr::copy_nonoverlapping((__tmp_33), (__tmp_32), (4_usize))
        }
        (__tmp_32)
    };
    let mut h: u16 = 0_u16;
    {
        let mut __tmp_34 = { ((&mut h as *mut u16) as *mut ::libc::c_void) };
        let mut __tmp_35 = { (raw_.as_mut_ptr().offset((1) as isize) as *const ::libc::c_void) };
        if (2_usize) != 0 {
            ::std::ptr::copy_nonoverlapping((__tmp_35), (__tmp_34), (2_usize))
        }
        (__tmp_34)
    };
    {
        match (({
            {
                (*libcc2rs::cout_unsafe()).with_flags(Stream::HEX, Stream::BASEFIELD);
            };
            {
                (*libcc2rs::cout_unsafe()).put((h));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_36,) => {
                (*__tmp_36).put((to_integer_3((raw_[(4) as usize]) | (240_u8))));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    0
}
pub unsafe fn to_integer_3(mut b: u8) -> i32 {
    return (b as i32);
}
pub unsafe fn exchange_1(
    object: LvalueRef<*mut Arena_Block>,
    value: LvalueRef<*mut Arena_Block>,
) -> *mut Arena_Block {
    let object = (object.as_ptr() as *mut *mut Arena_Block);
    let value = (value.as_ptr() as *mut *mut Arena_Block);
    let mut old: *mut Arena_Block = (*object);
    (*object) = (*value);
    return old;
}
pub unsafe fn type_info_of_2(mut name: *const libc::c_char) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: *mut Node_4 = (*libcc2rs::LazyStatic::get(&raw mut first_5));
        'loop_: while !((node).is_null()) {
            'for_body: {
                if ((libc::strcmp(
                    (std_type_info::name(LvalueRef::bind(&raw const (*node).info))),
                    (name),
                )) == (0))
                {
                    return LvalueRef::bind(&(*node).info);
                }
            }
            node = (*node).next;
        }
    }
    (*libcc2rs::LazyStatic::get(&raw mut first_5)) = {
        let __p: *mut Node_4 = Box::leak(Box::new(<Node_4>::zero_init()));
        {
            std_type_info::constructor_1(&raw mut (*__p).info, name);
            (&raw mut (*__p).next).write((*libcc2rs::LazyStatic::get(&raw mut first_5)));
        };
        __p
    };
    return LvalueRef::bind(&(*(*libcc2rs::LazyStatic::get(&raw mut first_5))).info);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Node_4 {
    pub info: std_type_info,
    pub next: *mut Node_4,
}
static mut first_5: libcc2rs::LazyStatic<*mut Node_4> =
    libcc2rs::LazyStatic::new(|| unsafe { std::ptr::null_mut() });
impl Constructor<(RvalueRef<Self>,)>
    for std_unique_ptr_Pool_Noisy__Slotarrarr__std_default_delete_Pool_Noisy__Slotarrarr__
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        std_unique_ptr_Pool_Noisy__Slotarrarr__std_default_delete_Pool_Noisy__Slotarrarr__::constructor_6(__return, RvalueRef::bind(args )) ;
    }
}
impl MoveAssignable for std_unique_ptr_Noisy__Pool_Noisy__Del_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_Noisy__Pool_Noisy__Del_::move_assign is never defined")
    }
}
impl MoveAssignable
    for std_unique_ptr_Pool_Noisy__Slotarrarr__std_default_delete_Pool_Noisy__Slotarrarr__
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_Pool_Noisy__Slotarrarr__std_default_delete_Pool_Noisy__Slotarrarr__::move_assign is never defined"
        )
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
