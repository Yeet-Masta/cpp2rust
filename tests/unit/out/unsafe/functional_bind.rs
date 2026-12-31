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
    object: LvalueRef<Point_1>,
) -> LvalueRef<i32> {
    let f = (f.as_ptr() as *const DataMemberPointer);
    let object = (object.as_ptr() as *mut Point_1);
    return LvalueRef::bind(&mut (*(object).wrapping_byte_offset((*f).offset()).cast::<i32>()));
}
pub unsafe fn __cpp2rust_invoke_memobj_deref_2(
    f: LvalueRef<Const<DataMemberPointer>>,
    object: RvalueRef<*mut Point_1>,
) -> LvalueRef<i32> {
    let f = (f.as_ptr() as *const DataMemberPointer);
    let object = (object.as_ptr() as *mut *mut Point_1);
    return LvalueRef::bind(
        &mut (*(&mut (*(*object)) as *mut Point_1)
            .wrapping_byte_offset((*f).offset())
            .cast::<i32>()),
    );
}
pub unsafe fn __invoke_3(
    f: LvalueRef<Option<unsafe fn(i32, i32) -> i32>>,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = (f.as_ptr() as *mut Option<unsafe fn(i32, i32) -> i32>);
    let args_1 = (args_1.as_ptr() as *mut i32);
    let args_2 = (args_2.as_ptr() as *mut i32);
    {
        return ({
            let _arg0: i32 = (*args_1);
            let _arg1: i32 = (*args_2);
            (*f).unwrap()(_arg0, _arg1)
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_4(
    f: LvalueRef<Option<unsafe fn(i32, i32) -> i32>>,
    args_1: RvalueRef<i32>,
    args_2: LvalueRef<i32>,
) -> i32 {
    let f = (f.as_ptr() as *mut Option<unsafe fn(i32, i32) -> i32>);
    let args_1 = (args_1.as_ptr() as *mut i32);
    let args_2 = (args_2.as_ptr() as *mut i32);
    {
        return (*f).unwrap()((*args_1), (*args_2));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_5(
    f: LvalueRef<FnPtr<fn(LvalueRef<i32>, i32) -> i32>>,
    args_1: LvalueRef<i32>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = (f.as_ptr() as *mut FnPtr<fn(LvalueRef<i32>, i32) -> i32>);
    let args_1 = (args_1.as_ptr() as *mut i32);
    let args_2 = (args_2.as_ptr() as *mut i32);
    {
        return (*f).call(LvalueRef::bind(args_1), (*args_2));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_6(
    f: LvalueRef<FnPtr<fn(LvalueRef<i32>, i32) -> i32>>,
    args_1: LvalueRef<i32>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = (f.as_ptr() as *mut FnPtr<fn(LvalueRef<i32>, i32) -> i32>);
    let args_1 = (args_1.as_ptr() as *mut i32);
    let args_2 = (args_2.as_ptr() as *mut i32);
    {
        return (*f).call(LvalueRef::bind(args_1), (*args_2));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_7(
    f: LvalueRef<Option<unsafe fn(i32, i32) -> i32>>,
    args_1: LvalueRef<i32>,
    args_2: LvalueRef<i32>,
) -> i32 {
    let f = (f.as_ptr() as *mut Option<unsafe fn(i32, i32) -> i32>);
    let args_1 = (args_1.as_ptr() as *mut i32);
    let args_2 = (args_2.as_ptr() as *mut i32);
    {
        return ({
            let _arg0: i32 = (*args_1);
            let _arg1: i32 = (*args_2);
            (*f).unwrap()(_arg0, _arg1)
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_8(
    f: LvalueRef<Option<unsafe fn(i32, i32) -> i32>>,
    args_1: LvalueRef<i32>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = (f.as_ptr() as *mut Option<unsafe fn(i32, i32) -> i32>);
    let args_1 = (args_1.as_ptr() as *mut i32);
    let args_2 = (args_2.as_ptr() as *mut i32);
    {
        return (*f).unwrap()((*args_1), (*args_2));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_9(
    __return: *mut Vec<libc::c_char>,
    f: LvalueRef<
        FnPtr<
            fn(
                *mut Vec<libc::c_char>,
                ParameterObject<Vec<libc::c_char>>,
                LvalueRef<Const<Vec<libc::c_char>>>,
            ),
        >,
    >,
    args_1: LvalueRef<Vec<libc::c_char>>,
    args_2: *const [libc::c_char; 2],
) {
    let f = (f.as_ptr()
        as *mut FnPtr<
            fn(
                *mut Vec<libc::c_char>,
                ParameterObject<Vec<libc::c_char>>,
                LvalueRef<Const<Vec<libc::c_char>>>,
            ),
        >);
    let args_1 = (args_1.as_ptr() as *mut Vec<libc::c_char>);
    {
        {
            temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_1: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_0 = (*args_1).clone());
                temporary!(
                    __tmp_1 = {
                        let mut __tmp_2 = { (*args_2).as_ptr() };
                        std::slice::from_raw_parts(
                            (__tmp_2),
                            (0..).take_while(|&i| *(__tmp_2).add(i) != 0).count() + 1,
                        )
                        .to_vec()
                    }
                );
                (*f).call(
                    __return,
                    ParameterObject::bind(&mut __tmp_0),
                    LvalueRef::bind(&mut __tmp_1),
                )
            })
        };
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_10(
    f: LvalueRef<Const<FnPtr<fn(i32) -> bool>>>,
    args: RvalueRef<i32>,
) -> bool {
    let f = (f.as_ptr() as *const FnPtr<fn(i32) -> bool>);
    let args = (args.as_ptr() as *mut i32);
    {
        return (*f).call((*args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_11(
    f: LvalueRef<Const<DataMemberPointer>>,
    args: LvalueRef<Point_1>,
) -> LvalueRef<i32> {
    let f = (f.as_ptr() as *const DataMemberPointer);
    let args = (args.as_ptr() as *mut Point_1);
    {
        {
            {
                {
                    return LvalueRef::bind(
                        ((__cpp2rust_invoke_memobj_ref_0(LvalueRef::bind(f), LvalueRef::bind(args)))
                            .as_ptr() as *mut i32),
                    );
                }
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_12(
    f: LvalueRef<Const<DataMemberPointer>>,
    args: RvalueRef<*mut Point_1>,
) -> LvalueRef<i32> {
    let f = (f.as_ptr() as *const DataMemberPointer);
    let args = (args.as_ptr() as *mut *mut Point_1);
    {
        {
            {
                {
                    return LvalueRef::bind(
                        ((__cpp2rust_invoke_memobj_deref_2(
                            LvalueRef::bind(f),
                            RvalueRef::bind(args),
                        ))
                        .as_ptr() as *mut i32),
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
    pub unsafe fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_type_info);
        let other = (other.as_ptr() as *const std_type_info);
        return ((std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) != (0));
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
impl std_function_int__int__ {
    pub unsafe fn constructor_5_1(
        this: *mut Self,
        f: RvalueRef<std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1__>,
    ) {
        let f = (f.as_ptr()
            as *mut std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1__);
        (&raw mut (*this).callable_).write(std_function_int__int__::make_17_class_std___cpp2rust_bind_int__ptr__int__int___int__struct_std___cpp2rust_placeholder_1___ ( RvalueRef ::bind ( f ) , ) );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_function_int__int__ {
    callable_: *mut std___cpp2rust_callable_base_int__int_,
}
impl std_function_int__int__ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut args: i32) -> i32 {
        let this = (this.as_ptr() as *const std_function_int__int__);
        if ((*this).callable_).is_null() {
            std::process::abort();
        }
        return std___cpp2rust_callable_base_int__int_::call_virtual(
            LvalueRef::bind(&raw mut (*(*this).callable_)),
            args,
        );
    }
    unsafe fn make_17_class_std___cpp2rust_bind_int__ptr__int__int___int__struct_std___cpp2rust_placeholder_1___(
        f: RvalueRef<std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1__>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        let f = (f.as_ptr()
            as *mut std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1__);
        {}
        return (base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_  = Box::leak(Box::new(<std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_ >::zero_init()));
                std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_::constructor_2(__p, RvalueRef::bind(f )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int__int_);
    }
}
impl Destructible for std_function_int__int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_function_int__int__);
        {
            let __p = (*this).callable_;
            if !__p.is_null() {
                let __p = (__p as *mut std___cpp2rust_callable_base_int__int_);
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_callable_base_int__int_ {
    pub __vptr: VPtr<std___cpp2rust_callable_base_int__int__VTable>,
}
pub struct std___cpp2rust_callable_base_int__int__VTable {
    pub __type: TypeInfo,
    pub __cast:
        unsafe fn(*mut std___cpp2rust_callable_base_int__int_, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_callable_base_int__int_),
    pub __destroy: unsafe fn(*mut std___cpp2rust_callable_base_int__int_),
    pub call: unsafe fn(LvalueRef<std___cpp2rust_callable_base_int__int_>, i32) -> i32,
    pub clone: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_,
    pub type_: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable =
        std___cpp2rust_callable_base_int__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_int__int_>(
                c"St24__cpp2rust_callable_baseIiJiEE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_int__int_>() {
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
        this: LvalueRef<std___cpp2rust_callable_base_int__int_>,
        __a0: i32,
    ) -> i32 {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_callable_base_int__int_))
            .__vptr
            .get()
            .call;
        __f(this, __a0)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_int__int_))
            .__vptr
            .get()
            .clone;
        __f(this)
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_int__int_))
            .__vptr
            .get()
            .type_;
        __f(this)
    }
}
impl Polymorphic for std___cpp2rust_callable_base_int__int_ {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_callable_base_int__int_,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std___cpp2rust_callable_base_int__int_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_callable_base_int__int_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable_base_int__int_) {
        let __p = (__p as *mut std___cpp2rust_callable_base_int__int_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__int_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_int__int_>) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_callable_base_int__int_);
        let __p = (__p as *mut std___cpp2rust_callable_base_int__int_);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__int_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_callable_base_int__int_);
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__int_::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__int_::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_callable_base_int__int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___cpp2rust_callable_base_int__int_);
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__int_::__VTABLE_0,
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
pub struct std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_
{
    pub __base: std___cpp2rust_callable_base_int__int_,
    f_: std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1__,
}
impl std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_ { const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable = std___cpp2rust_callable_base_int__int__VTable {__type: TypeInfo::of::<std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_>(c"St19__cpp2rust_callableISt15__cpp2rust_bindIPFiiiEJiSt22__cpp2rust_placeholderILi1EEEEiJiEE"),__cast: |__this, __type| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_, __base) as *mut std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_ ); if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_int__int_>() { return (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_ ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_, __base) as *mut std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_, __base) as *mut std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, __a0,| unsafe { std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_::call(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_callable_base_int__int_ ), std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_, __base) as *mut std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_ )), __a0,) },clone: |__this, | unsafe { std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_::clone(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_int__int_ ), std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_, __base) as *const std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_ )), ) },type_: |__this, | unsafe { std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_::type_(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_int__int_ ), std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_, __base) as *const std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_ )), ) },}; pub unsafe fn call_virtual(this: LvalueRef<std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_>, __a0: i32 ,)  -> i32 { std___cpp2rust_callable_base_int__int_::call_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_ ), __base) as *mut std___cpp2rust_callable_base_int__int_ )), __a0,) } pub unsafe fn clone_virtual(this: LvalueRef<Const<std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_>>, )  -> *mut std___cpp2rust_callable_base_int__int_ { std___cpp2rust_callable_base_int__int_::clone_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_ ), __base) as *const std___cpp2rust_callable_base_int__int_ )), ) } pub unsafe fn type__virtual(this: LvalueRef<Const<std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_>>, )  -> LvalueRef<Const<std_type_info >> { std___cpp2rust_callable_base_int__int_::type__virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_ ), __base) as *const std___cpp2rust_callable_base_int__int_ )), ) } }
impl Upcast<std___cpp2rust_callable_base_int__int_> for std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_ { unsafe fn upcast(__p: *mut std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_ ) -> *mut std___cpp2rust_callable_base_int__int_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_ ) } }
impl Downcast<std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_> for std___cpp2rust_callable_base_int__int_ { unsafe fn downcast(__p: *mut std___cpp2rust_callable_base_int__int_ ) -> *mut std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_  { (derived_ptr!(__p, std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_, __base) as *mut std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_ ) } }
impl Polymorphic for std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_ { unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_ ) -> *mut __D { if __p.is_null() { return ::std::ptr::null_mut(); } let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_ ); let __f = (*__p).__vptr.get().__cast; __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D } }
impl std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_ { unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_ ) { let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_ ); let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_ { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_>) { let __p = (this.as_ptr() as *mut std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_ ); let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_ ); let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_ { pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1__ >>, ) { let f = (f.as_ptr() as *const std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1__ ); std___cpp2rust_callable_base_int__int_::constructor_1(&raw mut (*this).__base) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_::__VTABLE_0)); (&raw mut (*this).f_).write(( * f ) ); } pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1__ >, ) { let f = (f.as_ptr() as *mut std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1__ ); std___cpp2rust_callable_base_int__int_::constructor_1(&raw mut (*this).__base) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_::__VTABLE_0)); (&raw mut (*this).f_).write(( * f ) ); } pub unsafe fn call ( this: LvalueRef<Self> , mut args : i32 , ) -> i32 { let this = (this.as_ptr() as *mut std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_ ); { return std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1__ :: operator_call_2_int ( LvalueRef::bind(&raw mut ( * this ) . f_ ) , RvalueRef ::bind ( & mut args ) , ) ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn clone ( this: LvalueRef<Const<Self>> , ) -> *mut std___cpp2rust_callable_base_int__int_ { let this = (this.as_ptr() as *const std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_ ); return (base_ptr!({ let __p: *mut std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_  = Box::leak(Box::new(<std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_ >::zero_init())); std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_::constructor_1(__p, LvalueRef::bind(& ( * this ) . f_ )) ;
__p } , __base) as *mut std___cpp2rust_callable_base_int__int_ ) ;
} pub unsafe fn type_ ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_type_info >> { let this = (this.as_ptr() as *const std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_ ); return LvalueRef ::bind ( ((type_info_of_13 ( c"St15__cpp2rust_bindIPFiiiEJiSt22__cpp2rust_placeholderILi1EEEE" .as_ptr() , ) ).as_ptr() as *const std_type_info ) ) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_ >>, ) { let _a0 = (_a0.as_ptr() as *const std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_ ); std___cpp2rust_callable_base_int__int_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ ); } pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_ ); std___cpp2rust_callable_base_int__int_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
(&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable_std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1____int__int_::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: u8,
}
impl
    std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__
{
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<Const<std___cpp2rust_placeholder_2_>>,
        rest: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let first = (first.as_ptr() as *const std___cpp2rust_placeholder_2_);
        let rest = (rest.as_ptr() as *const std___cpp2rust_placeholder_1_);
        std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            LvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write((*first));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__
{
    pub __base: std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__,
    pub element: std___cpp2rust_placeholder_2_,
}
impl Upcast<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__> for std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__ { unsafe fn upcast(__p: *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__ ) -> *mut std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__ ) } }
impl Downcast<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__> for std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__ { unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__ ) -> *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__  { (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__, __base) as *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__ ) } }
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__ { unsafe fn upcast(__p: *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__ ) -> *mut std___cpp2rust_tuple_elements_2_  { (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_2_ ) } }
impl Downcast<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__> for std___cpp2rust_tuple_elements_2_ { unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_2_ ) -> *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__  { (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__, __base.__base) as *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__ ) } }
impl
    std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__
{
}
impl std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let first = (first.as_ptr() as *const std___cpp2rust_placeholder_1_);
        (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_2_>::default());
        (&raw mut (*this).element).write((*first));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__ {
    pub __base: std___cpp2rust_tuple_elements_2_,
    pub element: std___cpp2rust_placeholder_1_,
}
impl Upcast<std___cpp2rust_tuple_elements_2_>
    for std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__,
    ) -> *mut std___cpp2rust_tuple_elements_2_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_2_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__>
    for std___cpp2rust_tuple_elements_2_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2_,
    ) -> *mut std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__,
            __base
        ) as *mut std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__)
    }
}
impl std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__ {}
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
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<Const<std___cpp2rust_placeholder_2_>>,
        rest: RvalueRef<i32>,
    ) {
        let first = (first.as_ptr() as *const std___cpp2rust_placeholder_2_);
        let rest = (rest.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_1__int_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            RvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write((*first));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___int_ {
    pub __base: std___cpp2rust_tuple_elements_1__int_,
    pub element: std___cpp2rust_placeholder_2_,
}
impl Upcast<std___cpp2rust_tuple_elements_1__int_>
    for std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___int_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___int_,
    ) -> *mut std___cpp2rust_tuple_elements_1__int_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1__int_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___int_>
    for std___cpp2rust_tuple_elements_1__int_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_1__int_,
    ) -> *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___int_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___int_,
            __base
        ) as *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___int_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2_>
    for std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___int_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___int_,
    ) -> *mut std___cpp2rust_tuple_elements_2_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_2_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___int_>
    for std___cpp2rust_tuple_elements_2_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2_,
    ) -> *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___int_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___int_,
            __base.__base
        ) as *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___int_)
    }
}
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___int_ {}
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
impl std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
        rest: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let first = (first.as_ptr() as *mut i32);
        let rest = (rest.as_ptr() as *const std___cpp2rust_placeholder_1_);
        std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            LvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write((*first));
    }
}
impl std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let first = (first.as_ptr() as *mut i32);
        let rest = (rest.as_ptr() as *const std___cpp2rust_placeholder_1_);
        std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            LvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write((*first));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__ {
    pub __base: std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__,
    pub element: i32,
}
impl Upcast<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__>
    for std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__,
    ) -> *mut std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__ {
        (base_ptr!(__p, __base)
            as *mut std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__>
    for std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__,
    ) -> *mut std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__,
            __base
        ) as *mut std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2_>
    for std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__,
    ) -> *mut std___cpp2rust_tuple_elements_2_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_2_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__>
    for std___cpp2rust_tuple_elements_2_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__,
            __base.__base
        ) as *mut std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__)
    }
}
impl std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__ {}
impl std___cpp2rust_tuple_elements_0__std_reference_wrapper_int___std___cpp2rust_placeholder_1__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<*mut i32>,
        rest: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let first = (first.as_ptr() as *mut *mut i32);
        let rest = (rest.as_ptr() as *const std___cpp2rust_placeholder_1_);
        std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            LvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write((*first));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__std_reference_wrapper_int___std___cpp2rust_placeholder_1__
{
    pub __base: std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__,
    pub element: *mut i32,
}
impl Upcast<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__>
    for std___cpp2rust_tuple_elements_0__std_reference_wrapper_int___std___cpp2rust_placeholder_1__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__std_reference_wrapper_int___std___cpp2rust_placeholder_1__,
    ) -> *mut std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__ {
        (base_ptr!(__p, __base)
            as *mut std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__)
    }
}
impl
    Downcast<
        std___cpp2rust_tuple_elements_0__std_reference_wrapper_int___std___cpp2rust_placeholder_1__,
    > for std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__
{
    unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__ ) -> *mut std___cpp2rust_tuple_elements_0__std_reference_wrapper_int___std___cpp2rust_placeholder_1__{
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__std_reference_wrapper_int___std___cpp2rust_placeholder_1__, __base) as *mut std___cpp2rust_tuple_elements_0__std_reference_wrapper_int___std___cpp2rust_placeholder_1__ )
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2_>
    for std___cpp2rust_tuple_elements_0__std_reference_wrapper_int___std___cpp2rust_placeholder_1__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__std_reference_wrapper_int___std___cpp2rust_placeholder_1__,
    ) -> *mut std___cpp2rust_tuple_elements_2_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_2_)
    }
}
impl
    Downcast<
        std___cpp2rust_tuple_elements_0__std_reference_wrapper_int___std___cpp2rust_placeholder_1__,
    > for std___cpp2rust_tuple_elements_2_
{
    unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_2_ ) -> *mut std___cpp2rust_tuple_elements_0__std_reference_wrapper_int___std___cpp2rust_placeholder_1__{
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__std_reference_wrapper_int___std___cpp2rust_placeholder_1__, __base.__base) as *mut std___cpp2rust_tuple_elements_0__std_reference_wrapper_int___std___cpp2rust_placeholder_1__ )
    }
}
impl std___cpp2rust_tuple_elements_0__std_reference_wrapper_int___std___cpp2rust_placeholder_1__ {
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__std_reference_wrapper_int___std___cpp2rust_placeholder_1__ >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std_reference_wrapper_int___std___cpp2rust_placeholder_1__ );
        (&raw mut (*this).__base).write((*_a0).__base);
        (&raw mut (*this).element).write((*_a0).element);
    }
}
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
        rest: RvalueRef<i32>,
    ) {
        let first = (first.as_ptr() as *const std___cpp2rust_placeholder_1_);
        let rest = (rest.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_1__int_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            RvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write((*first));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___int_ {
    pub __base: std___cpp2rust_tuple_elements_1__int_,
    pub element: std___cpp2rust_placeholder_1_,
}
impl Upcast<std___cpp2rust_tuple_elements_1__int_>
    for std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___int_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___int_,
    ) -> *mut std___cpp2rust_tuple_elements_1__int_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1__int_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___int_>
    for std___cpp2rust_tuple_elements_1__int_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_1__int_,
    ) -> *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___int_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___int_,
            __base
        ) as *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___int_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2_>
    for std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___int_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___int_,
    ) -> *mut std___cpp2rust_tuple_elements_2_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_2_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___int_>
    for std___cpp2rust_tuple_elements_2_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2_,
    ) -> *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___int_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___int_,
            __base.__base
        ) as *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___int_)
    }
}
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___int_ {}
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ { pub unsafe fn constructor_2_1(this: *mut Self, mut tag: std___cpp2rust_elements_tag , first: RvalueRef<std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int_ >, rest: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, ) { let first = (first.as_ptr() as *mut std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int_ ); let rest = (rest.as_ptr() as *const std___cpp2rust_placeholder_1_ ); std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__::constructor_2_1(&raw mut (*this).__base, tag , LvalueRef::bind(rest )) ;
(&raw mut (*this).element).write(( * first ) ); } }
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
pub struct std___cpp2rust_tuple_elements_0__std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__
{
    pub __base: std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__,
    pub element: std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int_,
}
impl Upcast<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__> for std___cpp2rust_tuple_elements_0__std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ { unsafe fn upcast(__p: *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ ) -> *mut std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__ ) } }
impl Downcast<std___cpp2rust_tuple_elements_0__std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__> for std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__ { unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__ ) -> *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__  { (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__, __base) as *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ ) } }
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_0__std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ { unsafe fn upcast(__p: *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ ) -> *mut std___cpp2rust_tuple_elements_2_  { (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_2_ ) } }
impl Downcast<std___cpp2rust_tuple_elements_0__std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__> for std___cpp2rust_tuple_elements_2_ { unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_2_ ) -> *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__  { (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__, __base.__base) as *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ ) } }
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ { }
impl std___cpp2rust_tuple_elements_0__std_basic_string_char___std___cpp2rust_placeholder_1__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<Vec<libc::c_char>>,
        rest: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let first = (first.as_ptr() as *mut Vec<libc::c_char>);
        let rest = (rest.as_ptr() as *const std___cpp2rust_placeholder_1_);
        std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            LvalueRef::bind(rest),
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
pub struct std___cpp2rust_tuple_elements_0__std_basic_string_char___std___cpp2rust_placeholder_1__ {
    pub __base: std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__,
    pub element: Vec<libc::c_char>,
}
impl Upcast<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__>
    for std___cpp2rust_tuple_elements_0__std_basic_string_char___std___cpp2rust_placeholder_1__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__std_basic_string_char___std___cpp2rust_placeholder_1__,
    ) -> *mut std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__ {
        (base_ptr!(__p, __base)
            as *mut std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__)
    }
}
impl
    Downcast<
        std___cpp2rust_tuple_elements_0__std_basic_string_char___std___cpp2rust_placeholder_1__,
    > for std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__,
    ) -> *mut std___cpp2rust_tuple_elements_0__std_basic_string_char___std___cpp2rust_placeholder_1__
    {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__std_basic_string_char___std___cpp2rust_placeholder_1__, __base) as *mut std___cpp2rust_tuple_elements_0__std_basic_string_char___std___cpp2rust_placeholder_1__ )
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2_>
    for std___cpp2rust_tuple_elements_0__std_basic_string_char___std___cpp2rust_placeholder_1__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__std_basic_string_char___std___cpp2rust_placeholder_1__,
    ) -> *mut std___cpp2rust_tuple_elements_2_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_2_)
    }
}
impl
    Downcast<
        std___cpp2rust_tuple_elements_0__std_basic_string_char___std___cpp2rust_placeholder_1__,
    > for std___cpp2rust_tuple_elements_2_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2_,
    ) -> *mut std___cpp2rust_tuple_elements_0__std_basic_string_char___std___cpp2rust_placeholder_1__
    {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__std_basic_string_char___std___cpp2rust_placeholder_1__, __base.__base) as *mut std___cpp2rust_tuple_elements_0__std_basic_string_char___std___cpp2rust_placeholder_1__ )
    }
}
impl std___cpp2rust_tuple_elements_0__std_basic_string_char___std___cpp2rust_placeholder_1__ {
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<
            std___cpp2rust_tuple_elements_0__std_basic_string_char___std___cpp2rust_placeholder_1__,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std_basic_string_char___std___cpp2rust_placeholder_1__ );
        (&raw mut (*this).__base).write((*_a0).__base);
        (&raw mut (*this).element).write(std::mem::replace((&mut (*_a0).element), vec![0]));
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_indices_0__1_ {
    __empty: u8,
}
pub unsafe fn __cpp2rust_element_14(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__ >,
) -> LvalueRef<std___cpp2rust_placeholder_2_> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__ );
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_15(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__>,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let elements =
        (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_16(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___int_>,
) -> LvalueRef<std___cpp2rust_placeholder_2_> {
    let elements = (elements.as_ptr()
        as *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___int_);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_17(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_>,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__int_);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_18(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__>,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr()
        as *mut std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_19(
    elements: LvalueRef<
        std___cpp2rust_tuple_elements_0__std_reference_wrapper_int___std___cpp2rust_placeholder_1__,
    >,
) -> LvalueRef<*mut i32> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std_reference_wrapper_int___std___cpp2rust_placeholder_1__ );
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_20(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ >,
) -> LvalueRef<std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int_> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ );
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_21(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___int_>,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let elements = (elements.as_ptr()
        as *mut std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___int_);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_22(
    elements: LvalueRef<
        std___cpp2rust_tuple_elements_0__std_basic_string_char___std___cpp2rust_placeholder_1__,
    >,
) -> LvalueRef<Vec<libc::c_char>> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std_basic_string_char___std___cpp2rust_placeholder_1__ );
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_23(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__>>,
) -> LvalueRef<Const<std___cpp2rust_placeholder_1_>> {
    let elements = (elements.as_ptr()
        as *const std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__);
    return LvalueRef::bind(&(*elements).element);
}
pub unsafe fn __cpp2rust_element_24(
    elements: LvalueRef<
        Const<std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__>,
    >,
) -> LvalueRef<Const<i32>> {
    let elements = (elements.as_ptr()
        as *const std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__);
    return LvalueRef::bind(&(*elements).element);
}
impl std_tuple_std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        values_0: LvalueRef<Const<std___cpp2rust_placeholder_2_>>,
        values_1: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let values_0 = (values_0.as_ptr() as *const std___cpp2rust_placeholder_2_);
        let values_1 = (values_1.as_ptr() as *const std___cpp2rust_placeholder_1_);
        std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__::constructor_2_1(&raw mut (*this).__elements, <std___cpp2rust_elements_tag >::default() , LvalueRef::bind(values_0 ), LvalueRef::bind(values_1 )) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__ { pub __elements : std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__ , }
impl std_tuple_std___cpp2rust_placeholder_2___int_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: LvalueRef<Const<std___cpp2rust_placeholder_2_>>,
        values_1: RvalueRef<i32>,
    ) {
        let values_0 = (values_0.as_ptr() as *const std___cpp2rust_placeholder_2_);
        let values_1 = (values_1.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___int_::constructor_2_1(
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
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_std___cpp2rust_placeholder_2___int_ {
    pub __elements: std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_2___int_,
}
impl std_tuple_int__std___cpp2rust_placeholder_1__ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: LvalueRef<i32>,
        values_1: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let values_0 = (values_0.as_ptr() as *mut i32);
        let values_1 = (values_1.as_ptr() as *const std___cpp2rust_placeholder_1_);
        std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind(values_0),
            LvalueRef::bind(values_1),
        );
    }
}
impl std_tuple_int__std___cpp2rust_placeholder_1__ {
    pub unsafe fn constructor_3_2(
        this: *mut Self,
        values_0: RvalueRef<i32>,
        values_1: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let values_0 = (values_0.as_ptr() as *mut i32);
        let values_1 = (values_1.as_ptr() as *const std___cpp2rust_placeholder_1_);
        std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__::constructor_2_2(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind(values_0),
            LvalueRef::bind(values_1),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_int__std___cpp2rust_placeholder_1__ {
    pub __elements: std___cpp2rust_tuple_elements_0__int__std___cpp2rust_placeholder_1__,
}
impl std_tuple_int__std___cpp2rust_placeholder_1__ {
    unsafe fn __assign_28_int_struct_std___cpp2rust_placeholder_1__0_1(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_tuple_int__std___cpp2rust_placeholder_1__>>,
        mut _a1: std___cpp2rust_indices_0__1_,
    ) {
        let this = (this.as_ptr() as *mut std_tuple_int__std___cpp2rust_placeholder_1__);
        let other = (other.as_ptr() as *const std_tuple_int__std___cpp2rust_placeholder_1__);
        {
            (*((__cpp2rust_element_18(LvalueRef::bind(&mut (*this).__elements))).as_ptr()
                as *mut i32)) = (*((__cpp2rust_element_24(LvalueRef::bind(&(*other).__elements)))
                .as_ptr() as *const i32));
            (*((__cpp2rust_element_15(LvalueRef::bind(&mut (*this).__elements.__base))).as_ptr()
                as *mut std___cpp2rust_placeholder_1_)) =
                (*((__cpp2rust_element_23(LvalueRef::bind(&(*other).__elements.__base))).as_ptr()
                    as *const std___cpp2rust_placeholder_1_))
        };
    }
    unsafe fn __assign_moved_29_int_struct_std___cpp2rust_placeholder_1__0_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_tuple_int__std___cpp2rust_placeholder_1__>,
        mut _a1: std___cpp2rust_indices_0__1_,
    ) {
        let this = (this.as_ptr() as *mut std_tuple_int__std___cpp2rust_placeholder_1__);
        let other = (other.as_ptr() as *mut std_tuple_int__std___cpp2rust_placeholder_1__);
        {
            (*((__cpp2rust_element_18(LvalueRef::bind(&mut (*this).__elements))).as_ptr()
                as *mut i32)) =
                (*((__cpp2rust_element_18(LvalueRef::bind(&mut (*other).__elements))).as_ptr()
                    as *mut i32));
            (*((__cpp2rust_element_15(LvalueRef::bind(&mut (*this).__elements.__base))).as_ptr()
                as *mut std___cpp2rust_placeholder_1_)) =
                (*((__cpp2rust_element_15(LvalueRef::bind(&mut (*other).__elements.__base)))
                    .as_ptr() as *mut std___cpp2rust_placeholder_1_))
        };
    }
}
impl CopyAssignable for std_tuple_int__std___cpp2rust_placeholder_1__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_tuple_int__std___cpp2rust_placeholder_1__>>,
    ) -> LvalueRef<std_tuple_int__std___cpp2rust_placeholder_1__> {
        let this = (this.as_ptr() as *mut std_tuple_int__std___cpp2rust_placeholder_1__);
        let other = (other.as_ptr() as *const std_tuple_int__std___cpp2rust_placeholder_1__);
        std_tuple_int__std___cpp2rust_placeholder_1__::__assign_28_int_struct_std___cpp2rust_placeholder_1__0_1 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , <std___cpp2rust_indices_0__1_ >::default() , ) ;
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_tuple_int__std___cpp2rust_placeholder_1__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_tuple_int__std___cpp2rust_placeholder_1__>,
    ) -> LvalueRef<std_tuple_int__std___cpp2rust_placeholder_1__> {
        let this = (this.as_ptr() as *mut std_tuple_int__std___cpp2rust_placeholder_1__);
        let other = (other.as_ptr() as *mut std_tuple_int__std___cpp2rust_placeholder_1__);
        std_tuple_int__std___cpp2rust_placeholder_1__::__assign_moved_29_int_struct_std___cpp2rust_placeholder_1__0_1 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , <std___cpp2rust_indices_0__1_ >::default() , ) ;
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_tuple_std_reference_wrapper_int___std___cpp2rust_placeholder_1__ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: RvalueRef<*mut i32>,
        values_1: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let values_0 = (values_0.as_ptr() as *mut *mut i32);
        let values_1 = (values_1.as_ptr() as *const std___cpp2rust_placeholder_1_);
        std___cpp2rust_tuple_elements_0__std_reference_wrapper_int___std___cpp2rust_placeholder_1__::constructor_2_1(&raw mut (*this).__elements, <std___cpp2rust_elements_tag >::default() , RvalueRef::bind(values_0 ), LvalueRef::bind(values_1 )) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_std_reference_wrapper_int___std___cpp2rust_placeholder_1__ {
    pub __elements:
        std___cpp2rust_tuple_elements_0__std_reference_wrapper_int___std___cpp2rust_placeholder_1__,
}
impl std_tuple_std_reference_wrapper_int___std___cpp2rust_placeholder_1__ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std_tuple_std_reference_wrapper_int___std___cpp2rust_placeholder_1__>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std_tuple_std_reference_wrapper_int___std___cpp2rust_placeholder_1__);
        std___cpp2rust_tuple_elements_0__std_reference_wrapper_int___std___cpp2rust_placeholder_1__::constructor_7(&raw mut (*this).__elements, RvalueRef::bind(& mut ( * _a0 ) . __elements )) ;
    }
}
impl std_tuple_std___cpp2rust_placeholder_1___int_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
        values_1: RvalueRef<i32>,
    ) {
        let values_0 = (values_0.as_ptr() as *const std___cpp2rust_placeholder_1_);
        let values_1 = (values_1.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___int_::constructor_2_1(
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
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_std___cpp2rust_placeholder_1___int_ {
    pub __elements: std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1___int_,
}
impl std_tuple_std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ { pub unsafe fn constructor_3_1(this: *mut Self, values_0: RvalueRef<std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int_ >, values_1: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, ) { let values_0 = (values_0.as_ptr() as *mut std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int_ ); let values_1 = (values_1.as_ptr() as *const std___cpp2rust_placeholder_1_ ); std___cpp2rust_tuple_elements_0__std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__::constructor_2_1(&raw mut (*this).__elements, <std___cpp2rust_elements_tag >::default() , RvalueRef::bind(values_0 ), LvalueRef::bind(values_1 )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ { pub __elements : std___cpp2rust_tuple_elements_0__std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ , }
impl std_tuple_std_basic_string_char___std___cpp2rust_placeholder_1__ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: LvalueRef<Vec<libc::c_char>>,
        values_1: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let values_0 = (values_0.as_ptr() as *mut Vec<libc::c_char>);
        let values_1 = (values_1.as_ptr() as *const std___cpp2rust_placeholder_1_);
        std___cpp2rust_tuple_elements_0__std_basic_string_char___std___cpp2rust_placeholder_1__::constructor_2_1(&raw mut (*this).__elements, <std___cpp2rust_elements_tag >::default() , LvalueRef::bind(values_0 ), LvalueRef::bind(values_1 )) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible)]
pub struct std_tuple_std_basic_string_char___std___cpp2rust_placeholder_1__ {
    pub __elements:
        std___cpp2rust_tuple_elements_0__std_basic_string_char___std___cpp2rust_placeholder_1__,
}
impl std_tuple_std_basic_string_char___std___cpp2rust_placeholder_1__ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std_tuple_std_basic_string_char___std___cpp2rust_placeholder_1__>,
    ) {
        let _a0 =
            (_a0.as_ptr() as *mut std_tuple_std_basic_string_char___std___cpp2rust_placeholder_1__);
        std___cpp2rust_tuple_elements_0__std_basic_string_char___std___cpp2rust_placeholder_1__::constructor_7(&raw mut (*this).__elements, RvalueRef::bind(& mut ( * _a0 ) . __elements )) ;
    }
}
pub unsafe fn get_25(
    t: LvalueRef<std_tuple_std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__>,
) -> LvalueRef<std___cpp2rust_placeholder_2_> {
    let t = (t.as_ptr()
        as *mut std_tuple_std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__);
    return LvalueRef::bind(
        ((__cpp2rust_element_14(LvalueRef::bind(&mut (*t).__elements))).as_ptr()
            as *mut std___cpp2rust_placeholder_2_),
    );
}
pub unsafe fn get_26(
    t: LvalueRef<std_tuple_std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__>,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let t = (t.as_ptr()
        as *mut std_tuple_std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__);
    return LvalueRef::bind(
        ((__cpp2rust_element_15(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr()
            as *mut std___cpp2rust_placeholder_1_),
    );
}
pub unsafe fn get_27(
    t: LvalueRef<std_tuple_std___cpp2rust_placeholder_2___int_>,
) -> LvalueRef<std___cpp2rust_placeholder_2_> {
    let t = (t.as_ptr() as *mut std_tuple_std___cpp2rust_placeholder_2___int_);
    return LvalueRef::bind(
        ((__cpp2rust_element_16(LvalueRef::bind(&mut (*t).__elements))).as_ptr()
            as *mut std___cpp2rust_placeholder_2_),
    );
}
pub unsafe fn get_28(
    t: LvalueRef<std_tuple_std___cpp2rust_placeholder_2___int_>,
) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_std___cpp2rust_placeholder_2___int_);
    return LvalueRef::bind(
        ((__cpp2rust_element_17(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr()
            as *mut i32),
    );
}
pub unsafe fn get_29(
    t: LvalueRef<std_tuple_int__std___cpp2rust_placeholder_1__>,
) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int__std___cpp2rust_placeholder_1__);
    return LvalueRef::bind(
        ((__cpp2rust_element_18(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32),
    );
}
pub unsafe fn get_30(
    t: LvalueRef<std_tuple_int__std___cpp2rust_placeholder_1__>,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let t = (t.as_ptr() as *mut std_tuple_int__std___cpp2rust_placeholder_1__);
    return LvalueRef::bind(
        ((__cpp2rust_element_15(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr()
            as *mut std___cpp2rust_placeholder_1_),
    );
}
pub unsafe fn get_31(
    t: LvalueRef<std_tuple_std_reference_wrapper_int___std___cpp2rust_placeholder_1__>,
) -> LvalueRef<*mut i32> {
    let t =
        (t.as_ptr() as *mut std_tuple_std_reference_wrapper_int___std___cpp2rust_placeholder_1__);
    return LvalueRef::bind(
        ((__cpp2rust_element_19(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut *mut i32),
    );
}
pub unsafe fn get_32(
    t: LvalueRef<std_tuple_std_reference_wrapper_int___std___cpp2rust_placeholder_1__>,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let t =
        (t.as_ptr() as *mut std_tuple_std_reference_wrapper_int___std___cpp2rust_placeholder_1__);
    return LvalueRef::bind(
        ((__cpp2rust_element_15(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr()
            as *mut std___cpp2rust_placeholder_1_),
    );
}
pub unsafe fn get_33(
    t: LvalueRef<std_tuple_std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ >,
) -> LvalueRef<std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int_> {
    let t = (t.as_ptr() as *mut std_tuple_std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ );
    return LvalueRef::bind(
        ((__cpp2rust_element_20(LvalueRef::bind(&mut (*t).__elements))).as_ptr()
            as *mut std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int_),
    );
}
pub unsafe fn get_34(
    t: LvalueRef<std_tuple_std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ >,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let t = (t.as_ptr() as *mut std_tuple_std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ );
    return LvalueRef::bind(
        ((__cpp2rust_element_15(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr()
            as *mut std___cpp2rust_placeholder_1_),
    );
}
pub unsafe fn get_35(
    t: LvalueRef<std_tuple_std___cpp2rust_placeholder_1___int_>,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let t = (t.as_ptr() as *mut std_tuple_std___cpp2rust_placeholder_1___int_);
    return LvalueRef::bind(
        ((__cpp2rust_element_21(LvalueRef::bind(&mut (*t).__elements))).as_ptr()
            as *mut std___cpp2rust_placeholder_1_),
    );
}
pub unsafe fn get_36(
    t: LvalueRef<std_tuple_std___cpp2rust_placeholder_1___int_>,
) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_std___cpp2rust_placeholder_1___int_);
    return LvalueRef::bind(
        ((__cpp2rust_element_17(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr()
            as *mut i32),
    );
}
pub unsafe fn get_37(
    t: LvalueRef<std_tuple_std_basic_string_char___std___cpp2rust_placeholder_1__>,
) -> LvalueRef<Vec<libc::c_char>> {
    let t = (t.as_ptr() as *mut std_tuple_std_basic_string_char___std___cpp2rust_placeholder_1__);
    return LvalueRef::bind(
        ((__cpp2rust_element_22(LvalueRef::bind(&mut (*t).__elements))).as_ptr()
            as *mut Vec<libc::c_char>),
    );
}
pub unsafe fn get_38(
    t: LvalueRef<std_tuple_std_basic_string_char___std___cpp2rust_placeholder_1__>,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let t = (t.as_ptr() as *mut std_tuple_std_basic_string_char___std___cpp2rust_placeholder_1__);
    return LvalueRef::bind(
        ((__cpp2rust_element_15(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr()
            as *mut std___cpp2rust_placeholder_1_),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_placeholder_1_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_placeholder_2_ {
    __empty: u8,
}
pub static mut _1_39: libcc2rs::LazyStatic<std___cpp2rust_placeholder_1_> =
    libcc2rs::LazyStatic::new(|| unsafe { <std___cpp2rust_placeholder_1_>::default() });
pub static mut _2_40: libcc2rs::LazyStatic<std___cpp2rust_placeholder_2_> =
    libcc2rs::LazyStatic::new(|| unsafe { <std___cpp2rust_placeholder_2_>::default() });
impl std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__ { pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: std___cpp2rust_elements_tag , f: Option<unsafe fn(i32 ,i32 ,) -> i32 > , bound_2: LvalueRef<Const<std___cpp2rust_placeholder_2_ >>, bound_3: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, ) { let bound_2 = (bound_2.as_ptr() as *const std___cpp2rust_placeholder_2_ ); let bound_3 = (bound_3.as_ptr() as *const std___cpp2rust_placeholder_1_ ); (&raw mut (*this).f_).write(f ); std_tuple_std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__::constructor_2_1(&raw mut (*this).bound_, LvalueRef::bind(bound_2 ), LvalueRef::bind(bound_3 )) ;
} }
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
pub struct std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__
{
    f_: Option<unsafe fn(i32, i32) -> i32>,
    bound_: std_tuple_std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__,
}
impl std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__ { pub unsafe fn operator_call_2_int_int ( this: LvalueRef<Self> , args_0: RvalueRef<i32 >, args_1: RvalueRef<i32 >, ) -> i32 { let this = (this.as_ptr() as *mut std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__ ); let args_0 = (args_0.as_ptr() as *mut i32 ); let args_1 = (args_1.as_ptr() as *mut i32 ); return ( { let _args_1: *mut i32  = args_0 ; let _args_2: *mut i32  = args_1 ; std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__::__call_4_0_1_int_int ( LvalueRef::bind(this ) , <std___cpp2rust_indices_0__1_ >::default() , RvalueRef ::bind ( _args_1 ) , RvalueRef ::bind ( _args_2 ) , ) } ) ;
} unsafe fn __call_4_0_1_int_int ( this: LvalueRef<Self> , mut _a0 : std___cpp2rust_indices_0__1_ , args_1: RvalueRef<i32 >, args_2: RvalueRef<i32 >, ) -> i32 { let this = (this.as_ptr() as *mut std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__ ); let args_1 = (args_1.as_ptr() as *mut i32 ); let args_2 = (args_2.as_ptr() as *mut i32 ); return ( { let _f: *mut Option<unsafe fn(i32 ,i32 ,) -> i32 >  = & mut ( ( * this ) . f_ ) ; let _args_1: *mut i32  = ((( { let _args_1: *mut i32  = args_1 ; let _args_2: *mut i32  = args_2 ; std___cpp2rust_bound_std___cpp2rust_placeholder_2___void_::get_1_int_int ( LvalueRef ::bind ( ((get_25 ( LvalueRef ::bind ( & mut ( * this ) . bound_ ) , ) ).as_ptr() as *mut std___cpp2rust_placeholder_2_ ) ) , RvalueRef ::bind ( _args_1 ) , RvalueRef ::bind ( _args_2 ) , ) } ) ).as_ptr() as *mut i32 ) ; let _args_2: *mut i32  = ((( { let _args_1: *mut i32  = args_1 ; let _args_2: *mut i32  = args_2 ; std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_::get_1_int_int ( LvalueRef ::bind ( ((get_26 ( LvalueRef ::bind ( & mut ( * this ) . bound_ ) , ) ).as_ptr() as *mut std___cpp2rust_placeholder_1_ ) ) , RvalueRef ::bind ( _args_1 ) , RvalueRef ::bind ( _args_2 ) , ) } ) ).as_ptr() as *mut i32 ) ; __invoke_3 ( LvalueRef ::bind ( _f ) , RvalueRef ::bind ( _args_1 ) , RvalueRef ::bind ( _args_2 ) , ) } ) ;
} }
impl std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_2___int_ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        f: Option<unsafe fn(i32, i32) -> i32>,
        bound_2: LvalueRef<Const<std___cpp2rust_placeholder_2_>>,
        bound_3: RvalueRef<i32>,
    ) {
        let bound_2 = (bound_2.as_ptr() as *const std___cpp2rust_placeholder_2_);
        let bound_3 = (bound_3.as_ptr() as *mut i32);
        (&raw mut (*this).f_).write(f);
        std_tuple_std___cpp2rust_placeholder_2___int_::constructor_3_1(
            &raw mut (*this).bound_,
            LvalueRef::bind(bound_2),
            RvalueRef::bind(bound_3),
        );
    }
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
pub struct std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_2___int_ {
    f_: Option<unsafe fn(i32, i32) -> i32>,
    bound_: std_tuple_std___cpp2rust_placeholder_2___int_,
}
impl std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_2___int_ {
    pub unsafe fn operator_call_2_int_int(
        this: LvalueRef<Self>,
        args_0: RvalueRef<i32>,
        args_1: RvalueRef<i32>,
    ) -> i32 {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_2___int_);
        let args_0 = (args_0.as_ptr() as *mut i32);
        let args_1 = (args_1.as_ptr() as *mut i32);
        return ({
            let _args_1: *mut i32 = args_0;
            let _args_2: *mut i32 = args_1;
            std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_2___int_::__call_4_0_1_int_int ( LvalueRef::bind(this ) , <std___cpp2rust_indices_0__1_ >::default() , RvalueRef ::bind ( _args_1 ) , RvalueRef ::bind ( _args_2 ) , )
        });
    }
    unsafe fn __call_4_0_1_int_int(
        this: LvalueRef<Self>,
        mut _a0: std___cpp2rust_indices_0__1_,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) -> i32 {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_2___int_);
        let args_1 = (args_1.as_ptr() as *mut i32);
        let args_2 = (args_2.as_ptr() as *mut i32);
        return ({
            let _f: *mut Option<unsafe fn(i32, i32) -> i32> = &mut ((*this).f_);
            let _args_1: *mut i32 = (({
                let _args_1: *mut i32 = args_1;
                let _args_2: *mut i32 = args_2;
                std___cpp2rust_bound_std___cpp2rust_placeholder_2___void_::get_1_int_int(
                    LvalueRef::bind(
                        ((get_27(LvalueRef::bind(&mut (*this).bound_))).as_ptr()
                            as *mut std___cpp2rust_placeholder_2_),
                    ),
                    RvalueRef::bind(_args_1),
                    RvalueRef::bind(_args_2),
                )
            })
            .as_ptr() as *mut i32);
            let _args_2: *mut i32 = (({
                let _arg1: *mut i32 = args_1;
                let _arg2: *mut i32 = args_2;
                std___cpp2rust_bound_int__void_::get_1_int_int(
                    LvalueRef::bind(
                        ((get_28(LvalueRef::bind(&mut (*this).bound_))).as_ptr() as *mut i32),
                    ),
                    RvalueRef::bind(_arg1),
                    RvalueRef::bind(_arg2),
                )
            })
            .as_ptr() as *mut i32);
            __invoke_4(
                LvalueRef::bind(_f),
                RvalueRef::bind(_args_1),
                LvalueRef::bind(_args_2),
            )
        });
    }
}
impl
    std___cpp2rust_bind__lambda_at_functional_bind_cpp_17_25___int__std___cpp2rust_placeholder_1__
{
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        f: RvalueRef<FnPtr<fn(LvalueRef<i32>, i32) -> i32>>,
        bound_2: LvalueRef<i32>,
        bound_3: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let f = (f.as_ptr() as *mut FnPtr<fn(LvalueRef<i32>, i32) -> i32>);
        let bound_2 = (bound_2.as_ptr() as *mut i32);
        let bound_3 = (bound_3.as_ptr() as *const std___cpp2rust_placeholder_1_);
        (&raw mut (*this).f_).write((*f).move_from());
        std_tuple_int__std___cpp2rust_placeholder_1__::constructor_3_1(
            &raw mut (*this).bound_,
            LvalueRef::bind(bound_2),
            LvalueRef::bind(bound_3),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
pub struct std___cpp2rust_bind__lambda_at_functional_bind_cpp_17_25___int__std___cpp2rust_placeholder_1__
{
    f_: FnPtr<fn(LvalueRef<i32>, i32) -> i32>,
    bound_: std_tuple_int__std___cpp2rust_placeholder_1__,
}
impl
    std___cpp2rust_bind__lambda_at_functional_bind_cpp_17_25___int__std___cpp2rust_placeholder_1__
{
    pub unsafe fn operator_call_2_int(this: LvalueRef<Self>, args: RvalueRef<i32>) -> i32 {
        let this = (this.as_ptr() as *mut std___cpp2rust_bind__lambda_at_functional_bind_cpp_17_25___int__std___cpp2rust_placeholder_1__ );
        let args = (args.as_ptr() as *mut i32);
        return std___cpp2rust_bind__lambda_at_functional_bind_cpp_17_25___int__std___cpp2rust_placeholder_1__::__call_4_0_1_int ( LvalueRef::bind(this ) , <std___cpp2rust_indices_0__1_ >::default() , RvalueRef ::bind ( args ) , ) ;
    }
    unsafe fn __call_4_0_1_int(
        this: LvalueRef<Self>,
        mut _a0: std___cpp2rust_indices_0__1_,
        args: RvalueRef<i32>,
    ) -> i32 {
        let this = (this.as_ptr() as *mut std___cpp2rust_bind__lambda_at_functional_bind_cpp_17_25___int__std___cpp2rust_placeholder_1__ );
        let args = (args.as_ptr() as *mut i32);
        return ({
            let _f: *mut FnPtr<fn(LvalueRef<i32>, i32) -> i32> = &mut (*this).f_;
            let _args_1: *mut i32 = ((std___cpp2rust_bound_int__void_::get_1_int(
                LvalueRef::bind(
                    ((get_29(LvalueRef::bind(&mut (*this).bound_))).as_ptr() as *mut i32),
                ),
                RvalueRef::bind(args),
            ))
            .as_ptr() as *mut i32);
            let _args_2: *mut i32 =
                ((std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_::get_1_int(
                    LvalueRef::bind(
                        ((get_30(LvalueRef::bind(&mut (*this).bound_))).as_ptr()
                            as *mut std___cpp2rust_placeholder_1_),
                    ),
                    RvalueRef::bind(args),
                ))
                .as_ptr() as *mut i32);
            __invoke_5(
                LvalueRef::bind(_f),
                LvalueRef::bind(_args_1),
                RvalueRef::bind(_args_2),
            )
        });
    }
}
impl std___cpp2rust_bind__lambda_at_functional_bind_cpp_20_17___std_reference_wrapper_int___std___cpp2rust_placeholder_1__ { pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: std___cpp2rust_elements_tag , f: RvalueRef<FnPtr<fn(LvalueRef<i32 >,i32 ,) -> i32 > >, bound_2: RvalueRef<*mut i32 >, bound_3: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, ) { let f = (f.as_ptr() as *mut FnPtr<fn(LvalueRef<i32 >,i32 ,) -> i32 > ); let bound_2 = (bound_2.as_ptr() as *mut *mut i32 ); let bound_3 = (bound_3.as_ptr() as *const std___cpp2rust_placeholder_1_ ); (&raw mut (*this).f_).write(( * f ) .move_from() ); std_tuple_std_reference_wrapper_int___std___cpp2rust_placeholder_1__::constructor_3_1(&raw mut (*this).bound_, RvalueRef::bind(bound_2 ), LvalueRef::bind(bound_3 )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
pub struct std___cpp2rust_bind__lambda_at_functional_bind_cpp_20_17___std_reference_wrapper_int___std___cpp2rust_placeholder_1__
{
    f_: FnPtr<fn(LvalueRef<i32>, i32) -> i32>,
    bound_: std_tuple_std_reference_wrapper_int___std___cpp2rust_placeholder_1__,
}
impl std___cpp2rust_bind__lambda_at_functional_bind_cpp_20_17___std_reference_wrapper_int___std___cpp2rust_placeholder_1__ { pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___cpp2rust_bind__lambda_at_functional_bind_cpp_20_17___std_reference_wrapper_int___std___cpp2rust_placeholder_1__ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_bind__lambda_at_functional_bind_cpp_20_17___std_reference_wrapper_int___std___cpp2rust_placeholder_1__ ); (&raw mut (*this).f_).write(( * _a0 ) . f_ .move_from() ); std_tuple_std_reference_wrapper_int___std___cpp2rust_placeholder_1__::constructor_5(&raw mut (*this).bound_, RvalueRef::bind(& mut ( * _a0 ) . bound_ )) ;
} pub unsafe fn operator_call_2_int ( this: LvalueRef<Self> , args: RvalueRef<i32 >, ) -> i32 { let this = (this.as_ptr() as *mut std___cpp2rust_bind__lambda_at_functional_bind_cpp_20_17___std_reference_wrapper_int___std___cpp2rust_placeholder_1__ ); let args = (args.as_ptr() as *mut i32 ); return std___cpp2rust_bind__lambda_at_functional_bind_cpp_20_17___std_reference_wrapper_int___std___cpp2rust_placeholder_1__::__call_4_0_1_int ( LvalueRef::bind(this ) , <std___cpp2rust_indices_0__1_ >::default() , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __call_4_0_1_int ( this: LvalueRef<Self> , mut _a0 : std___cpp2rust_indices_0__1_ , args: RvalueRef<i32 >, ) -> i32 { let this = (this.as_ptr() as *mut std___cpp2rust_bind__lambda_at_functional_bind_cpp_20_17___std_reference_wrapper_int___std___cpp2rust_placeholder_1__ ); let args = (args.as_ptr() as *mut i32 ); return ( { let _f: *mut FnPtr<fn(LvalueRef<i32 >,i32 ,) -> i32 >  = & mut ( * this ) . f_ ; let _args_1: *mut i32  = ((std___cpp2rust_bound_std_reference_wrapper_int___void_::get_1_int ( LvalueRef ::bind ( ((get_31 ( LvalueRef ::bind ( & mut ( * this ) . bound_ ) , ) ).as_ptr() as *mut *mut i32 ) ) , RvalueRef ::bind ( args ) , ) ).as_ptr() as *mut i32 ) ; let _args_2: *mut i32  = ((std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_::get_1_int ( LvalueRef ::bind ( ((get_32 ( LvalueRef ::bind ( & mut ( * this ) . bound_ ) , ) ).as_ptr() as *mut std___cpp2rust_placeholder_1_ ) ) , RvalueRef ::bind ( args ) , ) ).as_ptr() as *mut i32 ) ; __invoke_6 ( LvalueRef ::bind ( _f ) , LvalueRef ::bind ( _args_1 ) , RvalueRef ::bind ( _args_2 ) , ) } ) ;
} }
impl std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int_ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        f: Option<unsafe fn(i32, i32) -> i32>,
        bound_2: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
        bound_3: RvalueRef<i32>,
    ) {
        let bound_2 = (bound_2.as_ptr() as *const std___cpp2rust_placeholder_1_);
        let bound_3 = (bound_3.as_ptr() as *mut i32);
        (&raw mut (*this).f_).write(f);
        std_tuple_std___cpp2rust_placeholder_1___int_::constructor_3_1(
            &raw mut (*this).bound_,
            LvalueRef::bind(bound_2),
            RvalueRef::bind(bound_3),
        );
    }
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
pub struct std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int_ {
    f_: Option<unsafe fn(i32, i32) -> i32>,
    bound_: std_tuple_std___cpp2rust_placeholder_1___int_,
}
impl std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int_ {
    pub unsafe fn operator_call_2_int_ref(this: LvalueRef<Self>, args: LvalueRef<i32>) -> i32 {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int_);
        let args = (args.as_ptr() as *mut i32);
        return std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int_::__call_4_0_1_int_ref ( LvalueRef::bind(this ) , <std___cpp2rust_indices_0__1_ >::default() , LvalueRef ::bind ( args ) , ) ;
    }
    unsafe fn __call_4_0_1_int_ref(
        this: LvalueRef<Self>,
        mut _a0: std___cpp2rust_indices_0__1_,
        args: LvalueRef<i32>,
    ) -> i32 {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int_);
        let args = (args.as_ptr() as *mut i32);
        return ({
            let _f: *mut Option<unsafe fn(i32, i32) -> i32> = &mut ((*this).f_);
            let _args_1: *mut i32 =
                ((std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_::get_1_int_ref(
                    LvalueRef::bind(
                        ((get_35(LvalueRef::bind(&mut (*this).bound_))).as_ptr()
                            as *mut std___cpp2rust_placeholder_1_),
                    ),
                    LvalueRef::bind(args),
                ))
                .as_ptr() as *mut i32);
            let _args_2: *mut i32 = ((std___cpp2rust_bound_int__void_::get_1_int_ref(
                LvalueRef::bind(
                    ((get_36(LvalueRef::bind(&mut (*this).bound_))).as_ptr() as *mut i32),
                ),
                LvalueRef::bind(args),
            ))
            .as_ptr() as *mut i32);
            __invoke_7(
                LvalueRef::bind(_f),
                LvalueRef::bind(_args_1),
                LvalueRef::bind(_args_2),
            )
        });
    }
}
impl std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ { pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: std___cpp2rust_elements_tag , f: Option<unsafe fn(i32 ,i32 ,) -> i32 > , bound_2: RvalueRef<std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int_ >, bound_3: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, ) { let bound_2 = (bound_2.as_ptr() as *mut std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int_ ); let bound_3 = (bound_3.as_ptr() as *const std___cpp2rust_placeholder_1_ ); (&raw mut (*this).f_).write(f ); std_tuple_std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__::constructor_3_1(&raw mut (*this).bound_, RvalueRef::bind(bound_2 ), LvalueRef::bind(bound_3 )) ;
} }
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
pub struct std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ { f_ : Option<unsafe fn(i32 ,i32 ,) -> i32 > , bound_ : std_tuple_std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ , }
impl std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ { pub unsafe fn operator_call_2_int ( this: LvalueRef<Self> , args: RvalueRef<i32 >, ) -> i32 { let this = (this.as_ptr() as *mut std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ ); let args = (args.as_ptr() as *mut i32 ); return std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__::__call_4_0_1_int ( LvalueRef::bind(this ) , <std___cpp2rust_indices_0__1_ >::default() , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __call_4_0_1_int ( this: LvalueRef<Self> , mut _a0 : std___cpp2rust_indices_0__1_ , args: RvalueRef<i32 >, ) -> i32 { let this = (this.as_ptr() as *mut std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ ); let args = (args.as_ptr() as *mut i32 ); return { temporary!(__tmp_3: i32 = ZeroInitialization::zero_init());( { let _f: *mut Option<unsafe fn(i32 ,i32 ,) -> i32 >  = & mut ( ( * this ) . f_ ) ; temporary!(__tmp_3 = std___cpp2rust_bound_std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___void_::get_1_int ( LvalueRef ::bind ( ((get_33 ( LvalueRef ::bind ( & mut ( * this ) . bound_ ) , ) ).as_ptr() as *mut std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int_ ) ) , RvalueRef ::bind ( args ) , ) ); let _args_2: *mut i32  = ((std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_::get_1_int ( LvalueRef ::bind ( ((get_34 ( LvalueRef ::bind ( & mut ( * this ) . bound_ ) , ) ).as_ptr() as *mut std___cpp2rust_placeholder_1_ ) ) , RvalueRef ::bind ( args ) , ) ).as_ptr() as *mut i32 ) ; __invoke_3 ( LvalueRef ::bind ( _f ) , RvalueRef ::bind ( & mut __tmp_3 ) , RvalueRef ::bind ( _args_2 ) , ) } ) } ;
} }
impl std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1__ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        f: Option<unsafe fn(i32, i32) -> i32>,
        bound_2: RvalueRef<i32>,
        bound_3: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let bound_2 = (bound_2.as_ptr() as *mut i32);
        let bound_3 = (bound_3.as_ptr() as *const std___cpp2rust_placeholder_1_);
        (&raw mut (*this).f_).write(f);
        std_tuple_int__std___cpp2rust_placeholder_1__::constructor_3_2(
            &raw mut (*this).bound_,
            RvalueRef::bind(bound_2),
            LvalueRef::bind(bound_3),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1__ {
    f_: Option<unsafe fn(i32, i32) -> i32>,
    bound_: std_tuple_int__std___cpp2rust_placeholder_1__,
}
impl std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1__ {
    pub unsafe fn operator_call_2_int(this: LvalueRef<Self>, args: RvalueRef<i32>) -> i32 {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1__);
        let args = (args.as_ptr() as *mut i32);
        return std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1__::__call_4_0_1_int ( LvalueRef::bind(this ) , <std___cpp2rust_indices_0__1_ >::default() , RvalueRef ::bind ( args ) , ) ;
    }
    unsafe fn __call_4_0_1_int(
        this: LvalueRef<Self>,
        mut _a0: std___cpp2rust_indices_0__1_,
        args: RvalueRef<i32>,
    ) -> i32 {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1__);
        let args = (args.as_ptr() as *mut i32);
        return ({
            let _f: *mut Option<unsafe fn(i32, i32) -> i32> = &mut ((*this).f_);
            let _args_1: *mut i32 = ((std___cpp2rust_bound_int__void_::get_1_int(
                LvalueRef::bind(
                    ((get_29(LvalueRef::bind(&mut (*this).bound_))).as_ptr() as *mut i32),
                ),
                RvalueRef::bind(args),
            ))
            .as_ptr() as *mut i32);
            let _args_2: *mut i32 =
                ((std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_::get_1_int(
                    LvalueRef::bind(
                        ((get_30(LvalueRef::bind(&mut (*this).bound_))).as_ptr()
                            as *mut std___cpp2rust_placeholder_1_),
                    ),
                    RvalueRef::bind(args),
                ))
                .as_ptr() as *mut i32);
            __invoke_8(
                LvalueRef::bind(_f),
                LvalueRef::bind(_args_1),
                RvalueRef::bind(_args_2),
            )
        });
    }
}
impl std___cpp2rust_bind__lambda_at_functional_bind_cpp_31_7___std_basic_string_char___std___cpp2rust_placeholder_1__ { pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: std___cpp2rust_elements_tag , f: RvalueRef<FnPtr<fn(*mut Vec<libc::c_char> ,ParameterObject<Vec<libc::c_char> >,LvalueRef<Const<Vec<libc::c_char> >>,)> >, bound_2: LvalueRef<Vec<libc::c_char> >, bound_3: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, ) { let f = (f.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char> ,ParameterObject<Vec<libc::c_char> >,LvalueRef<Const<Vec<libc::c_char> >>,)> ); let bound_2 = (bound_2.as_ptr() as *mut Vec<libc::c_char> ); let bound_3 = (bound_3.as_ptr() as *const std___cpp2rust_placeholder_1_ ); (&raw mut (*this).f_).write(( * f ) .move_from() ); std_tuple_std_basic_string_char___std___cpp2rust_placeholder_1__::constructor_3_1(&raw mut (*this).bound_, LvalueRef::bind(bound_2 ), LvalueRef::bind(bound_3 )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct std___cpp2rust_bind__lambda_at_functional_bind_cpp_31_7___std_basic_string_char___std___cpp2rust_placeholder_1__
{
    f_: FnPtr<
        fn(
            *mut Vec<libc::c_char>,
            ParameterObject<Vec<libc::c_char>>,
            LvalueRef<Const<Vec<libc::c_char>>>,
        ),
    >,
    bound_: std_tuple_std_basic_string_char___std___cpp2rust_placeholder_1__,
}
impl std___cpp2rust_bind__lambda_at_functional_bind_cpp_31_7___std_basic_string_char___std___cpp2rust_placeholder_1__ { pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___cpp2rust_bind__lambda_at_functional_bind_cpp_31_7___std_basic_string_char___std___cpp2rust_placeholder_1__ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_bind__lambda_at_functional_bind_cpp_31_7___std_basic_string_char___std___cpp2rust_placeholder_1__ ); (&raw mut (*this).f_).write(( * _a0 ) . f_ .move_from() ); std_tuple_std_basic_string_char___std___cpp2rust_placeholder_1__::constructor_5(&raw mut (*this).bound_, RvalueRef::bind(& mut ( * _a0 ) . bound_ )) ;
} pub unsafe fn operator_call_2_const_char__ref_arr2arr ( this: LvalueRef<Self> , __return: *mut Vec<libc::c_char> , args : *const [ libc::c_char ; 2] , ) { let this = (this.as_ptr() as *mut std___cpp2rust_bind__lambda_at_functional_bind_cpp_31_7___std_basic_string_char___std___cpp2rust_placeholder_1__ ); std___cpp2rust_bind__lambda_at_functional_bind_cpp_31_7___std_basic_string_char___std___cpp2rust_placeholder_1__::__call_4_0_1_const_char__ref_arr2arr ( LvalueRef::bind(this ) , __return , <std___cpp2rust_indices_0__1_ >::default() , args , ) ;
return ;
;
} unsafe fn __call_4_0_1_const_char__ref_arr2arr ( this: LvalueRef<Self> , __return: *mut Vec<libc::c_char> , mut _a0 : std___cpp2rust_indices_0__1_ , args : *const [ libc::c_char ; 2] , ) { let this = (this.as_ptr() as *mut std___cpp2rust_bind__lambda_at_functional_bind_cpp_31_7___std_basic_string_char___std___cpp2rust_placeholder_1__ ); ( { let _f: *mut FnPtr<fn(*mut Vec<libc::c_char> ,ParameterObject<Vec<libc::c_char> >,LvalueRef<Const<Vec<libc::c_char> >>,)>  = & mut ( * this ) . f_ ; let _args_1: *mut Vec<libc::c_char>  = ((std___cpp2rust_bound_std_basic_string_char___void_::get_1_const_char__ref_arr2arr ( LvalueRef ::bind ( ((get_37 ( LvalueRef ::bind ( & mut ( * this ) . bound_ ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) , args , ) ).as_ptr() as *mut Vec<libc::c_char> ) ; let _args_2: *const [ libc::c_char ; 2]  = std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_::get_1_const_char__ref_arr2arr ( LvalueRef ::bind ( ((get_38 ( LvalueRef ::bind ( & mut ( * this ) . bound_ ) , ) ).as_ptr() as *mut std___cpp2rust_placeholder_1_ ) ) , args , ) ; __invoke_9 ( __return , LvalueRef ::bind ( _f ) , LvalueRef ::bind ( _args_1 ) , _args_2 , ) } ) ;
return ;
;
} }
pub unsafe fn __cpp2rust_nth_argument_41(
    arg: RvalueRef<i32>,
    args: RvalueRef<i32>,
) -> RvalueRef<i32> {
    let arg = (arg.as_ptr() as *mut i32);
    let args = (args.as_ptr() as *mut i32);
    {
        return RvalueRef::bind(
            ((__cpp2rust_nth_argument_42(RvalueRef::bind(args))).as_ptr() as *mut i32),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_nth_argument_42(arg: RvalueRef<i32>) -> RvalueRef<i32> {
    let arg = (arg.as_ptr() as *mut i32);
    {
        return RvalueRef::bind(arg);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_nth_argument_43(
    arg: RvalueRef<i32>,
    args: RvalueRef<i32>,
) -> RvalueRef<i32> {
    let arg = (arg.as_ptr() as *mut i32);
    let args = (args.as_ptr() as *mut i32);
    {
        return RvalueRef::bind(arg);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_nth_argument_44(arg: LvalueRef<i32>) -> LvalueRef<i32> {
    let arg = (arg.as_ptr() as *mut i32);
    {
        return LvalueRef::bind(arg);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_nth_argument_45(
    arg: *const [libc::c_char; 2],
) -> *const [libc::c_char; 2] {
    {
        return arg;
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_2___result_int__int_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_2___void_ {
    __empty: u8,
}
impl std___cpp2rust_bound_std___cpp2rust_placeholder_2___void_ {
    pub unsafe fn get_1_int_int(
        _a0: LvalueRef<Const<std___cpp2rust_placeholder_2_>>,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) -> RvalueRef<i32> {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_placeholder_2_);
        let args_1 = (args_1.as_ptr() as *mut i32);
        let args_2 = (args_2.as_ptr() as *mut i32);
        return RvalueRef::bind(
            (({
                let _arg: *mut i32 = args_1;
                let _args: *mut i32 = args_2;
                __cpp2rust_nth_argument_41(RvalueRef::bind(_arg), RvalueRef::bind(_args))
            })
            .as_ptr() as *mut i32),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_int__int_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_int_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_int_ref_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_const_char__ref_arr2arr_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_ {
    __empty: u8,
}
impl std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_ {
    pub unsafe fn get_1_int_int(
        _a0: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) -> RvalueRef<i32> {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_placeholder_1_);
        let args_1 = (args_1.as_ptr() as *mut i32);
        let args_2 = (args_2.as_ptr() as *mut i32);
        return RvalueRef::bind(
            (({
                let _arg: *mut i32 = args_1;
                let _args: *mut i32 = args_2;
                __cpp2rust_nth_argument_43(RvalueRef::bind(_arg), RvalueRef::bind(_args))
            })
            .as_ptr() as *mut i32),
        );
    }
    pub unsafe fn get_1_int(
        _a0: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
        args: RvalueRef<i32>,
    ) -> RvalueRef<i32> {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_placeholder_1_);
        let args = (args.as_ptr() as *mut i32);
        return RvalueRef::bind(
            ((__cpp2rust_nth_argument_42(RvalueRef::bind(args))).as_ptr() as *mut i32),
        );
    }
    pub unsafe fn get_1_int_ref(
        _a0: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
        args: LvalueRef<i32>,
    ) -> LvalueRef<i32> {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_placeholder_1_);
        let args = (args.as_ptr() as *mut i32);
        return LvalueRef::bind(
            ((__cpp2rust_nth_argument_44(LvalueRef::bind(args))).as_ptr() as *mut i32),
        );
    }
    pub unsafe fn get_1_const_char__ref_arr2arr(
        _a0: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
        args: *const [libc::c_char; 2],
    ) -> *const [libc::c_char; 2] {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_placeholder_1_);
        return __cpp2rust_nth_argument_45(args);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_int__result_int__int_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_int__result_int_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_int__result_int_ref_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_int__void_ {
    __empty: u8,
}
impl std___cpp2rust_bound_int__void_ {
    pub unsafe fn get_1_int_int(
        bound: LvalueRef<i32>,
        _a1: RvalueRef<i32>,
        _a2: RvalueRef<i32>,
    ) -> LvalueRef<i32> {
        let bound = (bound.as_ptr() as *mut i32);
        let _a1 = (_a1.as_ptr() as *mut i32);
        let _a2 = (_a2.as_ptr() as *mut i32);
        return LvalueRef::bind(bound);
    }
    pub unsafe fn get_1_int(bound: LvalueRef<i32>, _a1: RvalueRef<i32>) -> LvalueRef<i32> {
        let bound = (bound.as_ptr() as *mut i32);
        let _a1 = (_a1.as_ptr() as *mut i32);
        return LvalueRef::bind(bound);
    }
    pub unsafe fn get_1_int_ref(bound: LvalueRef<i32>, _a1: LvalueRef<i32>) -> LvalueRef<i32> {
        let bound = (bound.as_ptr() as *mut i32);
        let _a1 = (_a1.as_ptr() as *mut i32);
        return LvalueRef::bind(bound);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std_reference_wrapper_int___result_int_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std_reference_wrapper_int___void_ {
    __empty: u8,
}
impl std___cpp2rust_bound_std_reference_wrapper_int___void_ {
    pub unsafe fn get_1_int(
        bound: LvalueRef<Const<*mut i32>>,
        _a1: RvalueRef<i32>,
    ) -> LvalueRef<i32> {
        let bound = (bound.as_ptr() as *const *mut i32);
        let _a1 = (_a1.as_ptr() as *mut i32);
        return LvalueRef::bind((*bound));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___result_int_
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___void_
{
    __empty: u8,
}
impl std___cpp2rust_bound_std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___void_ { pub unsafe fn get_1_int ( bound: LvalueRef<std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int_ >, args: RvalueRef<i32 >, ) -> i32 { let bound = (bound.as_ptr() as *mut std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int_ ); let args = (args.as_ptr() as *mut i32 ); return std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int_ :: operator_call_2_int_ref ( LvalueRef::bind(&raw mut ( * bound ) ) , LvalueRef ::bind ( args ) , ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std_basic_string_char___result_const_char__ref_arr2arr_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_bound_std_basic_string_char___void_ {
    __empty: u8,
}
impl std___cpp2rust_bound_std_basic_string_char___void_ {
    pub unsafe fn get_1_const_char__ref_arr2arr(
        bound: LvalueRef<Vec<libc::c_char>>,
        _a1: *const [libc::c_char; 2],
    ) -> LvalueRef<Vec<libc::c_char>> {
        let bound = (bound.as_ptr() as *mut Vec<libc::c_char>);
        return LvalueRef::bind(bound);
    }
}
impl std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__ { }
impl std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_2___int_ {}
impl
    std___cpp2rust_bind__lambda_at_functional_bind_cpp_17_25___int__std___cpp2rust_placeholder_1__
{
}
impl std___cpp2rust_bind__lambda_at_functional_bind_cpp_20_17___std_reference_wrapper_int___std___cpp2rust_placeholder_1__ { }
impl std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int_ {}
impl std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ { }
impl std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1__ {}
impl std___cpp2rust_bind__lambda_at_functional_bind_cpp_31_7___std_basic_string_char___std___cpp2rust_placeholder_1__ { }pub unsafe fn bind_46 ( f : Option<unsafe fn(i32 ,i32 ,) -> i32 > , args_1: LvalueRef<Const<std___cpp2rust_placeholder_2_ >>, args_2: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, ) -> std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__{
    let args_1 = (args_1.as_ptr() as *const std___cpp2rust_placeholder_2_);
    let args_2 = (args_2.as_ptr() as *const std___cpp2rust_placeholder_1_);
    return {
        let mut __v: std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__  = ZeroInitialization::zero_init();
        std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__::constructor_1_1(&raw mut __v, <std___cpp2rust_elements_tag >::default() , f , LvalueRef::bind(args_1 ), LvalueRef::bind(args_2 )) ;
        __v
    };
}
pub unsafe fn bind_47(
    f: Option<unsafe fn(i32, i32) -> i32>,
    args_1: LvalueRef<Const<std___cpp2rust_placeholder_2_>>,
    args_2: RvalueRef<i32>,
) -> std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_2___int_ {
    let args_1 = (args_1.as_ptr() as *const std___cpp2rust_placeholder_2_);
    let args_2 = (args_2.as_ptr() as *mut i32);
    return {
        let mut __v: std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_2___int_ =
            ZeroInitialization::zero_init();
        std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_2___int_::constructor_1_1(&raw mut __v, <std___cpp2rust_elements_tag >::default() , f , LvalueRef::bind(args_1 ), RvalueRef::bind(args_2 )) ;
        __v
    };
}
pub unsafe fn bind_48(
    f: RvalueRef<FnPtr<fn(LvalueRef<i32>, i32) -> i32>>,
    args_1: LvalueRef<i32>,
    args_2: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
) -> std___cpp2rust_bind__lambda_at_functional_bind_cpp_17_25___int__std___cpp2rust_placeholder_1__
{
    let f = (f.as_ptr() as *mut FnPtr<fn(LvalueRef<i32>, i32) -> i32>);
    let args_1 = (args_1.as_ptr() as *mut i32);
    let args_2 = (args_2.as_ptr() as *const std___cpp2rust_placeholder_1_);
    return {
        let mut __v: std___cpp2rust_bind__lambda_at_functional_bind_cpp_17_25___int__std___cpp2rust_placeholder_1__  = ZeroInitialization::zero_init();
        std___cpp2rust_bind__lambda_at_functional_bind_cpp_17_25___int__std___cpp2rust_placeholder_1__::constructor_1_1(&raw mut __v, <std___cpp2rust_elements_tag >::default() , RvalueRef::bind(f ), LvalueRef::bind(args_1 ), LvalueRef::bind(args_2 )) ;
        __v
    };
}pub unsafe fn bind_49 ( f: RvalueRef<FnPtr<fn(LvalueRef<i32 >,i32 ,) -> i32 > >, args_1: RvalueRef<*mut i32 >, args_2: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, ) -> std___cpp2rust_bind__lambda_at_functional_bind_cpp_20_17___std_reference_wrapper_int___std___cpp2rust_placeholder_1__{
    let f = (f.as_ptr() as *mut FnPtr<fn(LvalueRef<i32>, i32) -> i32>);
    let args_1 = (args_1.as_ptr() as *mut *mut i32);
    let args_2 = (args_2.as_ptr() as *const std___cpp2rust_placeholder_1_);
    return {
        let mut __v: std___cpp2rust_bind__lambda_at_functional_bind_cpp_20_17___std_reference_wrapper_int___std___cpp2rust_placeholder_1__  = ZeroInitialization::zero_init();
        std___cpp2rust_bind__lambda_at_functional_bind_cpp_20_17___std_reference_wrapper_int___std___cpp2rust_placeholder_1__::constructor_1_1(&raw mut __v, <std___cpp2rust_elements_tag >::default() , RvalueRef::bind(f ), RvalueRef::bind(args_1 ), LvalueRef::bind(args_2 )) ;
        __v
    };
}
pub unsafe fn bind_50(
    f: Option<unsafe fn(i32, i32) -> i32>,
    args_1: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    args_2: RvalueRef<i32>,
) -> std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int_ {
    let args_1 = (args_1.as_ptr() as *const std___cpp2rust_placeholder_1_);
    let args_2 = (args_2.as_ptr() as *mut i32);
    return {
        let mut __v: std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int_ =
            ZeroInitialization::zero_init();
        std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int_::constructor_1_1(&raw mut __v, <std___cpp2rust_elements_tag >::default() , f , LvalueRef::bind(args_1 ), RvalueRef::bind(args_2 )) ;
        __v
    };
}pub unsafe fn bind_51 ( f : Option<unsafe fn(i32 ,i32 ,) -> i32 > , args_1: RvalueRef<std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int_ >, args_2: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, ) -> std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__{
    let args_1 = (args_1.as_ptr()
        as *mut std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int_);
    let args_2 = (args_2.as_ptr() as *const std___cpp2rust_placeholder_1_);
    return {
        let mut __v: std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__  = ZeroInitialization::zero_init();
        std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__::constructor_1_1(&raw mut __v, <std___cpp2rust_elements_tag >::default() , f , RvalueRef::bind(args_1 ), LvalueRef::bind(args_2 )) ;
        __v
    };
}
pub unsafe fn bind_52(
    f: Option<unsafe fn(i32, i32) -> i32>,
    args_1: RvalueRef<i32>,
    args_2: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
) -> std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1__ {
    let args_1 = (args_1.as_ptr() as *mut i32);
    let args_2 = (args_2.as_ptr() as *const std___cpp2rust_placeholder_1_);
    return {
        let mut __v: std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1__ =
            ZeroInitialization::zero_init();
        std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1__::constructor_1_1(&raw mut __v, <std___cpp2rust_elements_tag >::default() , f , RvalueRef::bind(args_1 ), LvalueRef::bind(args_2 )) ;
        __v
    };
}
pub unsafe fn bind_53(
    __return: *mut std___cpp2rust_bind__lambda_at_functional_bind_cpp_31_7___std_basic_string_char___std___cpp2rust_placeholder_1__,
    f: RvalueRef<
        FnPtr<
            fn(
                *mut Vec<libc::c_char>,
                ParameterObject<Vec<libc::c_char>>,
                LvalueRef<Const<Vec<libc::c_char>>>,
            ),
        >,
    >,
    args_1: LvalueRef<Vec<libc::c_char>>,
    args_2: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
) {
    let f = (f.as_ptr()
        as *mut FnPtr<
            fn(
                *mut Vec<libc::c_char>,
                ParameterObject<Vec<libc::c_char>>,
                LvalueRef<Const<Vec<libc::c_char>>>,
            ),
        >);
    let args_1 = (args_1.as_ptr() as *mut Vec<libc::c_char>);
    let args_2 = (args_2.as_ptr() as *const std___cpp2rust_placeholder_1_);
    std___cpp2rust_bind__lambda_at_functional_bind_cpp_31_7___std_basic_string_char___std___cpp2rust_placeholder_1__::constructor_1_1(__return, <std___cpp2rust_elements_tag >::default() , RvalueRef::bind(f ), LvalueRef::bind(args_1 ), LvalueRef::bind(args_2 )) ;
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_mem_fn_int_Point_ptr_ {
    member_: DataMemberPointer,
}
impl std___cpp2rust_mem_fn_int_Point_ptr_ {
    pub unsafe fn constructor_1(this: *mut Self, mut member: DataMemberPointer) {
        (&raw mut (*this).member_).write(member);
    }
    pub unsafe fn operator_call_2_struct_Point_ref(
        this: LvalueRef<Const<Self>>,
        args: LvalueRef<Point_1>,
    ) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *const std___cpp2rust_mem_fn_int_Point_ptr_);
        let args = (args.as_ptr() as *mut Point_1);
        return LvalueRef::bind(
            ((__invoke_11(LvalueRef::bind(&(*this).member_), LvalueRef::bind(args))).as_ptr()
                as *mut i32),
        );
    }
    pub unsafe fn operator_call_2_struct_Point_ptr(
        this: LvalueRef<Const<Self>>,
        args: RvalueRef<*mut Point_1>,
    ) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *const std___cpp2rust_mem_fn_int_Point_ptr_);
        let args = (args.as_ptr() as *mut *mut Point_1);
        return LvalueRef::bind(
            ((__invoke_12(LvalueRef::bind(&(*this).member_), RvalueRef::bind(args))).as_ptr()
                as *mut i32),
        );
    }
}
pub unsafe fn mem_fn_54(mut member: DataMemberPointer) -> std___cpp2rust_mem_fn_int_Point_ptr_ {
    return {
        let mut __v: std___cpp2rust_mem_fn_int_Point_ptr_ = ZeroInitialization::zero_init();
        std___cpp2rust_mem_fn_int_Point_ptr_::constructor_1(&raw mut __v, member);
        __v
    };
}
impl std___cpp2rust_not_fn__lambda_at_functional_bind_cpp_36_15__ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        f: LvalueRef<FnPtr<fn(i32) -> bool>>,
    ) {
        let f = (f.as_ptr() as *mut FnPtr<fn(i32) -> bool>);
        (&raw mut (*this).f_).write((*f).copy_from());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_not_fn__lambda_at_functional_bind_cpp_36_15__ {
    f_: FnPtr<fn(i32) -> bool>,
}
impl std___cpp2rust_not_fn__lambda_at_functional_bind_cpp_36_15__ {
    pub unsafe fn operator_call_2_int(this: LvalueRef<Const<Self>>, args: RvalueRef<i32>) -> bool {
        let this =
            (this.as_ptr() as *const std___cpp2rust_not_fn__lambda_at_functional_bind_cpp_36_15__);
        let args = (args.as_ptr() as *mut i32);
        return !(__invoke_10(LvalueRef::bind(&(*this).f_), RvalueRef::bind(args)));
    }
}
pub unsafe fn not_fn_55(
    f: LvalueRef<FnPtr<fn(i32) -> bool>>,
) -> std___cpp2rust_not_fn__lambda_at_functional_bind_cpp_36_15__ {
    let f = (f.as_ptr() as *mut FnPtr<fn(i32) -> bool>);
    return {
        let mut __v: std___cpp2rust_not_fn__lambda_at_functional_bind_cpp_36_15__ =
            ZeroInitialization::zero_init();
        std___cpp2rust_not_fn__lambda_at_functional_bind_cpp_36_15__::constructor_1_1(
            &raw mut __v,
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind(f),
        );
        __v
    };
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
pub unsafe fn subtract_56(mut a: i32, mut b: i32) -> i32 {
    return ((a) - (b));
}
pub unsafe fn bind_57() {
    let mut swapped : std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__ = bind_46 ( Some(subtract_56 as unsafe fn(i32 ,i32 ,) -> i32 ) , LvalueRef ::bind ( & (*libcc2rs::LazyStatic::get(&raw mut _2_40)) ) , LvalueRef ::bind ( & (*libcc2rs::LazyStatic::get(&raw mut _1_39)) ) , ) ;
    {
        temporary!(__tmp_4: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_5: i32 = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_4 = 1);
                temporary!(__tmp_5 = 10);
                std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__ :: operator_call_2_int_int ( LvalueRef::bind(&raw mut swapped ) , RvalueRef ::bind ( & mut __tmp_4 ) , RvalueRef ::bind ( & mut __tmp_5 ) , )
            }) == (9))
        )
    };
    let mut minus_one : std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_2___int_ = { temporary!(__tmp_6: i32 = ZeroInitialization::zero_init());( { temporary!(__tmp_6 = 1 ); bind_47 ( Some(subtract_56 as unsafe fn(i32 ,i32 ,) -> i32 ) , LvalueRef ::bind ( & (*libcc2rs::LazyStatic::get(&raw mut _2_40)) ) , RvalueRef ::bind ( & mut __tmp_6 ) , ) } ) } ;
    {
        temporary!(__tmp_7: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_8: i32 = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_7 = 100);
                temporary!(__tmp_8 = 7);
                std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_2___int_ :: operator_call_2_int_int ( LvalueRef::bind(&raw mut minus_one ) , RvalueRef ::bind ( & mut __tmp_7 ) , RvalueRef ::bind ( & mut __tmp_8 ) , )
            }) == (6))
        )
    };
    let mut total: i32 = 5;
    let mut copy : std___cpp2rust_bind__lambda_at_functional_bind_cpp_17_25___int__std___cpp2rust_placeholder_1__ = { temporary!(__tmp_9: FnPtr<fn(LvalueRef<i32 >,i32 ,) -> i32 > = ZeroInitialization::zero_init());( { temporary!(__tmp_9 = FnPtr::<fn(LvalueRef<i32 >,i32 ,) -> i32 >::new ( | n: LvalueRef<i32 >, mut a : i32 , | -> i32 { unsafe { let n = (n.as_ptr() as *mut i32 ); return { ( * n ) += a ;
( * n ) } ;
} } ) ); bind_48 ( RvalueRef ::bind ( & mut __tmp_9 ) , LvalueRef ::bind ( & mut total ) , LvalueRef ::bind ( & (*libcc2rs::LazyStatic::get(&raw mut _1_39)) ) , ) } ) } ;
    {
        temporary!(__tmp_10: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_11: i32 = ZeroInitialization::zero_init());
        assert!(
            ((({
                temporary!(__tmp_10 = 1);
                std___cpp2rust_bind__lambda_at_functional_bind_cpp_17_25___int__std___cpp2rust_placeholder_1__ :: operator_call_2_int ( LvalueRef::bind(&raw mut copy ) , RvalueRef ::bind ( & mut __tmp_10 ) , )
            }) == (6))
                && (({
                    temporary!(__tmp_11 = 1);
                    std___cpp2rust_bind__lambda_at_functional_bind_cpp_17_25___int__std___cpp2rust_placeholder_1__ :: operator_call_2_int ( LvalueRef::bind(&raw mut copy ) , RvalueRef ::bind ( & mut __tmp_11 ) , )
                }) == (7))
                && ((total) == (5)))
        )
    };
    let mut add : std___cpp2rust_bind__lambda_at_functional_bind_cpp_20_17___std_reference_wrapper_int___std___cpp2rust_placeholder_1__ = { temporary!(__tmp_12: FnPtr<fn(LvalueRef<i32 >,i32 ,) -> i32 > = ZeroInitialization::zero_init());temporary!(__tmp_13: *mut i32 = ZeroInitialization::zero_init());( { temporary!(__tmp_12 = FnPtr::<fn(LvalueRef<i32 >,i32 ,) -> i32 >::new ( | n: LvalueRef<i32 >, mut a : i32 , | -> i32 { unsafe { let n = (n.as_ptr() as *mut i32 ); return { ( * n ) += a ;
( * n ) } ;
} } ) ); temporary!(__tmp_13 = ref_58 ( LvalueRef ::bind ( & mut total ) , ) ); bind_49 ( RvalueRef ::bind ( & mut __tmp_12 ) , RvalueRef ::bind ( & mut __tmp_13 ) , LvalueRef ::bind ( & (*libcc2rs::LazyStatic::get(&raw mut _1_39)) ) , ) } ) } ;
    {
        temporary!(__tmp_14: i32 = ZeroInitialization::zero_init());
        assert!(
            ((({
                temporary!(__tmp_14 = 3);
                std___cpp2rust_bind__lambda_at_functional_bind_cpp_20_17___std_reference_wrapper_int___std___cpp2rust_placeholder_1__ :: operator_call_2_int ( LvalueRef::bind(&raw mut add ) , RvalueRef ::bind ( & mut __tmp_14 ) , )
            }) == (8))
                && ((total) == (8)))
        )
    };
    let mut nested : std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ = { temporary!(__tmp_16: i32 = ZeroInitialization::zero_init());temporary!(__tmp_15: std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int_ = ZeroInitialization::zero_init());( { let _f: Option<unsafe fn(i32 ,i32 ,) -> i32 >  = Some(subtract_56 as unsafe fn(i32 ,i32 ,) -> i32 ) ; temporary!(__tmp_15 = ( { temporary!(__tmp_16 = 1 ); bind_50 ( Some(subtract_56 as unsafe fn(i32 ,i32 ,) -> i32 ) , LvalueRef ::bind ( & (*libcc2rs::LazyStatic::get(&raw mut _1_39)) ) , RvalueRef ::bind ( & mut __tmp_16 ) , ) } ) ); let _args_2: *const std___cpp2rust_placeholder_1_  = & (*libcc2rs::LazyStatic::get(&raw mut _1_39)) ; bind_51 ( _f , RvalueRef ::bind ( & mut __tmp_15 ) , LvalueRef ::bind ( _args_2 ) , ) } ) } ;
    {
        temporary!(__tmp_17: i32 = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_17 = 10);
                std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ :: operator_call_2_int ( LvalueRef::bind(&raw mut nested ) , RvalueRef ::bind ( & mut __tmp_17 ) , )
            }) == (-1_i32))
        )
    };
    object!(function, (std_function_int__int__), |function| {
        temporary!(__tmp_19: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_18: std___cpp2rust_bind_int__ptr__int__int___int__std___cpp2rust_placeholder_1__ = ZeroInitialization::zero_init());
        std_function_int__int__::constructor_5_1(
            function,
            RvalueRef::bind(temporary!(
                __tmp_18 = ({
                    temporary!(__tmp_19 = 50);
                    bind_52(
                        Some(subtract_56 as unsafe fn(i32, i32) -> i32),
                        RvalueRef::bind(&mut __tmp_19),
                        LvalueRef::bind(&(*libcc2rs::LazyStatic::get(&raw mut _1_39))),
                    )
                })
            )),
        )
    });
    assert!(
        ((std_function_int__int__::operator_call(LvalueRef::bind(&raw const function), 8,))
            == (42))
    );
    let mut text: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"a".as_ptr()),
        (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1,
    )
    .to_vec();
    let _dtor_text = DestroyGuard::new(&raw mut text);
    object!(append, (std___cpp2rust_bind__lambda_at_functional_bind_cpp_31_7___std_basic_string_char___std___cpp2rust_placeholder_1__ ), |append| { temporary!(__tmp_20: FnPtr<fn(*mut Vec<libc::c_char> ,ParameterObject<Vec<libc::c_char> >,LvalueRef<Const<Vec<libc::c_char> >>,)> = ZeroInitialization::zero_init());( { temporary!(__tmp_20 = FnPtr::<fn(*mut Vec<libc::c_char> ,ParameterObject<Vec<libc::c_char> >,LvalueRef<Const<Vec<libc::c_char> >>,)>::new ( | __return: *mut Vec<libc::c_char> , s : ParameterObject<Vec<libc::c_char> > , t: LvalueRef<Const<Vec<libc::c_char> >>, | { unsafe { let s = (s.as_ptr() as *mut Vec<libc::c_char> ); let t = (t.as_ptr() as *const Vec<libc::c_char> ); __return .write ( {let mut __s = ((( * s ) ).clone()); __s.append_chars((( * t ) ).chars()); __s} ) ;
return ;
;
} } ) ); bind_53 ( append , RvalueRef ::bind ( & mut __tmp_20 ) , LvalueRef ::bind ( & mut text ) , LvalueRef ::bind ( & (*libcc2rs::LazyStatic::get(&raw mut _1_39)) ) , ) } )  });
    {
        temporary!(__tmp_21: Vec<libc::c_char> = ZeroInitialization::zero_init());
        assert!((( ((*temporary!(__tmp_21, std___cpp2rust_bind__lambda_at_functional_bind_cpp_31_7___std_basic_string_char___std___cpp2rust_placeholder_1__ :: operator_call_2_const_char__ref_arr2arr ( LvalueRef::bind(&raw mut append ) , &raw mut __tmp_21 , & std::mem::transmute(*b"b\0") , ) ) ) ) == { std::slice::from_raw_parts((c"ab" .as_ptr() ), (0..).take_while(|&i| *(c"ab" .as_ptr() ).add(i) != 0).count() + 1).to_vec() } ) && ( (text ) == { std::slice::from_raw_parts((c"a" .as_ptr() ), (0..).take_while(|&i| *(c"a" .as_ptr() ).add(i) != 0).count() + 1).to_vec() } ) ))
    };
}
pub unsafe fn not_fn_59() {
    let mut even: FnPtr<fn(i32) -> bool> = FnPtr::<fn(i32) -> bool>::new(|mut n: i32| -> bool {
        unsafe {
            return (((n) % (2)) == (0));
        }
    });
    let mut odd: std___cpp2rust_not_fn__lambda_at_functional_bind_cpp_36_15__ =
        not_fn_55(LvalueRef::bind(&mut even));
    {
        temporary!(__tmp_22: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_23: i32 = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_22 = 3);
                std___cpp2rust_not_fn__lambda_at_functional_bind_cpp_36_15__::operator_call_2_int(
                    LvalueRef::bind(&raw const odd),
                    RvalueRef::bind(&mut __tmp_22),
                )
            }) && (!({
                temporary!(__tmp_23 = 4);
                std___cpp2rust_not_fn__lambda_at_functional_bind_cpp_36_15__::operator_call_2_int(
                    LvalueRef::bind(&raw const odd),
                    RvalueRef::bind(&mut __tmp_23),
                )
            })))
        )
    };
}
pub unsafe fn mem_fn_60() {
    let mut p: Point_1 = Point_1 { x: 3 };
    let mut x: std___cpp2rust_mem_fn_int_Point_ptr_ = mem_fn_54(DataMemberPointer::from_offset(
        ::std::mem::offset_of!(Point_1, x) as isize,
    ));
    (*((std___cpp2rust_mem_fn_int_Point_ptr_::operator_call_2_struct_Point_ref(
        LvalueRef::bind(&raw const x),
        LvalueRef::bind(&mut p),
    ))
    .as_ptr() as *mut i32)) = 4;
    {
        temporary!(__tmp_24: *mut Point_1 = ZeroInitialization::zero_init());
        assert!(
            (((p.x) == (4))
                && ((*(({
                    temporary!(__tmp_24 = (&mut p as *mut Point_1));
                    std___cpp2rust_mem_fn_int_Point_ptr_::operator_call_2_struct_Point_ptr(
                        LvalueRef::bind(&raw const x),
                        RvalueRef::bind(&mut __tmp_24),
                    )
                })
                .as_ptr() as *mut i32))
                    == (4)))
        )
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Point_1 {
    pub x: i32,
}
pub unsafe fn exchange_61() {
    let mut n: i32 = 1;
    {
        temporary!(__tmp_25: i32 = ZeroInitialization::zero_init());
        assert!(
            ((({
                temporary!(__tmp_25 = 2);
                exchange_62(LvalueRef::bind(&mut n), RvalueRef::bind(&mut __tmp_25))
            }) == (1))
                && ((n) == (2)))
        )
    };
    let mut s: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"old".as_ptr()),
        (0..)
            .take_while(|&i| *(c"old".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_s = DestroyGuard::new(&raw mut s);
    object!(old, (Vec<libc::c_char>), |old| exchange_63(
        old,
        LvalueRef::bind(&mut s),
        &std::mem::transmute(*b"new\0"),
    ));
    assert!(
        (((old) == {
            std::slice::from_raw_parts(
                (c"old".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"old".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec()
        }) && ((s) == {
            std::slice::from_raw_parts(
                (c"new".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"new".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec()
        }))
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    bind_57();
    not_fn_59();
    mem_fn_60();
    exchange_61();
    return 0;
}
pub unsafe fn ref_58(object: LvalueRef<i32>) -> *mut i32 {
    let object = (object.as_ptr() as *mut i32);
    return (object).bind_lvalue().as_ptr();
}
pub unsafe fn exchange_62(object: LvalueRef<i32>, value: RvalueRef<i32>) -> i32 {
    let object = (object.as_ptr() as *mut i32);
    let value = (value.as_ptr() as *mut i32);
    let mut old: i32 = (*object);
    (*object) = (*value);
    return old;
}
pub unsafe fn exchange_63(
    __return: *mut Vec<libc::c_char>,
    object: LvalueRef<Vec<libc::c_char>>,
    value: *const [libc::c_char; 4],
) {
    let object = (object.as_ptr() as *mut Vec<libc::c_char>);
    let mut old: Vec<libc::c_char> = std::mem::replace((&mut (*object)), vec![0]);
    let _dtor_old = DestroyGuard::new(&raw mut old);
    {
        let mut __tmp_26 = { (*value).as_ptr() };
        let mut __s = ::std::slice::from_raw_parts((__tmp_26), libc::strlen((__tmp_26))).to_vec();
        __s.push(0);
        (*object) = __s;
    };
    __return.write(std::mem::replace((&mut old), vec![0]));
    return;
}
pub unsafe fn type_info_of_13(mut name: *const libc::c_char) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: *mut Node_64 = (*libcc2rs::LazyStatic::get(&raw mut first_65));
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
    (*libcc2rs::LazyStatic::get(&raw mut first_65)) = {
        let __p: *mut Node_64 = Box::leak(Box::new(<Node_64>::zero_init()));
        {
            std_type_info::constructor_1(&raw mut (*__p).info, name);
            (&raw mut (*__p).next).write((*libcc2rs::LazyStatic::get(&raw mut first_65)));
        };
        __p
    };
    return LvalueRef::bind(&(*(*libcc2rs::LazyStatic::get(&raw mut first_65))).info);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Node_64 {
    pub info: std_type_info,
    pub next: *mut Node_64,
}
static mut first_65: libcc2rs::LazyStatic<*mut Node_64> =
    libcc2rs::LazyStatic::new(|| unsafe { std::ptr::null_mut() });
impl CopyAssignable for std_function_int__int__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_int__int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_int__int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_int__int__::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ { unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_tuple_std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__::copy_assign is never defined") } }
impl MoveAssignable for std_tuple_std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__ { unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_tuple_std___cpp2rust_bind_int__ptr__int__int___std___cpp2rust_placeholder_1___int___std___cpp2rust_placeholder_1__::move_assign is never defined") } }
impl CopyAssignable for std_tuple_std___cpp2rust_placeholder_1___int_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_std___cpp2rust_placeholder_1___int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_std___cpp2rust_placeholder_1___int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_std___cpp2rust_placeholder_1___int_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_std___cpp2rust_placeholder_2___int_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_std___cpp2rust_placeholder_2___int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_std___cpp2rust_placeholder_2___int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_std___cpp2rust_placeholder_2___int_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_tuple_std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_std___cpp2rust_placeholder_2___std___cpp2rust_placeholder_1__::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_tuple_std_basic_string_char___std___cpp2rust_placeholder_1__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_std_basic_string_char___std___cpp2rust_placeholder_1__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_tuple_std_basic_string_char___std___cpp2rust_placeholder_1__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_std_basic_string_char___std___cpp2rust_placeholder_1__::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_tuple_std_reference_wrapper_int___std___cpp2rust_placeholder_1__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_std_reference_wrapper_int___std___cpp2rust_placeholder_1__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_tuple_std_reference_wrapper_int___std___cpp2rust_placeholder_1__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_std_reference_wrapper_int___std___cpp2rust_placeholder_1__::move_assign is never defined"
        )
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut _1_39);
    libcc2rs::LazyStatic::get(&raw mut _2_40);
}
