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
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_runtime_error {
    pub __base: std_exception,
    __what: Vec<libc::c_char>,
}
impl std_runtime_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_runtime_error>(c"St13runtime_error"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std_runtime_error, __base) as *mut std_runtime_error);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (base_ptr!(__p, __base) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_runtime_error, __base) as *mut std_runtime_error);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_runtime_error, __base) as *mut std_runtime_error);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_runtime_error::what(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_exception),
                    std_runtime_error,
                    __base
                ) as *const std_runtime_error),
            ))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_runtime_error>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const std_runtime_error), __base)
                as *const std_exception),
        ))
    }
}
impl Upcast<std_exception> for std_runtime_error {
    unsafe fn upcast(__p: *mut std_runtime_error) -> *mut std_exception {
        (base_ptr!(__p, __base) as *mut std_exception)
    }
}
impl Downcast<std_runtime_error> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_runtime_error {
        (derived_ptr!(__p, std_runtime_error, __base) as *mut std_runtime_error)
    }
}
impl Polymorphic for std_runtime_error {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_runtime_error) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_runtime_error {
    unsafe fn delete_virtual(__p: *mut std_runtime_error) {
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_runtime_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_runtime_error>) {
        let __p = (this.as_ptr() as *mut std_runtime_error);
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_runtime_error {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = (what.as_ptr() as *const Vec<libc::c_char>);
        std_exception::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write((*what).clone());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut what: *const libc::c_char) {
        std_exception::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write(
            std::slice::from_raw_parts(
                (what),
                (0..).take_while(|&i| *(what).add(i) != 0).count() + 1,
            )
            .to_vec(),
        );
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_runtime_error);
        return ((*this).__what).as_ptr();
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_runtime_error>>) {
        let _a0 = (_a0.as_ptr() as *const std_runtime_error);
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write(((*_a0).__what).clone());
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_runtime_error>) {
        let _a0 = (_a0.as_ptr() as *mut std_runtime_error);
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write(std::mem::replace((&mut (*_a0).__what), vec![0]));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Name {
    pub text: Vec<libc::c_char>,
}
impl Name {
    pub unsafe fn constructor_1(this: *mut Self, text: ParameterObject<Vec<libc::c_char>>) {
        let text = (text.as_ptr() as *mut Vec<libc::c_char>);
        (&raw mut (*this).text).write(std::mem::replace((&mut (*text)), vec![0]));
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let this = (this.as_ptr() as *const Name);
        return LvalueRef::bind(&(*this).text);
    }
    pub unsafe fn longer(this: LvalueRef<Const<Self>>, __return: *mut Name) {
        let this = (this.as_ptr() as *const Name);
        {
            temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
            Name::constructor_1(
                __return,
                ParameterObject::bind(temporary!(
                    __tmp_0 = {
                        let mut __tmp2 = (((*this).text).clone());
                        __tmp2.pop();
                        __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                            (c"x".as_ptr()),
                            (0..).position(|i| *(c"x".as_ptr()).add(i) == 0).unwrap(),
                        ));
                        __tmp2.push(0);
                        __tmp2
                    }
                )),
            )
        };
        return;
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Name>) {
        let _a0 = (_a0.as_ptr() as *mut Name);
        (&raw mut (*this).text).write(std::mem::replace((&mut (*_a0).text), vec![0]));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct Error {
    pub __base: std_runtime_error,
    pub message: Vec<libc::c_char>,
}
impl Error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<Error>(c"5Error"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, Error, __base.__base) as *mut Error);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Error>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return (base_ptr!(__p, __base) as *mut std_runtime_error).cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (base_ptr!(__p, __base.__base) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, Error, __base.__base) as *mut Error);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, Error, __base.__base) as *mut Error);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_runtime_error::what(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_exception),
                    std_runtime_error,
                    __base
                ) as *const std_runtime_error),
            ))
        },
    };
}
impl Upcast<std_runtime_error> for Error {
    unsafe fn upcast(__p: *mut Error) -> *mut std_runtime_error {
        (base_ptr!(__p, __base) as *mut std_runtime_error)
    }
}
impl Downcast<Error> for std_runtime_error {
    unsafe fn downcast(__p: *mut std_runtime_error) -> *mut Error {
        (derived_ptr!(__p, Error, __base) as *mut Error)
    }
}
impl Upcast<std_exception> for Error {
    unsafe fn upcast(__p: *mut Error) -> *mut std_exception {
        (base_ptr!(__p, __base.__base) as *mut std_exception)
    }
}
impl Downcast<Error> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut Error {
        (derived_ptr!(__p, Error, __base.__base) as *mut Error)
    }
}
impl Polymorphic for Error {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Error) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Error {
    unsafe fn delete_virtual(__p: *mut Error) {
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Error {
    unsafe fn destroy_virtual(this: LvalueRef<Error>) {
        let __p = (this.as_ptr() as *mut Error);
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Error {
    pub unsafe fn constructor_1(
        this: *mut Self,
        what: LvalueRef<Const<Vec<libc::c_char>>>,
        name: LvalueRef<Const<Name>>,
    ) {
        let what = (what.as_ptr() as *const Vec<libc::c_char>);
        let name = (name.as_ptr() as *const Name);
        std_runtime_error::constructor_1(&raw mut (*this).__base, LvalueRef::bind(what));
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&Error::__VTABLE_0));
        (&raw mut (*this).message).write({
            temporary!(__tmp_2: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                let mut __tmp2 = ({
                    let mut __s = ({
                        let mut __tmp2 = (match (
                            (temporary!(
                                __tmp_2 = std::slice::from_raw_parts(
                                    (c"error: ".as_ptr()),
                                    (0..)
                                        .take_while(|&i| *(c"error: ".as_ptr()).add(i) != 0)
                                        .count()
                                        + 1
                                )
                                .to_vec()
                            ) as *mut Vec<libc::c_char>),
                            { std_runtime_error::what(LvalueRef::bind(&raw const (*this).__base)) },
                        ) {
                            (__tmp_1, mut __tmp_3) => {
                                let mut __tmp2 = (std::mem::replace((&mut (*__tmp_1)), vec![0]));
                                __tmp2.pop();
                                __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                    (__tmp_3),
                                    (0..).position(|i| *(__tmp_3).add(i) == 0).unwrap(),
                                ));
                                __tmp2.push(0);
                                __tmp2
                            }
                        });
                        __tmp2.pop();
                        __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                            (c" [".as_ptr()),
                            (0..).position(|i| *(c" [".as_ptr()).add(i) == 0).unwrap(),
                        ));
                        __tmp2.push(0);
                        __tmp2
                    });
                    __s.append_chars(
                        (*((Name::get(LvalueRef::bind(&raw const (*name)))).as_ptr()
                            as *const Vec<libc::c_char>))
                            .chars(),
                    );
                    __s
                });
                __tmp2.pop();
                __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                    (c"]".as_ptr()),
                    (0..).position(|i| *(c"]".as_ptr()).add(i) == 0).unwrap(),
                ));
                __tmp2.push(0);
                __tmp2
            }
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<Error>>) {
        let _a0 = (_a0.as_ptr() as *const Error);
        std_runtime_error::constructor_4(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&Error::__VTABLE_0));
        (&raw mut (*this).message).write(((*_a0).message).clone());
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Error>) {
        let _a0 = (_a0.as_ptr() as *mut Error);
        std_runtime_error::constructor_5(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&Error::__VTABLE_0));
        (&raw mut (*this).message).write(std::mem::replace((&mut (*_a0).message), vec![0]));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Pair {
    pub first: Name,
    pub other: Name,
}
impl Pair {
    pub unsafe fn pick(this: LvalueRef<Const<Self>>, __return: *mut Name, mut b: bool) {
        let this = (this.as_ptr() as *const Pair);
        __return.write(
            (*if b {
                (&(*this).first as *const Name)
            } else {
                (&(*this).other as *const Name)
            })
            .clone(),
        );
        return;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        {
            temporary!(__tmp_4: Vec<libc::c_char> = ZeroInitialization::zero_init());
            Name::constructor_1(
                &raw mut (*this).first,
                ParameterObject::bind(temporary!(
                    __tmp_4 = std::slice::from_raw_parts(
                        (c"first".as_ptr()),
                        (0..)
                            .take_while(|&i| *(c"first".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec()
                )),
            )
        };
        {
            temporary!(__tmp_5: Vec<libc::c_char> = ZeroInitialization::zero_init());
            Name::constructor_1(
                &raw mut (*this).other,
                ParameterObject::bind(temporary!(
                    __tmp_5 = std::slice::from_raw_parts(
                        (c"other".as_ptr()),
                        (0..)
                            .take_while(|&i| *(c"other".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec()
                )),
            )
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Pair>) {
        let _a0 = (_a0.as_ptr() as *mut Pair);
        Name::constructor_4(&raw mut (*this).first, RvalueRef::bind(&mut (*_a0).first));
        Name::constructor_4(&raw mut (*this).other, RvalueRef::bind(&mut (*_a0).other));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(name, (Name), |name| {
        temporary!(__tmp_6: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Name::constructor_1(
            name,
            ParameterObject::bind(temporary!(
                __tmp_6 = std::slice::from_raw_parts(
                    (c"n".as_ptr()),
                    (0..).take_while(|&i| *(c"n".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            )),
        )
    });
    let mut copy: Vec<libc::c_char> = {
        temporary!(__tmp_7: Name = ZeroInitialization::zero_init());
        (*((Name::get(LvalueRef::bind(
            &(*(temporary!(
                __tmp_7,
                Name::longer(LvalueRef::bind(&raw const name), &raw mut __tmp_7,)
            ))),
        )))
        .as_ptr() as *const Vec<libc::c_char>))
            .clone()
    };
    let _dtor_copy = DestroyGuard::new(&raw mut copy);
    let mut assigned: Vec<libc::c_char> = vec![0];
    let _dtor_assigned = DestroyGuard::new(&raw mut assigned);
    {
        temporary!(__tmp_9: Name = ZeroInitialization::zero_init());
        temporary!(__tmp_8: Name = ZeroInitialization::zero_init());
        {
            assigned = ((*((Name::get(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_8,
                    Name::longer(
                        LvalueRef::bind(
                            &(*(temporary!(
                                __tmp_9,
                                Name::longer(LvalueRef::bind(&raw const name), &raw mut __tmp_9,)
                            )))
                        ),
                        &raw mut __tmp_8,
                    )
                ))),
            )))
            .as_ptr() as *const Vec<libc::c_char>))
                .clone());
        }
    };
    object!(error, (Error), |error| {
        temporary!(__tmp_10: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Error::constructor_1(
            error,
            LvalueRef::bind(temporary!(
                __tmp_10 = std::slice::from_raw_parts(
                    (c"what".as_ptr()),
                    (0..)
                        .take_while(|&i| *(c"what".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            )),
            LvalueRef::bind(&name),
        )
    });
    object!(pair, Pair::constructor_1());
    object!(a, (Name), |a| Pair::pick(
        LvalueRef::bind(&raw const pair),
        a,
        true,
    ));
    object!(b, (Name), |b| Pair::pick(
        LvalueRef::bind(&raw const pair),
        b,
        false,
    ));
    object!(c, (Name), |c| Pair::pick(
        LvalueRef::bind(&raw const pair),
        c,
        true,
    ));
    libc::printf(
        c"%s %s %s %s %s %s\n".as_ptr() as *const libc::c_char,
        ((copy).as_ptr()),
        ((assigned).as_ptr()),
        ((error.message).as_ptr()),
        ((a.text).as_ptr()),
        ((b.text).as_ptr()),
        ((c.text).as_ptr()),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
