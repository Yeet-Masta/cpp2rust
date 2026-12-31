extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std_exception {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std_exception_VTable>,
}
pub struct std_exception_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<std_exception>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std_exception>),
    pub __destroy: fn(Ptr<std_exception>),
    pub what: fn(LvalueRef<Const<std_exception>>) -> Ptr<i8>,
}
impl std_exception {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_exception>(c"St9exception"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| std_exception::what(LvalueRef::bind(__this.const_cast())),
    };
    pub fn what_virtual(this: LvalueRef<Const<std_exception>>) -> Ptr<i8> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().what;
        __f(this)
    }
}
impl Polymorphic for std_exception {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_exception>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_exception {
    fn delete_virtual(__p: Ptr<std_exception>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_exception {
    fn destroy_virtual(this: LvalueRef<std_exception>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_exception {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_exception>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::exception");
    }
}
impl Destructible for std_exception {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct itimerspec {
    #[offset(0)]
    #[byte_size(16)]
    pub it_interval: libcc2rs::Timespec,
    #[offset(16)]
    #[byte_size(16)]
    pub it_value: libcc2rs::Timespec,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct sigval {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl sigval {
    pub fn sival_int(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn sival_ptr(this: Ptr<Self>) -> Ptr<AnyPtr> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_runtime_error {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
    #[offset(8)]
    #[byte_size(32)]
    __what: Vec<i8>,
}
impl std_runtime_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_runtime_error>(c"St13runtime_error"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_runtime_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base)),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_runtime_error>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std_exception> for std_runtime_error {
    fn upcast(__p: Ptr<std_runtime_error>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_runtime_error> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_runtime_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
        })
    }
}
impl Polymorphic for std_runtime_error {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_runtime_error>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_runtime_error {
    fn delete_virtual(__p: Ptr<std_runtime_error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_runtime_error {
    fn destroy_virtual(this: LvalueRef<std_runtime_error>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_runtime_error {
    pub fn constructor_1(this: Ptr<Self>, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        std_exception::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what).write((*what.upgrade().deref()).clone());
    }
    pub fn constructor_2(this: Ptr<Self>, mut what: Ptr<i8>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what).write({
            let mut __bytes = (what).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
    }
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return (field_ref!(this, __what).decay());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_runtime_error>>) {
        let _a0 = _a0.const_cast();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what).write(((*_a0.upgrade().deref()).__what).clone());
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_runtime_error>) {
        let _a0 = _a0.as_pointer();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what)
            .write(field!(_a0, __what).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct Name {
    #[offset(0)]
    #[byte_size(32)]
    pub text: Vec<i8>,
}
impl Name {
    pub fn constructor_1(this: Ptr<Self>, text: ParameterObject<Vec<i8>>) {
        let text = text.as_pointer();
        field!(this, text).write(text.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<i8>>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ref!(this, text).as_pointer());
    }
    pub fn longer(this: LvalueRef<Const<Self>>, __return: Ptr<Name>) {
        let this = this.const_cast();
        {
            temporary!(__tmp_0: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            Name::constructor_1(
                __return.clone(),
                ParameterObject::bind(temporary!(
                    __tmp_0 = Rc::new(RefCell::new({
                        let mut r = (this.with(|__s| __s.text.clone()));
                        r.pop();
                        (Ptr::<i8>::from_string_literal(b"x"))
                            .with_c_str(|__s| r.extend_from_slice(__s));
                        r.push(0);
                        r
                    }))
                )),
            )
        };
        return;
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Name>) {
        let _a0 = _a0.as_pointer();
        field!(this, text).write(field!(_a0, text).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(72)]
pub struct Error {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_runtime_error,
    #[offset(40)]
    #[byte_size(32)]
    pub message: Vec<i8>,
}
impl Error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<Error>(c"5Error"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<Error>(offset_of_field!(Error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Error>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<Error>(offset_of_field!(Error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<Error>(offset_of_field!(Error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_runtime_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base)),
            ))
        },
    };
}
impl Upcast<std_runtime_error> for Error {
    fn upcast(__p: Ptr<Error>) -> Ptr<std_runtime_error> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Error> for std_runtime_error {
    fn downcast(__p: Ptr<std_runtime_error>) -> Ptr<Error> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Error>(offset_of_field!(Error, __base)))
    }
}
impl Upcast<std_exception> for Error {
    fn upcast(__p: Ptr<Error>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<Error> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<Error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<Error>(offset_of_field!(Error, __base))
        })
    }
}
impl Polymorphic for Error {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Error>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Error {
    fn delete_virtual(__p: Ptr<Error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Error {
    fn destroy_virtual(this: LvalueRef<Error>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Error {
    pub fn constructor_1(
        this: Ptr<Self>,
        what: LvalueRef<Const<Vec<i8>>>,
        name: LvalueRef<Const<Name>>,
    ) {
        let what = what.const_cast();
        let name = name.const_cast();
        std_runtime_error::constructor_1(field_ptr!(this, __base), LvalueRef::bind((what).clone()));
        field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&Error::__VTABLE_0));
        field!(this, message).write({
            let mut __tmp2 = ({
                let mut __s = ({
                    let mut __tmp2 = ({
                        let mut __tmp2 = ({
                            let mut __bytes =
                                (Ptr::<i8>::from_string_literal(b"error: ")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        });
                        __tmp2.pop();
                        ({ std_runtime_error::what(LvalueRef::bind(field_ptr!(this, __base))) })
                            .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                        __tmp2.push(0);
                        __tmp2
                    });
                    __tmp2.pop();
                    (Ptr::<i8>::from_string_literal(b" ["))
                        .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                    __tmp2.push(0);
                    __tmp2
                });
                __s.append_chars(
                    (*({ Name::get(LvalueRef::bind((name).clone())) })
                        .const_cast()
                        .upgrade()
                        .deref())
                    .chars(),
                );
                __s
            });
            __tmp2.pop();
            (Ptr::<i8>::from_string_literal(b"]")).with_c_str(|__s| __tmp2.extend_from_slice(__s));
            __tmp2.push(0);
            __tmp2
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Error>>) {
        let _a0 = _a0.const_cast();
        std_runtime_error::constructor_4(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&Error::__VTABLE_0));
        field!(this, message).write(((*_a0.upgrade().deref()).message).clone());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Error>) {
        let _a0 = _a0.as_pointer();
        std_runtime_error::constructor_5(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&Error::__VTABLE_0));
        field!(this, message)
            .write(field!(_a0, message).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(64)]
pub struct Pair {
    #[offset(0)]
    #[byte_size(32)]
    pub first: Name,
    #[offset(32)]
    #[byte_size(32)]
    pub other: Name,
}
impl Pair {
    pub fn pick(this: LvalueRef<Const<Self>>, __return: Ptr<Name>, mut b: bool) {
        let this = this.const_cast();
        __return.write(if b {
            ((*this.upgrade().deref()).first).clone()
        } else {
            ((*this.upgrade().deref()).other).clone()
        });
        return;
    }
    pub fn constructor_1(this: Ptr<Self>) {
        {
            temporary!(__tmp_1: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            Name::constructor_1(
                field_ptr!(this, first),
                ParameterObject::bind(temporary!(
                    __tmp_1 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"first")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
            )
        };
        {
            temporary!(__tmp_2: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            Name::constructor_1(
                field_ptr!(this, other),
                ParameterObject::bind(temporary!(
                    __tmp_2 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"other")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
            )
        };
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Pair>) {
        let _a0 = _a0.as_pointer();
        Name::constructor_4(
            field_ptr!(this, first),
            RvalueRef::bind(field_ptr!(_a0, first)),
        );
        Name::constructor_4(
            field_ptr!(this, other),
            RvalueRef::bind(field_ptr!(_a0, other)),
        );
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(name, (Name), |name| {
        temporary!(__tmp_3: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Name::constructor_1(
            name.clone(),
            ParameterObject::bind(temporary!(
                __tmp_3 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"n")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            )),
        )
    });
    let copy: Value<Vec<i8>> = Rc::new(RefCell::new({
        temporary!(__tmp_4: Value<Name > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (*({
            Name::get(LvalueRef::bind(temporary!(
                __tmp_4,
                ({ Name::longer(LvalueRef::bind(name.as_pointer()), __tmp_4.as_pointer(),) })
            )))
        })
        .const_cast()
        .upgrade()
        .deref())
        .clone()
    }));
    let _dtor_copy = DestroyGuard::new(&copy);
    let assigned: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_assigned = DestroyGuard::new(&assigned);
    {
        temporary!(__tmp_6: Value<Name > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<Name > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            (*assigned.borrow_mut()) = {
                ((*({
                    Name::get(LvalueRef::bind(temporary!(
                        __tmp_5,
                        ({
                            Name::longer(
                                LvalueRef::bind(temporary!(
                                    __tmp_6,
                                    ({
                                        Name::longer(
                                            LvalueRef::bind(name.as_pointer()),
                                            __tmp_6.as_pointer(),
                                        )
                                    })
                                )),
                                __tmp_5.as_pointer(),
                            )
                        })
                    )))
                })
                .const_cast()
                .upgrade()
                .deref())
                .clone())
            };
        }
    };
    object!(error, (Error), |error| {
        temporary!(__tmp_7: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Error::constructor_1(
            error.clone(),
            LvalueRef::bind(temporary!(
                __tmp_7 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"what")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            )),
            LvalueRef::bind(name.as_pointer()),
        )
    });
    object!(pair, Pair::constructor_1());
    object!(a, (Name), |a| ({
        Pair::pick(LvalueRef::bind(pair.as_pointer()), a.clone(), true)
    }));
    object!(b, (Name), |b| ({
        Pair::pick(LvalueRef::bind(pair.as_pointer()), b.clone(), false)
    }));
    object!(c, (Name), |c| ({
        Pair::pick(LvalueRef::bind(pair.as_pointer()), c.clone(), true)
    }));
    printf!(
        b"%s %s %s %s %s %s\n",
        (copy.decay()),
        (assigned.decay()),
        (field_ref!(error.as_pointer(), message).decay()),
        (field_ref!(a.as_pointer(), text).decay()),
        (field_ref!(b.as_pointer(), text).decay()),
        (field_ref!(c.as_pointer(), text).decay())
    );
    return 0;
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
