#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn __cpp2rust_invoke_memobj_ref_0(
    f: LvalueRef<Const<DataMemberPointer>>,
    object: LvalueRef<Person>,
) -> LvalueRef<i32> {
    let f = f.as_ptr() as *const DataMemberPointer;
    let object = object.as_ptr() as *mut Person;
    return LvalueRef::bind(&mut (*(object).wrapping_byte_offset((*f).offset()).cast::<i32>()));
}
pub unsafe fn __invoke_1(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: LvalueRef<Const<Field_Person__std_basic_string_char__>>,
    args_2: LvalueRef<Const<Field_Person__int_>>,
    args_3: LvalueRef<Const<Field_Person__double_>>,
) {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    let args_1 = args_1.as_ptr() as *const Field_Person__std_basic_string_char__;
    let args_2 = args_2.as_ptr() as *const Field_Person__int_;
    let args_3 = args_3.as_ptr() as *const Field_Person__double_;
    {
        (*f).spec::<fn(
            LvalueRef<Const<Field_Person__std_basic_string_char__>>,
            LvalueRef<Const<Field_Person__int_>>,
            LvalueRef<Const<Field_Person__double_>>,
        )>(0)
            .call(
                LvalueRef::bind(args_1),
                LvalueRef::bind(args_2),
                LvalueRef::bind(args_3),
            );
        return;
    }
}
pub unsafe fn __invoke_2(
    f: LvalueRef<Const<DataMemberPointer>>,
    args: LvalueRef<Person>,
) -> LvalueRef<i32> {
    let f = f.as_ptr() as *const DataMemberPointer;
    let args = args.as_ptr() as *mut Person;
    {
        {
            {
                {
                    return LvalueRef::bind(
                        (__cpp2rust_invoke_memobj_ref_0(LvalueRef::bind(f), LvalueRef::bind(args)))
                            .as_ptr() as *mut i32,
                    );
                }
            }
        }
    }
    panic!("ub: non-void function does not return a value")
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
impl std_function_int__Person_ref__ {
    pub unsafe fn constructor_5_1(
        this: *mut Self,
        f: RvalueRef<std___cpp2rust_mem_fn_int_Person_ptr_>,
    ) {
        let f = f.as_ptr() as *mut std___cpp2rust_mem_fn_int_Person_ptr_;
        (&raw mut (*this).callable_).write(
            std_function_int__Person_ref__::make_17_class_std___cpp2rust_mem_fn_int_Person_ptr_(
                RvalueRef::bind(f),
            ),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_function_int__Person_ref__ {
    callable_: *mut std___cpp2rust_callable_base_int__Person_ref_,
}
impl std_function_int__Person_ref__ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, args: LvalueRef<Person>) -> i32 {
        let this = this.as_ptr() as *const std_function_int__Person_ref__;
        let args = args.as_ptr() as *mut Person;
        if ((*this).callable_).is_null() {
            std::process::abort();
        }
        return std___cpp2rust_callable_base_int__Person_ref_::call_virtual(
            LvalueRef::bind(&raw mut (*(*this).callable_)),
            LvalueRef::bind(args),
        );
    }
    unsafe fn make_17_class_std___cpp2rust_mem_fn_int_Person_ptr_(
        f: RvalueRef<std___cpp2rust_mem_fn_int_Person_ptr_>,
    ) -> *mut std___cpp2rust_callable_base_int__Person_ref_ {
        let f = f.as_ptr() as *mut std___cpp2rust_mem_fn_int_Person_ptr_;
        {}
        return base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_  = Box::leak(Box::new(<std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_ >::zero_init()));
                std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_::constructor_2(__p, RvalueRef::bind(f )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int__Person_ref_;
    }
}
impl Destructible for std_function_int__Person_ref__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_function_int__Person_ref__;
        {
            let __p = (*this).callable_;
            if !__p.is_null() {
                let __p = __p as *mut std___cpp2rust_callable_base_int__Person_ref_;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_callable_base_int__Person_ref_ {
    pub __vptr: VPtr<std___cpp2rust_callable_base_int__Person_ref__VTable>,
}
pub struct std___cpp2rust_callable_base_int__Person_ref__VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(
        *mut std___cpp2rust_callable_base_int__Person_ref_,
        ::std::any::TypeId,
    ) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_callable_base_int__Person_ref_),
    pub __destroy: unsafe fn(*mut std___cpp2rust_callable_base_int__Person_ref_),
    pub call: unsafe fn(
        LvalueRef<std___cpp2rust_callable_base_int__Person_ref_>,
        LvalueRef<Person>,
    ) -> i32,
    pub clone: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int__Person_ref_>>,
    ) -> *mut std___cpp2rust_callable_base_int__Person_ref_,
    pub type_: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int__Person_ref_>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_int__Person_ref_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__Person_ref__VTable =
        std___cpp2rust_callable_base_int__Person_ref__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_int__Person_ref_>(
                c"St24__cpp2rust_callable_baseIiJR6PersonEE",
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
        this: LvalueRef<std___cpp2rust_callable_base_int__Person_ref_>,
        __a0: LvalueRef<Person>,
    ) -> i32 {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_callable_base_int__Person_ref_))
            .__vptr
            .get()
            .call;
        __f(this, __a0)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int__Person_ref_>>,
    ) -> *mut std___cpp2rust_callable_base_int__Person_ref_ {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_int__Person_ref_))
            .__vptr
            .get()
            .clone;
        __f(this)
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int__Person_ref_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_int__Person_ref_))
            .__vptr
            .get()
            .type_;
        __f(this)
    }
}
impl std___cpp2rust_callable_base_int__Person_ref_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable_base_int__Person_ref_) {
        let __p = __p as *mut std___cpp2rust_callable_base_int__Person_ref_;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__Person_ref_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_int__Person_ref_>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_callable_base_int__Person_ref_;
        let __p = __p as *mut std___cpp2rust_callable_base_int__Person_ref_;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__Person_ref_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_int__Person_ref_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_callable_base_int__Person_ref_;
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__Person_ref_::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__Person_ref_::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_callable_base_int__Person_ref_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_callable_base_int__Person_ref_;
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__Person_ref_::__VTABLE_0,
        ));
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
pub struct std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_ {
    pub __base: std___cpp2rust_callable_base_int__Person_ref_,
    f_: std___cpp2rust_mem_fn_int_Person_ptr_,
}
impl std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__Person_ref__VTable =
        std___cpp2rust_callable_base_int__Person_ref__VTable {
            __type: TypeInfo::of::<
                std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_,
            >(
                c"St19__cpp2rust_callableISt17__cpp2rust_mem_fnIM6PersoniEiJRS1_EE"
            ),
            __cast: |__this, __type| unsafe {
                let __p =  derived_ptr!(__this, std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_, __base) as *mut std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_  ;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_>() { return __p.cast(); }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p =  derived_ptr!(__this, std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_, __base) as *mut std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_  ;
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p));
            },
            __destroy: |__this| unsafe {
                let __p =  derived_ptr!(__this, std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_, __base) as *mut std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_  ;
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this, __a0| unsafe {
                std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_::call(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___cpp2rust_callable_base_int__Person_ref_  , std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_, __base) as *mut std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_  ), __a0,)
            },
            clone: |__this| unsafe {
                std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_::clone(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___cpp2rust_callable_base_int__Person_ref_  , std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_, __base) as *const std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_  ), )
            },
            type_: |__this| unsafe {
                std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_::type_(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___cpp2rust_callable_base_int__Person_ref_  , std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_, __base) as *const std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_  ), )
            },
        };
    pub unsafe fn call_virtual(
        this: LvalueRef<
            std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_,
        >,
        __a0: LvalueRef<Person>,
    ) -> i32 {
        std___cpp2rust_callable_base_int__Person_ref_::call_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_  , __base) as *mut std___cpp2rust_callable_base_int__Person_ref_  ), __a0,)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_>,
        >,
    ) -> *mut std___cpp2rust_callable_base_int__Person_ref_ {
        std___cpp2rust_callable_base_int__Person_ref_::clone_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *const std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_  , __base) as *const std___cpp2rust_callable_base_int__Person_ref_  ), )
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_>,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int__Person_ref_::type__virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *const std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_  , __base) as *const std___cpp2rust_callable_base_int__Person_ref_  ), )
    }
}
impl std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_,
    ) {
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__Person_ref_;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_,
        >,
    ) {
        let __p = this.as_ptr()
            as *mut std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_;
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__Person_ref_;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        f: LvalueRef<Const<std___cpp2rust_mem_fn_int_Person_ptr_>>,
    ) {
        let f = f.as_ptr() as *const std___cpp2rust_mem_fn_int_Person_ptr_;
        std___cpp2rust_callable_base_int__Person_ref_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_::__VTABLE_0));
        (&raw mut (*this).f_).write(*f);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        f: RvalueRef<std___cpp2rust_mem_fn_int_Person_ptr_>,
    ) {
        let f = f.as_ptr() as *mut std___cpp2rust_mem_fn_int_Person_ptr_;
        std___cpp2rust_callable_base_int__Person_ref_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_::__VTABLE_0));
        (&raw mut (*this).f_).write(*f);
    }
    pub unsafe fn call(this: LvalueRef<Self>, args: LvalueRef<Person>) -> i32 {
        let this = this.as_ptr()
            as *mut std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_;
        let args = args.as_ptr() as *mut Person;
        {
            return *((std___cpp2rust_mem_fn_int_Person_ptr_::operator_call_2_struct_Person_ref(
                LvalueRef::bind(&raw const (*this).f_),
                LvalueRef::bind(args),
            ))
            .as_ptr() as *mut i32);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn clone(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std___cpp2rust_callable_base_int__Person_ref_ {
        let this =  this.as_ptr() as *const std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_  ;
        return base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_  = Box::leak(Box::new(<std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_ >::zero_init()));
                std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_::constructor_1(__p, LvalueRef::bind(& ( * this ) . f_ )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int__Person_ref_;
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this =  this.as_ptr() as *const std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_  ;
        return LvalueRef::bind(
            (type_info_of_3(c"St17__cpp2rust_mem_fnIM6PersoniE".as_ptr())).as_ptr()
                as *const std_type_info,
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_>,
        >,
    ) {
        let _a0 =  _a0.as_ptr() as *const std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_  ;
        std___cpp2rust_callable_base_int__Person_ref_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_);
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<
            std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_,
        >,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_;
        std___cpp2rust_callable_base_int__Person_ref_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable_std___cpp2rust_mem_fn_int_Person_ptr___int__Person_ref_::__VTABLE_0));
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
impl std___cpp2rust_tuple_elements_0__Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__ { pub unsafe fn constructor_2_1(this: *mut Self, mut tag: std___cpp2rust_elements_tag , first: RvalueRef<Field_Person__std_basic_string_char__ >, rest_2: RvalueRef<Field_Person__int_ >, rest_3: RvalueRef<Field_Person__double_ >, ) { let first =  first.as_ptr() as *mut Field_Person__std_basic_string_char__  ; let rest_2 =  rest_2.as_ptr() as *mut Field_Person__int_  ; let rest_3 =  rest_3.as_ptr() as *mut Field_Person__double_  ; std___cpp2rust_tuple_elements_1__Field_Person__int___Field_Person__double__::constructor_2_1(&raw mut (*this).__base, tag , RvalueRef::bind(rest_2 ), RvalueRef::bind(rest_3 )) ;
(&raw mut (*this).element).write(  * first   ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__
{
    pub __base: std___cpp2rust_tuple_elements_1__Field_Person__int___Field_Person__double__,
    pub element: Field_Person__std_basic_string_char__,
}
impl std___cpp2rust_tuple_elements_0__Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_tuple_elements_0__Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__ { fn default() -> Self { unsafe { std___cpp2rust_tuple_elements_0__Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__ { __base : <std___cpp2rust_tuple_elements_1__Field_Person__int___Field_Person__double__ >::default() , element : <Field_Person__std_basic_string_char__ >::default() , } } } }
impl std___cpp2rust_tuple_elements_1__Field_Person__int___Field_Person__double__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<Field_Person__int_>,
        rest: RvalueRef<Field_Person__double_>,
    ) {
        let first = first.as_ptr() as *mut Field_Person__int_;
        let rest = rest.as_ptr() as *mut Field_Person__double_;
        std___cpp2rust_tuple_elements_2__Field_Person__double__::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            RvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1__Field_Person__int___Field_Person__double__ {
    pub __base: std___cpp2rust_tuple_elements_2__Field_Person__double__,
    pub element: Field_Person__int_,
}
impl std___cpp2rust_tuple_elements_1__Field_Person__int___Field_Person__double__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_1__Field_Person__int___Field_Person__double__ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tuple_elements_1__Field_Person__int___Field_Person__double__ {
                __base: <std___cpp2rust_tuple_elements_2__Field_Person__double__>::default(),
                element: <Field_Person__int_>::default(),
            }
        }
    }
}
impl std___cpp2rust_tuple_elements_2__Field_Person__double__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<Field_Person__double_>,
    ) {
        let first = first.as_ptr() as *mut Field_Person__double_;
        _ = <std___cpp2rust_tuple_elements_3_>::default();
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_2__Field_Person__double__ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_3_>,
    pub element: Field_Person__double_,
}
impl std___cpp2rust_tuple_elements_2__Field_Person__double__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_2__Field_Person__double__ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tuple_elements_2__Field_Person__double__ {
                __base: EmptyBase::new(<std___cpp2rust_tuple_elements_3_>::default()),
                element: <Field_Person__double_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_3_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_3_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        _ = <Self as Default>::default();
    }
}
impl Default for std___cpp2rust_tuple_elements_3_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tuple_elements_3_ {
                __empty: EmptyObject::new(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_elements_tag {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_indices_0__1__2_ {
    __empty: EmptyObject,
}
pub unsafe fn __cpp2rust_element_4(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__ >>,
) -> LvalueRef<Const<Field_Person__std_basic_string_char__>> {
    let elements =  elements.as_ptr() as *const std___cpp2rust_tuple_elements_0__Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__  ;
    return LvalueRef::bind(&(*elements).element);
}
pub unsafe fn __cpp2rust_element_5(
    elements: LvalueRef<
        Const<std___cpp2rust_tuple_elements_1__Field_Person__int___Field_Person__double__>,
    >,
) -> LvalueRef<Const<Field_Person__int_>> {
    let elements = elements.as_ptr()
        as *const std___cpp2rust_tuple_elements_1__Field_Person__int___Field_Person__double__;
    return LvalueRef::bind(&(*elements).element);
}
pub unsafe fn __cpp2rust_element_6(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_2__Field_Person__double__>>,
) -> LvalueRef<Const<Field_Person__double_>> {
    let elements =
        elements.as_ptr() as *const std___cpp2rust_tuple_elements_2__Field_Person__double__;
    return LvalueRef::bind(&(*elements).element);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_convert_tag {
    __empty: EmptyObject,
}
impl std_tuple_Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__ {
    pub unsafe fn construct_1(this: *mut Self) {
        (&raw mut (*this).__elements).write(<std___cpp2rust_tuple_elements_0__Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__ >::default() );
    }
}
impl std_tuple_Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__ {
    pub unsafe fn constructor_3_2(
        this: *mut Self,
        values_0: RvalueRef<Field_Person__std_basic_string_char__>,
        values_1: RvalueRef<Field_Person__int_>,
        values_2: RvalueRef<Field_Person__double_>,
    ) {
        let values_0 = values_0.as_ptr() as *mut Field_Person__std_basic_string_char__;
        let values_1 = values_1.as_ptr() as *mut Field_Person__int_;
        let values_2 = values_2.as_ptr() as *mut Field_Person__double_;
        std___cpp2rust_tuple_elements_0__Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__::constructor_2_1(&raw mut (*this).__elements, <std___cpp2rust_elements_tag >::default() , RvalueRef::bind(values_0 ), RvalueRef::bind(values_1 ), RvalueRef::bind(values_2 )) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double___unusable
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__ { pub __elements : std___cpp2rust_tuple_elements_0__Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__ , }
pub unsafe fn get_7(
    t: LvalueRef<Const<std_tuple_Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__ >>,
) -> LvalueRef<Const<Field_Person__std_basic_string_char__>> {
    let t =  t.as_ptr() as *const std_tuple_Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__  ;
    return LvalueRef::bind(
        (__cpp2rust_element_4(LvalueRef::bind(&(*t).__elements))).as_ptr()
            as *const Field_Person__std_basic_string_char__,
    );
}
pub unsafe fn get_8(
    t: LvalueRef<Const<std_tuple_Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__ >>,
) -> LvalueRef<Const<Field_Person__int_>> {
    let t =  t.as_ptr() as *const std_tuple_Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__  ;
    return LvalueRef::bind(
        (__cpp2rust_element_5(LvalueRef::bind(&(*t).__elements.__base))).as_ptr()
            as *const Field_Person__int_,
    );
}
pub unsafe fn get_9(
    t: LvalueRef<Const<std_tuple_Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__ >>,
) -> LvalueRef<Const<Field_Person__double_>> {
    let t =  t.as_ptr() as *const std_tuple_Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__  ;
    return LvalueRef::bind(
        (__cpp2rust_element_6(LvalueRef::bind(&(*t).__elements.__base.__base))).as_ptr()
            as *const Field_Person__double_,
    );
}
pub unsafe fn __cpp2rust_apply_10(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<std_tuple_Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__ >>,
    mut _a2: std___cpp2rust_indices_0__1__2_,
) {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    let t =  t.as_ptr() as *const std_tuple_Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__  ;
    {
        let _args_1: *const Field_Person__std_basic_string_char__ =
            (get_7(LvalueRef::bind(t))).as_ptr() as *const Field_Person__std_basic_string_char__;
        let _args_2: *const Field_Person__int_ =
            (get_8(LvalueRef::bind(t))).as_ptr() as *const Field_Person__int_;
        let _args_3: *const Field_Person__double_ =
            (get_9(LvalueRef::bind(t))).as_ptr() as *const Field_Person__double_;
        __invoke_1(
            RvalueRef::bind(f),
            LvalueRef::bind(_args_1),
            LvalueRef::bind(_args_2),
            LvalueRef::bind(_args_3),
        )
    };
    return;
}
pub unsafe fn apply_11(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<std_tuple_Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__ >>,
) {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    let t =  t.as_ptr() as *const std_tuple_Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__  ;
    __cpp2rust_apply_10(
        RvalueRef::bind(f),
        LvalueRef::bind(t),
        <std___cpp2rust_indices_0__1__2_>::default(),
    );
    return;
}
pub unsafe fn end_12(arr_: *mut [i32; 4]) -> *mut i32 {
    return (*arr_).as_mut_ptr().offset((4_u64) as isize);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_mem_fn_int_Person_ptr_ {
    member_: DataMemberPointer,
}
impl std___cpp2rust_mem_fn_int_Person_ptr_ {
    pub unsafe fn constructor_1(this: *mut Self, mut member: DataMemberPointer) {
        (&raw mut (*this).member_).write(member);
    }
    pub unsafe fn operator_call_2_struct_Person_ref(
        this: LvalueRef<Const<Self>>,
        args: LvalueRef<Person>,
    ) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const std___cpp2rust_mem_fn_int_Person_ptr_;
        let args = args.as_ptr() as *mut Person;
        return LvalueRef::bind(
            (__invoke_2(LvalueRef::bind(&(*this).member_), LvalueRef::bind(args))).as_ptr()
                as *mut i32,
        );
    }
}
pub unsafe fn mem_fn_13(mut member: DataMemberPointer) -> std___cpp2rust_mem_fn_int_Person_ptr_ {
    return {
        let mut __v: std___cpp2rust_mem_fn_int_Person_ptr_ = ZeroInitialization::zero_init();
        std___cpp2rust_mem_fn_int_Person_ptr_::constructor_1(&raw mut __v, member);
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Field_Person__std_basic_string_char__ {
    pub name: *const libc::c_char,
    pub ptr: DataMemberPointer,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Field_Person__int_ {
    pub name: *const libc::c_char,
    pub ptr: DataMemberPointer,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Field_Person__double_ {
    pub name: *const libc::c_char,
    pub ptr: DataMemberPointer,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Copy,
    Clone,
    VaArg,
    CppRecord,
    Destructible,
    TriviallyDestructible,
    CopyAssignable,
    MoveAssignable,
)]
pub struct Meta_Person__std_basic_string_char___int__double_ {
    pub f:
        std_tuple_Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__,
}
impl Meta_Person__std_basic_string_char___int__double_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_tuple_Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__::construct_1(&raw mut (*this).f) ;
    }
    pub unsafe fn each_1_struct_Show(
        this: LvalueRef<Const<Self>>,
        c: LvalueRef<Person>,
        mut fn_: Show,
    ) {
        let this = this.as_ptr() as *const Meta_Person__std_basic_string_char___int__double_;
        let c = c.as_ptr() as *mut Person;
        {
            temporary!(__tmp_0: FnPtr<Generic> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_0 = lambda!(
                        Generic,
                        {
                            let fn_: *mut Show = &mut fn_;
                            let c: *mut Person = c;
                        },
                        |x_0: LvalueRef<Const<Field_Person__std_basic_string_char__>>,
                         x_1: LvalueRef<Const<Field_Person__int_>>,
                         x_2: LvalueRef<Const<Field_Person__double_>>| {
                            let x_0 = x_0.as_ptr() as *const Field_Person__std_basic_string_char__;
                            let x_1 = x_1.as_ptr() as *const Field_Person__int_;
                            let x_2 = x_2.as_ptr() as *const Field_Person__double_;
                            {
                                {
                                    let _n: *const libc::c_char = (*x_0).name;
                                    let _s: *mut Vec<libc::c_char> = &mut (*(c)
                                        .wrapping_byte_offset(((*x_0).ptr).offset())
                                        .cast::<Vec<libc::c_char>>());
                                    Show::operator_call_1(
                                        LvalueRef::bind(&raw const (*fn_)),
                                        _n,
                                        LvalueRef::bind(_s),
                                    )
                                };
                                {
                                    {
                                        let _n: *const libc::c_char = (*x_1).name;
                                        let _i: *mut i32 = &mut (*(c)
                                            .wrapping_byte_offset(((*x_1).ptr).offset())
                                            .cast::<i32>());
                                        Show::operator_call_2(
                                            LvalueRef::bind(&raw const (*fn_)),
                                            _n,
                                            LvalueRef::bind(_i),
                                        )
                                    };
                                    {
                                        let _n: *const libc::c_char = (*x_2).name;
                                        let _d: *mut f64 = &mut (*(c)
                                            .wrapping_byte_offset(((*x_2).ptr).offset())
                                            .cast::<f64>());
                                        Show::operator_call_3_double(
                                            LvalueRef::bind(&raw const (*fn_)),
                                            _n,
                                            LvalueRef::bind(_d),
                                        )
                                    }
                                }
                            };
                        }
                    )
                );
                apply_11(RvalueRef::bind(&mut __tmp_0), LvalueRef::bind(&(*this).f))
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Person {
    pub name: Vec<libc::c_char>,
    pub age: i32,
    pub h: f64,
}
impl Person {
    pub unsafe fn meta() -> Meta_Person__std_basic_string_char___int__double_ {
        return {
            temporary!(__tmp_1: Field_Person__std_basic_string_char__ = ZeroInitialization::zero_init());
            temporary!(__tmp_2: Field_Person__int_ = ZeroInitialization::zero_init());
            temporary!(__tmp_3: Field_Person__double_ = ZeroInitialization::zero_init());
            {
                let mut __v: Meta_Person__std_basic_string_char___int__double_ =
                    ZeroInitialization::zero_init();
                {
                    std_tuple_Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__::constructor_3_2(&raw mut (*&raw mut __v).f, RvalueRef::bind(temporary!(__tmp_1 = Field_Person__std_basic_string_char__ { name : c"name" .as_ptr() , ptr : DataMemberPointer::from_offset(::std::mem::offset_of!(Person, name) as isize) , } ) ), RvalueRef::bind(temporary!(__tmp_2 = Field_Person__int_ { name : c"age" .as_ptr() , ptr : DataMemberPointer::from_offset(::std::mem::offset_of!(Person, age) as isize) , } ) ), RvalueRef::bind(temporary!(__tmp_3 = Field_Person__double_ { name : c"h" .as_ptr() , ptr : DataMemberPointer::from_offset(::std::mem::offset_of!(Person, h) as isize) , } ) )) ;
                };
                __v
            }
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Person>) {
        let _a0 = _a0.as_ptr() as *mut Person;
        (&raw mut (*this).name).write(std::mem::replace(&mut (*_a0).name, vec![0]));
        (&raw mut (*this).age).write((*_a0).age);
        (&raw mut (*this).h).write((*_a0).h);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).name).write(vec![0]);
        (&raw mut (*this).age).write(0_i32);
        (&raw mut (*this).h).write(0_f64);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Show {
    __empty: EmptyObject,
}
impl Show {
    pub unsafe fn operator_call_1(
        this: LvalueRef<Const<Self>>,
        mut n: *const libc::c_char,
        s: LvalueRef<Vec<libc::c_char>>,
    ) {
        let this = this.as_ptr() as *const Show;
        let s = s.as_ptr() as *mut Vec<libc::c_char>;
        libc::printf(c"%s=%s ".as_ptr() as *const libc::c_char, n, (*s).as_ptr());
    }
    pub unsafe fn operator_call_2(
        this: LvalueRef<Const<Self>>,
        mut n: *const libc::c_char,
        i: LvalueRef<i32>,
    ) {
        let this = this.as_ptr() as *const Show;
        let i = i.as_ptr() as *mut i32;
        libc::printf(
            c"%s=%d ".as_ptr() as *const libc::c_char,
            n,
            (*i).postfix_inc(),
        );
    }
    pub unsafe fn operator_call_3_double(
        this: LvalueRef<Const<Self>>,
        mut n: *const libc::c_char,
        d: LvalueRef<f64>,
    ) {
        let this = this.as_ptr() as *const Show;
        let d = d.as_ptr() as *mut f64;
        libc::printf(c"%s=%.1f ".as_ptr() as *const libc::c_char, n, *d);
        (*d) *= 2_f64;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Chain_Sum_ {
    __empty: EmptyObject,
}
impl Chain_Sum_ {
    pub unsafe fn add(this: LvalueRef<Self>, mut x: i32) -> LvalueRef<Sum> {
        let this = this.as_ptr() as *mut Chain_Sum_;
        (*((Chain_Sum_::self_(LvalueRef::bind(this))).as_ptr() as *mut Sum)).total += x;
        return LvalueRef::bind((Chain_Sum_::self_(LvalueRef::bind(this))).as_ptr() as *mut Sum);
    }
    unsafe fn self_(this: LvalueRef<Self>) -> LvalueRef<Sum> {
        let this = this.as_ptr() as *mut Chain_Sum_;
        return LvalueRef::bind(&mut (*(derived_ptr!(this, Sum, __base) as *mut Sum)));
    }
    pub unsafe fn when_2_class__lambda_at_policies_and_mixins_cpp_157_33_(
        this: LvalueRef<Self>,
        mut c: bool,
        mut f: FnPtr<fn(LvalueRef<Sum>)>,
    ) -> LvalueRef<Sum> {
        let this = this.as_ptr() as *mut Chain_Sum_;
        if c {
            f.call(LvalueRef::bind(
                (Chain_Sum_::self_(LvalueRef::bind(this))).as_ptr() as *mut Sum,
            ));
        }
        return LvalueRef::bind((Chain_Sum_::self_(LvalueRef::bind(this))).as_ptr() as *mut Sum);
    }
    pub unsafe fn when_2_class__lambda_at_policies_and_mixins_cpp_158_34_(
        this: LvalueRef<Self>,
        mut c: bool,
        mut f: FnPtr<fn(LvalueRef<Sum>)>,
    ) -> LvalueRef<Sum> {
        let this = this.as_ptr() as *mut Chain_Sum_;
        if c {
            f.call(LvalueRef::bind(
                (Chain_Sum_::self_(LvalueRef::bind(this))).as_ptr() as *mut Sum,
            ));
        }
        return LvalueRef::bind((Chain_Sum_::self_(LvalueRef::bind(this))).as_ptr() as *mut Sum);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Sum {
    pub __base: EmptyBase<Chain_Sum_>,
    pub total: i32,
}
impl Sum {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Sum {
    fn default() -> Self {
        unsafe {
            Sum {
                __base: EmptyBase::new(<Chain_Sum_>::default()),
                total: 0,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Mixed_A1__B1_ {
    pub __base: A1,
    pub __base_1: B1,
}
impl Mixed_A1__B1_ {
    pub unsafe fn constructor_1(this: *mut Self, mut m_0: A1, mut m_1: B1) {
        (&raw mut (*this).__base).write(m_0);
        (&raw mut (*this).__base_1).write(m_1);
    }
    pub unsafe fn sum(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const Mixed_A1__B1_;
        return (A1::value(LvalueRef::bind(&raw const (*this).__base)))
            + (B1::value(LvalueRef::bind(&raw const (*this).__base_1)));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct A1 {
    pub a: i32,
}
impl A1 {
    pub unsafe fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const A1;
        return (*this).a;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct B1 {
    pub b: i32,
}
impl B1 {
    pub unsafe fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const B1;
        return ((*this).b) * (10);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Loud {
    __empty: EmptyObject,
}
impl Loud {
    pub unsafe fn log(mut s: *const libc::c_char) {
        libc::printf(c"<%s>".as_ptr() as *const libc::c_char, s);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Quiet {
    __empty: EmptyObject,
}
impl Quiet {
    pub unsafe fn log(mut _a0: *const libc::c_char) {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Stack_Loud__std_vector_ {
    pub __base: EmptyBase<Loud>,
    c_: CxxVector<i32>,
}
impl Stack_Loud__std_vector_ {
    pub unsafe fn push(this: LvalueRef<Self>, mut x: i32) {
        let this = this.as_ptr() as *mut Stack_Loud__std_vector_;
        Loud::log(c"push".as_ptr());
        CxxVector::push_back((&mut (*this).c_).bind_lvalue(), x);
    }
    pub unsafe fn pop(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut Stack_Loud__std_vector_;
        let mut x: i32 = *((*this).c_).back();
        CxxVector::pop_back((&mut (*this).c_).bind_lvalue());
        return x;
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Stack_Loud__std_vector_>) {
        let _a0 = _a0.as_ptr() as *mut Stack_Loud__std_vector_;
        Constructor::construct(&raw mut (*this).c_, ((&mut (*_a0).c_).bind_rvalue(),));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct(&raw mut (*this).c_, ());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Stack_Quiet__std_vector_ {
    pub __base: EmptyBase<Quiet>,
    c_: CxxVector<i32>,
}
impl Stack_Quiet__std_vector_ {
    pub unsafe fn push(this: LvalueRef<Self>, mut x: i32) {
        let this = this.as_ptr() as *mut Stack_Quiet__std_vector_;
        Quiet::log(c"push".as_ptr());
        CxxVector::push_back((&mut (*this).c_).bind_lvalue(), x);
    }
    pub unsafe fn pop(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut Stack_Quiet__std_vector_;
        let mut x: i32 = *((*this).c_).back();
        CxxVector::pop_back((&mut (*this).c_).bind_lvalue());
        return x;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const Stack_Quiet__std_vector_;
        return !(((*this).c_).empty());
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Stack_Quiet__std_vector_>) {
        let _a0 = _a0.as_ptr() as *mut Stack_Quiet__std_vector_;
        Constructor::construct(&raw mut (*this).c_, ((&mut (*_a0).c_).bind_rvalue(),));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct(&raw mut (*this).c_, ());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Gate {
    state_: MemberFunctionPointer<Option<unsafe fn(LvalueRef<Gate>, i32) -> i32>>,
    n_: i32,
}
impl Gate {
    unsafe fn closed(this: LvalueRef<Self>, mut k: i32) -> i32 {
        let this = this.as_ptr() as *mut Gate;
        if (k) == (1) {
            (*this).state_ = MemberFunctionPointer::new(Some(
                Gate::open as unsafe fn(LvalueRef<Gate>, i32) -> i32,
            ));
        }
        return 0;
    }
    unsafe fn open(this: LvalueRef<Self>, mut k: i32) -> i32 {
        let this = this.as_ptr() as *mut Gate;
        (*this).n_.prefix_inc();
        if (k) == (2) {
            (*this).state_ = MemberFunctionPointer::new(Some(
                Gate::closed as unsafe fn(LvalueRef<Gate>, i32) -> i32,
            ));
        }
        return (*this).n_;
    }
    pub unsafe fn feed(this: LvalueRef<Self>, mut k: i32) -> i32 {
        let this = this.as_ptr() as *mut Gate;
        return {
            let _arg0: *mut Gate = &mut (*this);
            (*this).state_.call(LvalueRef::bind(_arg0), k)
        };
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Gate {
    fn default() -> Self {
        unsafe {
            Gate {
                state_: MemberFunctionPointer::new(Some(
                    Gate::closed as unsafe fn(LvalueRef<Gate>, i32) -> i32,
                )),
                n_: 0,
            }
        }
    }
}
pub static mut value_15: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Fib_0_ {
    __empty: EmptyObject,
}
pub static mut value_16: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Fib_1_ {
    __empty: EmptyObject,
}
pub static mut value_17: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut value_18))
        + (*std::cell::LazyCell::force_mut(&mut *&raw mut value_19))
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Fib_12_ {
    __empty: EmptyObject,
}
pub static mut value_18: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut value_19))
        + (*std::cell::LazyCell::force_mut(&mut *&raw mut value_20))
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Fib_11_ {
    __empty: EmptyObject,
}
pub static mut value_19: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut value_20))
        + (*std::cell::LazyCell::force_mut(&mut *&raw mut value_21))
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Fib_10_ {
    __empty: EmptyObject,
}
pub static mut value_20: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut value_21))
        + (*std::cell::LazyCell::force_mut(&mut *&raw mut value_22))
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Fib_9_ {
    __empty: EmptyObject,
}
pub static mut value_21: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut value_22))
        + (*std::cell::LazyCell::force_mut(&mut *&raw mut value_23))
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Fib_8_ {
    __empty: EmptyObject,
}
pub static mut value_22: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut value_23))
        + (*std::cell::LazyCell::force_mut(&mut *&raw mut value_24))
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Fib_7_ {
    __empty: EmptyObject,
}
pub static mut value_23: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut value_24))
        + (*std::cell::LazyCell::force_mut(&mut *&raw mut value_25))
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Fib_6_ {
    __empty: EmptyObject,
}
pub static mut value_24: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut value_25))
        + (*std::cell::LazyCell::force_mut(&mut *&raw mut value_26))
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Fib_5_ {
    __empty: EmptyObject,
}
pub static mut value_25: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut value_26))
        + (*std::cell::LazyCell::force_mut(&mut *&raw mut value_27))
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Fib_4_ {
    __empty: EmptyObject,
}
pub static mut value_26: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut value_27))
        + (*std::cell::LazyCell::force_mut(&mut *&raw mut value_16))
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Fib_3_ {
    __empty: EmptyObject,
}
pub static mut value_27: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut value_16))
        + (*std::cell::LazyCell::force_mut(&mut *&raw mut value_15))
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Fib_2_ {
    __empty: EmptyObject,
}
#[repr(C, align(4))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Bits {
    __bits0: [u8; 5],
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct anon_28 {
    pub lo: u8,
    pub hi: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union Num {
    pub f: f32,
    pub u: u32,
    pub b: anon_28,
}
pub unsafe fn pick_29(arr: *mut [i32; 4], mut i: isize) -> LvalueRef<i32> {
    return LvalueRef::bind((*arr).as_mut_ptr().offset((i) as isize) as *mut i32);
}
pub static mut table_30: std::cell::LazyCell<[Option<unsafe fn(i32) -> i32>; 3]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            Some(|mut x: i32| -> i32 {
                unsafe {
                    return (x) + (1);
                }
            }),
            Some(|mut x: i32| -> i32 {
                unsafe {
                    return (x) * (2);
                }
            }),
            Some(|mut x: i32| -> i32 {
                unsafe {
                    return -x;
                }
            }),
        ]
    });
pub unsafe fn fill_31(mut grid: *mut [i32; 3], mut rows: i32) {
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (rows) {
            'for_body: {
                {
                    let mut __begin2: *mut i32 = (*grid.offset((i) as isize)).as_mut_ptr();
                    let mut __end2: *mut i32 = (*grid.offset((i) as isize))
                        .as_mut_ptr()
                        .offset((3_i64) as isize);
                    'loop_: for _ in Iterator::new(
                        (&mut __begin2).bind_lvalue(),
                        (&mut __end2).bind_lvalue_const(),
                    ) {
                        let x: *mut i32 = &mut (*__begin2);
                        (*x) = ((i) * (3))
                            + (((((x) as usize)
                                .wrapping_sub((*grid.offset((i) as isize)).as_mut_ptr() as usize)
                                .cast_signed()
                                / ::std::mem::size_of::<i32>().cast_signed())
                                as i64) as i32);
                    }
                }
            }
            i.prefix_inc();
        }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut p: Person = Person {
        name: std::slice::from_raw_parts(
            c"Ann".as_ptr(),
            (0..)
                .take_while(|&i| *(c"Ann".as_ptr()).add(i) != 0)
                .count()
                + 1,
        )
        .to_vec(),
        age: 30,
        h: 1.5_f64,
    };
    let _dtor_p = DestroyGuard::new(&raw mut p);
    {
        temporary!(__tmp_4: Meta_Person__std_basic_string_char___int__double_ = ZeroInitialization::zero_init());
        Meta_Person__std_basic_string_char___int__double_::each_1_struct_Show(
            LvalueRef::bind(&(*(temporary!(__tmp_4 = Person::meta())))),
            LvalueRef::bind(&mut p),
            <Show>::default(),
        )
    };
    {
        temporary!(__tmp_5: Meta_Person__std_basic_string_char___int__double_ = ZeroInitialization::zero_init());
        Meta_Person__std_basic_string_char___int__double_::each_1_struct_Show(
            LvalueRef::bind(&(*(temporary!(__tmp_5 = Person::meta())))),
            LvalueRef::bind(&mut p),
            <Show>::default(),
        )
    };
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    let mut s: Sum = <Sum>::default();
    libc::printf(
        c"%d ".as_ptr() as *const libc::c_char,
        (*(({
            let __object = &raw mut (*(&raw const (*(({
                let __object = &raw mut (*(&raw const (*((Chain_Sum_::add(
                    LvalueRef::bind(
                        &raw mut (*(&raw const (*((Chain_Sum_::add(
                            LvalueRef::bind(
                                &raw mut (*(&raw const s.__base).cast_mut().cast::<Chain_Sum_>()),
                            ),
                            1,
                        ))
                        .as_ptr() as *mut Sum))
                            .__base)
                            .cast_mut()
                            .cast::<Chain_Sum_>()),
                    ),
                    2,
                ))
                .as_ptr() as *mut Sum))
                    .__base)
                    .cast_mut()
                    .cast::<Chain_Sum_>());
                let _f: FnPtr<fn(LvalueRef<Sum>)> =
                    FnPtr::<fn(LvalueRef<Sum>)>::new(|x: LvalueRef<Sum>| unsafe {
                        let x = x.as_ptr() as *mut Sum;
                        Chain_Sum_::add(
                            LvalueRef::bind(
                                &raw mut (*(&raw const (*x).__base)
                                    .cast_mut()
                                    .cast::<Chain_Sum_>()),
                            ),
                            10,
                        );
                    });
                Chain_Sum_::when_2_class__lambda_at_policies_and_mixins_cpp_157_33_(
                    LvalueRef::bind(__object),
                    true,
                    _f,
                )
            })
            .as_ptr() as *mut Sum))
                .__base)
                .cast_mut()
                .cast::<Chain_Sum_>());
            let _f: FnPtr<fn(LvalueRef<Sum>)> =
                FnPtr::<fn(LvalueRef<Sum>)>::new(|x: LvalueRef<Sum>| unsafe {
                    let x = x.as_ptr() as *mut Sum;
                    Chain_Sum_::add(
                        LvalueRef::bind(
                            &raw mut (*(&raw const (*x).__base).cast_mut().cast::<Chain_Sum_>()),
                        ),
                        100,
                    );
                });
            Chain_Sum_::when_2_class__lambda_at_policies_and_mixins_cpp_158_34_(
                LvalueRef::bind(__object),
                false,
                _f,
            )
        })
        .as_ptr() as *mut Sum))
            .total,
    );
    {
        temporary!(__tmp_6: Mixed_A1__B1_ = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            Mixed_A1__B1_::sum(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_6,
                    Mixed_A1__B1_::constructor_1(&raw mut __tmp_6, A1 { a: 1 }, B1 { b: 2 })
                ))),
            )),
        )
    };
    object!(l, Stack_Loud__std_vector_::constructor_1());
    Stack_Loud__std_vector_::push(LvalueRef::bind(&raw mut l), 3);
    object!(q, Stack_Quiet__std_vector_::constructor_1());
    Stack_Quiet__std_vector_::push(LvalueRef::bind(&raw mut q), 4);
    libc::printf(
        c"%d%d%d\n".as_ptr() as *const libc::c_char,
        Stack_Loud__std_vector_::pop(LvalueRef::bind(&raw mut l)),
        Stack_Quiet__std_vector_::pop(LvalueRef::bind(&raw mut q)),
        Stack_Quiet__std_vector_::to_bool(LvalueRef::bind(&raw const q)) as i32,
    );
    let mut g: Gate = <Gate>::default();
    {
        temporary!(__tmp_8: [ i32 ; 5] = ZeroInitialization::zero_init());
        temporary!(__tmp_7: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        let __range1: *mut CxxInitializerList<i32> = temporary!(
            __tmp_7 =
                CxxInitializerList::new(temporary!(__tmp_8 = [0, 1, 5, 2, 5,]) as *const i32, 5)
        );
        let mut __begin1: *const i32 = (*__range1).begin();
        let mut __end1: *const i32 = (*__range1).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut k: i32 = *__begin1;
            libc::printf(
                c"%d".as_ptr() as *const libc::c_char,
                Gate::feed(LvalueRef::bind(&raw mut g), k),
            );
        }
    }
    libc::printf(
        c" %d\n".as_ptr() as *const libc::c_char,
        *std::cell::LazyCell::force_mut(&mut *&raw mut value_17),
    );
    let mut b: Bits = <Bits>::default();
    match ({ 9_u32 }, &mut (b.__bits0)) {
        (__tmp_9, __tmp_10) => {
            (*__tmp_10).set_bits::<u32>(0, 3, __tmp_9);
        }
    };
    match ({ 31_u32 }, &mut (b.__bits0)) {
        (__tmp_11, __tmp_12) => {
            (*__tmp_12).set_bits::<u32>(3, 5, __tmp_11);
        }
    };
    match ({ -3_i32 }, &mut (b.__bits0)) {
        (__tmp_13, __tmp_14) => {
            (*__tmp_14).set_bits::<i32>(8, 4, __tmp_13);
        }
    };
    match ({ true }, &mut (b.__bits0)) {
        (__tmp_15, __tmp_16) => {
            (*__tmp_16).set_bits::<bool>(12, 1, __tmp_15);
        }
    };
    match ({ 200_u32 }, &mut (b.__bits0)) {
        (__tmp_17, __tmp_18) => {
            (*__tmp_18).set_bits::<u32>(32, 7, __tmp_17);
        }
    };
    match ({}, &mut (b.__bits0)) {
        (_, __tmp_19) => {
            (*__tmp_19).set_bits::<u32>(3, 5, (*__tmp_19).bits::<u32>(3, 5).wrapping_add(1));
        }
    };
    libc::printf(
        c"%u %u %d %d %u %zu\n".as_ptr() as *const libc::c_char,
        b.__bits0.bits::<u32>(0, 3) as i32,
        b.__bits0.bits::<u32>(3, 5) as i32,
        b.__bits0.bits::<i32>(8, 4),
        b.__bits0.bits::<bool>(12, 1) as i32,
        b.__bits0.bits::<u32>(32, 7) as i32,
        ::std::mem::size_of::<Bits>(),
    );
    let mut n: Num = <Num>::default();
    n.f = 1_f32;
    libc::printf(c"%x ".as_ptr() as *const libc::c_char, n.u);
    n.u = 4660_u32;
    libc::printf(
        c"%x %x\n".as_ptr() as *const libc::c_char,
        n.b.lo as i32,
        n.b.hi as i32,
    );
    let mut arr: [i32; 4] = [1, 2, 3, 4];
    (*((pick_29(&mut arr, 2_isize)).as_ptr() as *mut i32)) += 5;
    let mut e: *mut i32 = end_12(&mut arr);
    libc::printf(
        c"%d %td %d %d %d\n".as_ptr() as *const libc::c_char,
        arr[(2) as usize],
        ((e as usize)
            .wrapping_sub(arr.as_mut_ptr() as usize)
            .cast_signed()
            / ::std::mem::size_of::<i32>().cast_signed()) as i64,
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut table_30))[(0) as usize]).unwrap()(1),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut table_30))[(1) as usize]).unwrap()(4),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut table_30))[(2) as usize]).unwrap()(5),
    );
    let mut grid: [[i32; 3]; 2] = [[0_i32; 3]; 2];
    fill_31(grid.as_mut_ptr(), 2);
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        grid[(1) as usize][(2) as usize],
        (*(grid.as_mut_ptr().offset((1) as isize)))[(1) as usize],
        *((*grid.as_mut_ptr()).as_mut_ptr().offset((2) as isize)),
    );
    lambda!(
        {
            let x: i32 = 3;
            let arr: *mut [i32; 4] = &mut arr;
        },
        || {
            x += (*arr)[(0) as usize];
            libc::printf(c"%d ".as_ptr() as *const libc::c_char, x);
        }
    )
    .call();
    let mut rec: FnPtr<Generic> = lambda!(Generic, {}, |self_: LvalueRef<FnPtr<Generic>>,
                                                        mut k: i32|
     -> i32 {
        let self_ = self_.as_ptr() as *mut FnPtr<Generic>;
        return if k != 0 {
            (k) + ({
                let _self_: *mut FnPtr<Generic> = self_;
                (*self_)
                    .spec::<fn(LvalueRef<FnPtr<Generic>>, i32) -> i32>(0)
                    .call(LvalueRef::bind(_self_), (k) - (1))
            })
        } else {
            0
        };
    });
    libc::printf(c"%d ".as_ptr() as *const libc::c_char, {
        let _self_: *mut FnPtr<Generic> = &mut rec;
        rec.spec::<fn(LvalueRef<FnPtr<Generic>>, i32) -> i32>(0)
            .call(LvalueRef::bind(_self_), 10)
    });
    object!(mf, std_function_int__Person_ref__, |mf| {
        temporary!(__tmp_20: std___cpp2rust_mem_fn_int_Person_ptr_ = ZeroInitialization::zero_init());
        std_function_int__Person_ref__::constructor_5_1(
            mf,
            RvalueRef::bind(temporary!(
                __tmp_20 = mem_fn_13(DataMemberPointer::from_offset(::std::mem::offset_of!(
                    Person, age
                ) as isize),)
            )),
        )
    });
    libc::printf(
        c"%d ".as_ptr() as *const libc::c_char,
        std_function_int__Person_ref__::operator_call(
            LvalueRef::bind(&raw const mf),
            LvalueRef::bind(&mut p),
        ),
    );
    let mut i: i32 = 5;
    i += 7;
    {
        let mut z: i32 = (i) & (1);
        switch!(match z {
            __v if __v == 0 => {
                libc::printf(c"even ".as_ptr() as *const libc::c_char);
            }
            _ => {
                libc::printf(c"d\n".as_ptr() as *const libc::c_char);
            }
        })
    };
    0
}
pub unsafe fn allocator_allocate_32(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_33(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_construct_34(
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
pub unsafe fn allocator_construct_35(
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
pub unsafe fn allocator_destroy_36(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn type_info_of_3(mut name: *const libc::c_char) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: *mut Node_37 = *std::cell::LazyCell::force_mut(&mut *&raw mut first_38);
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
    (*std::cell::LazyCell::force_mut(&mut *&raw mut first_38)) = {
        let __p: *mut Node_37 = Box::leak(Box::new(<Node_37>::zero_init()));
        {
            std_type_info::constructor_1(&raw mut (*__p).info, name);
            (&raw mut (*__p).next).write(*std::cell::LazyCell::force_mut(&mut *&raw mut first_38));
        };
        __p
    };
    return LvalueRef::bind(&(*(*std::cell::LazyCell::force_mut(&mut *&raw mut first_38))).info);
}
pub unsafe fn allocator_operator_EqualEqual_39(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    _a1: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<i32>;
    return true;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Node_37 {
    pub info: std_type_info,
    pub next: *mut Node_37,
}
static mut first_38: std::cell::LazyCell<*mut Node_37> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
impl CopyAssignable for std_function_int__Person_ref__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_int__Person_ref__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_int__Person_ref__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_int__Person_ref__::move_assign is never defined")
    }
}
impl CopyAssignable
    for std_tuple_Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__
{
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_tuple_Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_Field_Person__std_basic_string_char____Field_Person__int___Field_Person__double__::move_assign is never defined"
        )
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const value_15);
    std::cell::LazyCell::force(&*&raw const value_16);
    std::cell::LazyCell::force(&*&raw const value_17);
    std::cell::LazyCell::force(&*&raw const value_18);
    std::cell::LazyCell::force(&*&raw const value_19);
    std::cell::LazyCell::force(&*&raw const value_20);
    std::cell::LazyCell::force(&*&raw const value_21);
    std::cell::LazyCell::force(&*&raw const value_22);
    std::cell::LazyCell::force(&*&raw const value_23);
    std::cell::LazyCell::force(&*&raw const value_24);
    std::cell::LazyCell::force(&*&raw const value_25);
    std::cell::LazyCell::force(&*&raw const value_26);
    std::cell::LazyCell::force(&*&raw const value_27);
    std::cell::LazyCell::force(&*&raw const table_30);
}
