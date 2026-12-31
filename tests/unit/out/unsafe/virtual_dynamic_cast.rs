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
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Shape {
    pub __vptr: VPtr<Shape_VTable>,
    pub name: Vec<libc::c_char>,
}
pub struct Shape_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Shape, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Shape),
    pub __destroy: unsafe fn(*mut Shape),
    pub hello: unsafe fn(LvalueRef<Const<Shape>>),
    pub area: unsafe fn(LvalueRef<Const<Shape>>) -> f64,
    pub scaled: unsafe fn(LvalueRef<Const<Shape>>, f64) -> f64,
}
impl Shape {
    const __VTABLE_0: Shape_VTable = Shape_VTable {
        __type: TypeInfo::of::<Shape>(c"5Shape"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Shape>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        hello: |__this| unsafe { Shape::hello(LvalueRef::bind((__this.as_ptr() as *const Shape))) },
        area: |__this| pure_virtual_call(),
        scaled: |__this, __a0| unsafe {
            Shape::scaled(LvalueRef::bind((__this.as_ptr() as *const Shape)), __a0)
        },
    };
    pub unsafe fn hello_virtual(this: LvalueRef<Const<Shape>>) {
        let __f = (*(this.as_ptr() as *const Shape)).__vptr.get().hello;
        __f(this)
    }
    pub unsafe fn area_virtual(this: LvalueRef<Const<Shape>>) -> f64 {
        let __f = (*(this.as_ptr() as *const Shape)).__vptr.get().area;
        __f(this)
    }
    pub unsafe fn scaled_virtual(this: LvalueRef<Const<Shape>>, __a0: f64) -> f64 {
        let __f = (*(this.as_ptr() as *const Shape)).__vptr.get().scaled;
        __f(this, __a0)
    }
}
impl Polymorphic for Shape {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Shape) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut Shape);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Shape {
    unsafe fn delete_virtual(__p: *mut Shape) {
        let __p = (__p as *mut Shape);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Shape {
    unsafe fn destroy_virtual(this: LvalueRef<Shape>) {
        let __p = (this.as_ptr() as *mut Shape);
        let __p = (__p as *mut Shape);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Shape {
    pub unsafe fn constructor_1(this: *mut Self, n: ParameterObject<Vec<libc::c_char>>) {
        let n = (n.as_ptr() as *mut Vec<libc::c_char>);
        (&raw mut (*this).__vptr).write(VPtr::new(&Shape::__VTABLE_0));
        (&raw mut (*this).name).write((*n).clone());
        libc::printf(
            c"S(%s) ".as_ptr() as *const libc::c_char,
            (((*this).name).as_ptr()),
        );
        Shape::hello_virtual(LvalueRef::bind((this).cast_const()));
    }
    pub unsafe fn hello(this: LvalueRef<Const<Self>>) {
        let this = (this.as_ptr() as *const Shape);
        libc::printf(c"shape ".as_ptr() as *const libc::c_char);
    }
    pub unsafe fn scaled(this: LvalueRef<Const<Self>>, mut k: f64) -> f64 {
        let this = (this.as_ptr() as *const Shape);
        return ((Shape::area_virtual(LvalueRef::bind(this))) * (k));
    }
    pub unsafe fn twice(this: LvalueRef<Const<Self>>) -> f64 {
        let this = (this.as_ptr() as *const Shape);
        return Shape::scaled_virtual(LvalueRef::bind(this), 2_f64);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<Shape>>) {
        let _a0 = (_a0.as_ptr() as *const Shape);
        (&raw mut (*this).__vptr).write(VPtr::new(&Shape::__VTABLE_0));
        (&raw mut (*this).name).write(((*_a0).name).clone());
    }
}
impl Destructible for Shape {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Shape);
        (&raw mut (*this).__vptr).write(VPtr::new(&Shape::__VTABLE_0));
        libc::printf(
            c"~S(%s) ".as_ptr() as *const libc::c_char,
            (((*this).name).as_ptr()),
        );
        Shape::hello_virtual(LvalueRef::bind((this).cast_const()));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).name));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Sq {
    pub __base: Shape,
    pub s: f64,
}
impl Sq {
    const __VTABLE_0: Shape_VTable = Shape_VTable {
        __type: TypeInfo::of::<Sq>(c"2Sq"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, Sq, __base) as *mut Sq);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Sq>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Shape>() {
                return (base_ptr!(__p, __base) as *mut Shape).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, Sq, __base) as *mut Sq);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, Sq, __base) as *mut Sq);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        hello: |__this| unsafe {
            Sq::hello(LvalueRef::bind(
                (derived_ptr!((__this.as_ptr() as *const Shape), Sq, __base) as *const Sq),
            ))
        },
        area: |__this| unsafe {
            Sq::area(LvalueRef::bind(
                (derived_ptr!((__this.as_ptr() as *const Shape), Sq, __base) as *const Sq),
            ))
        },
        scaled: |__this, __a0| unsafe {
            Shape::scaled(LvalueRef::bind((__this.as_ptr() as *const Shape)), __a0)
        },
    };
    pub unsafe fn hello_virtual(this: LvalueRef<Const<Sq>>) {
        Shape::hello_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const Sq), __base) as *const Shape),
        ))
    }
    pub unsafe fn area_virtual(this: LvalueRef<Const<Sq>>) -> f64 {
        Shape::area_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const Sq), __base) as *const Shape),
        ))
    }
}
impl Upcast<Shape> for Sq {
    unsafe fn upcast(__p: *mut Sq) -> *mut Shape {
        (base_ptr!(__p, __base) as *mut Shape)
    }
}
impl Downcast<Sq> for Shape {
    unsafe fn downcast(__p: *mut Shape) -> *mut Sq {
        (derived_ptr!(__p, Sq, __base) as *mut Sq)
    }
}
impl Polymorphic for Sq {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Sq) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut Shape);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Sq {
    unsafe fn delete_virtual(__p: *mut Sq) {
        let __p = (base_ptr!(__p, __base) as *mut Shape);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Sq {
    unsafe fn destroy_virtual(this: LvalueRef<Sq>) {
        let __p = (this.as_ptr() as *mut Sq);
        let __p = (base_ptr!(__p, __base) as *mut Shape);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Sq {
    pub unsafe fn constructor_1(this: *mut Self, mut s: f64) {
        {
            temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
            Shape::constructor_1(
                &raw mut (*this).__base,
                ParameterObject::bind(temporary!(
                    __tmp_0 = std::slice::from_raw_parts(
                        (c"sq".as_ptr()),
                        (0..).take_while(|&i| *(c"sq".as_ptr()).add(i) != 0).count() + 1
                    )
                    .to_vec()
                )),
            )
        };
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Sq::__VTABLE_0));
        (&raw mut (*this).s).write(s);
        Sq::hello_virtual(LvalueRef::bind((this).cast_const()));
    }
    pub unsafe fn hello(this: LvalueRef<Const<Self>>) {
        let this = (this.as_ptr() as *const Sq);
        libc::printf(c"sq%.0f ".as_ptr() as *const libc::c_char, ((*this).s));
    }
    pub unsafe fn area(this: LvalueRef<Const<Self>>) -> f64 {
        let this = (this.as_ptr() as *const Sq);
        return (((*this).s) * ((*this).s));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<Sq>>) {
        let _a0 = (_a0.as_ptr() as *const Sq);
        Shape::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Sq::__VTABLE_0));
        (&raw mut (*this).s).write((*_a0).s);
    }
}
impl Destructible for Sq {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Sq);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Sq::__VTABLE_0));
        libc::printf(c"~Sq ".as_ptr() as *const libc::c_char);
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct Cube {
    pub __base: Sq,
    pub v: CxxVector<i32>,
}
impl Cube {
    const __VTABLE_0: Shape_VTable = Shape_VTable {
        __type: TypeInfo::of::<Cube>(c"4Cube"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, Cube, __base.__base) as *mut Cube);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Cube>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Sq>() {
                return (base_ptr!(__p, __base) as *mut Sq).cast();
            }
            if __type == ::std::any::TypeId::of::<Shape>() {
                return (base_ptr!(__p, __base.__base) as *mut Shape).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, Cube, __base.__base) as *mut Cube);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, Cube, __base.__base) as *mut Cube);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        hello: |__this| unsafe {
            Cube::hello(LvalueRef::bind(
                (derived_ptr!((__this.as_ptr() as *const Shape), Cube, __base.__base)
                    as *const Cube),
            ))
        },
        area: |__this| unsafe {
            Cube::area(LvalueRef::bind(
                (derived_ptr!((__this.as_ptr() as *const Shape), Cube, __base.__base)
                    as *const Cube),
            ))
        },
        scaled: |__this, __a0| unsafe {
            Cube::scaled(
                LvalueRef::bind(
                    (derived_ptr!((__this.as_ptr() as *const Shape), Cube, __base.__base)
                        as *const Cube),
                ),
                __a0,
            )
        },
    };
    pub unsafe fn area_virtual(this: LvalueRef<Const<Cube>>) -> f64 {
        Shape::area_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const Cube), __base.__base) as *const Shape),
        ))
    }
    pub unsafe fn scaled_virtual(this: LvalueRef<Const<Cube>>, __a0: f64) -> f64 {
        Shape::scaled_virtual(
            LvalueRef::bind(
                (base_ptr!((this.as_ptr() as *const Cube), __base.__base) as *const Shape),
            ),
            __a0,
        )
    }
    pub unsafe fn hello_virtual(this: LvalueRef<Const<Cube>>) {
        Shape::hello_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const Cube), __base.__base) as *const Shape),
        ))
    }
}
impl Upcast<Sq> for Cube {
    unsafe fn upcast(__p: *mut Cube) -> *mut Sq {
        (base_ptr!(__p, __base) as *mut Sq)
    }
}
impl Downcast<Cube> for Sq {
    unsafe fn downcast(__p: *mut Sq) -> *mut Cube {
        (derived_ptr!(__p, Cube, __base) as *mut Cube)
    }
}
impl Upcast<Shape> for Cube {
    unsafe fn upcast(__p: *mut Cube) -> *mut Shape {
        (base_ptr!(__p, __base.__base) as *mut Shape)
    }
}
impl Downcast<Cube> for Shape {
    unsafe fn downcast(__p: *mut Shape) -> *mut Cube {
        (derived_ptr!(__p, Cube, __base.__base) as *mut Cube)
    }
}
impl Polymorphic for Cube {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Cube) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base.__base) as *mut Shape);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Cube {
    unsafe fn delete_virtual(__p: *mut Cube) {
        let __p = (base_ptr!(__p, __base.__base) as *mut Shape);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Cube {
    unsafe fn destroy_virtual(this: LvalueRef<Cube>) {
        let __p = (this.as_ptr() as *mut Cube);
        let __p = (base_ptr!(__p, __base.__base) as *mut Shape);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Cube {
    pub unsafe fn constructor_1(this: *mut Self, mut s: f64) {
        Sq::constructor_1(&raw mut (*this).__base, s);
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&Cube::__VTABLE_0));
        Constructor::construct(
            (&raw mut (*this).v),
            ((3_usize), (&mut (1)).bind_lvalue_const()),
        );
    }
    pub unsafe fn area(this: LvalueRef<Const<Self>>) -> f64 {
        let this = (this.as_ptr() as *const Cube);
        return ((6_f64) * (Sq::area(LvalueRef::bind(&raw const (*this).__base))));
    }
    pub unsafe fn scaled(this: LvalueRef<Const<Self>>, mut k: f64) -> f64 {
        let this = (this.as_ptr() as *const Cube);
        return ((Shape::scaled(LvalueRef::bind(&raw const (*this).__base.__base), k))
            + ((((*this).v).size()) as f64));
    }
    pub unsafe fn hello(this: LvalueRef<Const<Self>>) {
        let this = (this.as_ptr() as *const Cube);
        libc::printf(c"cube ".as_ptr() as *const libc::c_char);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<Cube>>) {
        let _a0 = (_a0.as_ptr() as *const Cube);
        Sq::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&Cube::__VTABLE_0));
        Constructor::construct((&raw mut (*this).v), ((&(*_a0).v).bind_lvalue_const(),));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Cube>) {
        let _a0 = (_a0.as_ptr() as *mut Cube);
        Sq::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&Cube::__VTABLE_0));
        Constructor::construct((&raw mut (*this).v), ((&mut (*_a0).v).bind_rvalue(),));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
pub struct Printer {
    pub __vptr: VPtr<Printer_VTable>,
    pub n: i32,
}
pub struct Printer_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Printer, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Printer),
    pub __destroy: unsafe fn(*mut Printer),
    pub print: unsafe fn(LvalueRef<Printer>, *const libc::c_char),
}
impl Printer {
    const __VTABLE_0: Printer_VTable = Printer_VTable {
        __type: TypeInfo::of::<Printer>(c"7Printer"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Printer>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = __this;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        print: |__this, __a0| unsafe {
            Printer::print(LvalueRef::bind((__this.as_ptr() as *mut Printer)), __a0)
        },
    };
    pub unsafe fn print_virtual(this: LvalueRef<Printer>, __a0: *const libc::c_char) {
        let __f = (*(this.as_ptr() as *mut Printer)).__vptr.get().print;
        __f(this, __a0)
    }
}
impl Polymorphic for Printer {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Printer) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut Printer);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Printer {
    unsafe fn delete_virtual(__p: *mut Printer) {
        let __p = (__p as *mut Printer);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Printer {
    unsafe fn destroy_virtual(this: LvalueRef<Printer>) {
        let __p = (this.as_ptr() as *mut Printer);
        let __p = (__p as *mut Printer);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Printer {
    pub unsafe fn print(this: LvalueRef<Self>, mut s: *const libc::c_char) {
        let this = (this.as_ptr() as *mut Printer);
        libc::printf(
            c"[%s%d] ".as_ptr() as *const libc::c_char,
            (s),
            ((*this).n.postfix_inc()),
        );
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Printer>>) {
        let _a0 = (_a0.as_ptr() as *const Printer);
        (&raw mut (*this).__vptr).write(VPtr::new(&Printer::__VTABLE_0));
        (&raw mut (*this).n).write((*_a0).n);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Printer::__VTABLE_0));
        (&raw mut (*this).n).write(0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct Both {
    pub __base: Printer,
    pub __base_1: Sq,
}
impl Both {
    const __VTABLE_0: Printer_VTable = Printer_VTable {
        __type: TypeInfo::of::<Both>(c"4Both"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, Both, __base) as *mut Both);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Both>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Printer>() {
                return (base_ptr!(__p, __base) as *mut Printer).cast();
            }
            if __type == ::std::any::TypeId::of::<Sq>() {
                return (base_ptr!(__p, __base_1) as *mut Sq).cast();
            }
            if __type == ::std::any::TypeId::of::<Shape>() {
                return (base_ptr!(__p, __base_1.__base) as *mut Shape).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, Both, __base) as *mut Both);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, Both, __base) as *mut Both);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        print: |__this, __a0| unsafe {
            Both::print(
                LvalueRef::bind(
                    (derived_ptr!((__this.as_ptr() as *mut Printer), Both, __base) as *mut Both),
                ),
                __a0,
            )
        },
    };
    const __VTABLE_1: Shape_VTable = Shape_VTable {
        __type: TypeInfo::of::<Both>(c"4Both"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, Both, __base_1.__base) as *mut Both);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Both>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Printer>() {
                return (base_ptr!(__p, __base) as *mut Printer).cast();
            }
            if __type == ::std::any::TypeId::of::<Sq>() {
                return (base_ptr!(__p, __base_1) as *mut Sq).cast();
            }
            if __type == ::std::any::TypeId::of::<Shape>() {
                return (base_ptr!(__p, __base_1.__base) as *mut Shape).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, Both, __base_1.__base) as *mut Both);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, Both, __base_1.__base) as *mut Both);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        hello: |__this| unsafe {
            Sq::hello(LvalueRef::bind(
                (derived_ptr!((__this.as_ptr() as *const Shape), Sq, __base) as *const Sq),
            ))
        },
        area: |__this| unsafe {
            Both::area(LvalueRef::bind(
                (derived_ptr!((__this.as_ptr() as *const Shape), Both, __base_1.__base)
                    as *const Both),
            ))
        },
        scaled: |__this, __a0| unsafe {
            Shape::scaled(LvalueRef::bind((__this.as_ptr() as *const Shape)), __a0)
        },
    };
    pub unsafe fn print_virtual(this: LvalueRef<Both>, __a0: *const libc::c_char) {
        Printer::print_virtual(
            LvalueRef::bind((base_ptr!((this.as_ptr() as *mut Both), __base) as *mut Printer)),
            __a0,
        )
    }
    pub unsafe fn area_virtual(this: LvalueRef<Const<Both>>) -> f64 {
        Shape::area_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const Both), __base_1.__base) as *const Shape),
        ))
    }
}
impl Upcast<Printer> for Both {
    unsafe fn upcast(__p: *mut Both) -> *mut Printer {
        (base_ptr!(__p, __base) as *mut Printer)
    }
}
impl Downcast<Both> for Printer {
    unsafe fn downcast(__p: *mut Printer) -> *mut Both {
        (derived_ptr!(__p, Both, __base) as *mut Both)
    }
}
impl Upcast<Sq> for Both {
    unsafe fn upcast(__p: *mut Both) -> *mut Sq {
        (base_ptr!(__p, __base_1) as *mut Sq)
    }
}
impl Downcast<Both> for Sq {
    unsafe fn downcast(__p: *mut Sq) -> *mut Both {
        (derived_ptr!(__p, Both, __base_1) as *mut Both)
    }
}
impl Upcast<Shape> for Both {
    unsafe fn upcast(__p: *mut Both) -> *mut Shape {
        (base_ptr!(__p, __base_1.__base) as *mut Shape)
    }
}
impl Downcast<Both> for Shape {
    unsafe fn downcast(__p: *mut Shape) -> *mut Both {
        (derived_ptr!(__p, Both, __base_1.__base) as *mut Both)
    }
}
impl Polymorphic for Both {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Both) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut Printer);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Both {
    unsafe fn delete_virtual(__p: *mut Both) {
        let __p = (base_ptr!(__p, __base) as *mut Printer);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Both {
    unsafe fn destroy_virtual(this: LvalueRef<Both>) {
        let __p = (this.as_ptr() as *mut Both);
        let __p = (base_ptr!(__p, __base) as *mut Printer);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Both {
    pub unsafe fn constructor_1(this: *mut Self) {
        Printer::constructor_1(&raw mut (*this).__base);
        Sq::constructor_1(&raw mut (*this).__base_1, 2_f64);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Both::__VTABLE_0));
        (&raw mut (*this).__base_1.__base.__vptr).write(VPtr::new(&Both::__VTABLE_1));
    }
    pub unsafe fn print(this: LvalueRef<Self>, mut s: *const libc::c_char) {
        let this = (this.as_ptr() as *mut Both);
        Printer::print(LvalueRef::bind(&raw mut (*this).__base), s);
        libc::printf(
            c"both%.0f ".as_ptr() as *const libc::c_char,
            (Both::area_virtual(LvalueRef::bind((this).cast_const()))),
        );
    }
    pub unsafe fn area(this: LvalueRef<Const<Self>>) -> f64 {
        let this = (this.as_ptr() as *const Both);
        return 42_f64;
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<Both>>) {
        let _a0 = (_a0.as_ptr() as *const Both);
        Printer::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        Sq::constructor_3(&raw mut (*this).__base_1, LvalueRef::bind(&(*_a0).__base_1));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Both::__VTABLE_0));
        (&raw mut (*this).__base_1.__base.__vptr).write(VPtr::new(&Both::__VTABLE_1));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Both>) {
        let _a0 = (_a0.as_ptr() as *mut Both);
        Printer::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        Sq::constructor_3(
            &raw mut (*this).__base_1,
            LvalueRef::bind(&mut (*_a0).__base_1),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Both::__VTABLE_0));
        (&raw mut (*this).__base_1.__base.__vptr).write(VPtr::new(&Both::__VTABLE_1));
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
        let mut p: [*mut Shape; 3] = [
            (base_ptr!(
                {
                    let __p: *mut Sq = Box::leak(Box::new(<Sq>::zero_init()));
                    Sq::constructor_1(__p, 2_f64);
                    __p
                },
                __base
            ) as *mut Shape),
            (base_ptr!(
                {
                    let __p: *mut Cube = Box::leak(Box::new(<Cube>::zero_init()));
                    Cube::constructor_1(__p, 3_f64);
                    __p
                },
                __base.__base
            ) as *mut Shape),
            (base_ptr!(
                {
                    let __p: *mut Both = Box::leak(Box::new(<Both>::zero_init()));
                    Both::constructor_1(__p);
                    __p
                },
                __base_1.__base
            ) as *mut Shape),
        ];
        libc::printf(c"\n".as_ptr() as *const libc::c_char);
        {
            let mut __begin1: *mut *mut Shape = p.as_mut_ptr();
            let mut __end1: *mut *mut Shape = p.as_mut_ptr().offset((3_i64) as isize);
            'loop_: for _ in Iterator::new(
                (&mut __begin1).bind_lvalue(),
                (&mut __end1).bind_lvalue_const(),
            ) {
                let mut q: *mut Shape = (*__begin1);
                libc::printf(
                    c"%.0f %.0f %.0f ".as_ptr() as *const libc::c_char,
                    (Shape::area_virtual(LvalueRef::bind(&raw const (*(q).cast_const())))),
                    (Shape::scaled_virtual(LvalueRef::bind(&raw const (*(q).cast_const())), 3_f64)),
                    (Shape::twice(LvalueRef::bind(&raw const (*(q).cast_const())))),
                );
                Shape::hello_virtual(LvalueRef::bind(&raw const (*(q).cast_const())));
            }
        }
        libc::printf(c"\n".as_ptr() as *const libc::c_char);
        {
            let mut __begin1: *mut *mut Shape = p.as_mut_ptr();
            let mut __end1: *mut *mut Shape = p.as_mut_ptr().offset((3_i64) as isize);
            'loop_: for _ in Iterator::new(
                (&mut __begin1).bind_lvalue(),
                (&mut __end1).bind_lvalue_const(),
            ) {
                let mut q: *mut Shape = (*__begin1);
                {
                    let __p = q;
                    if !__p.is_null() {
                        let __p = (__p as *mut Shape);
                        let __f = (*__p).__vptr.get().__delete;
                        __f(__p);
                    }
                };
            }
        }
        libc::printf(c"\n".as_ptr() as *const libc::c_char);
    }
    {
        object!(b, Both::constructor_1());
        let p: *mut Printer = &mut b.__base;
        Printer::print_virtual(LvalueRef::bind(&raw mut (*p)), c"x".as_ptr());
        let mut pp: *mut Printer = (&mut b.__base as *mut Printer);
        Printer::print_virtual(LvalueRef::bind(&raw mut (*pp)), c"y".as_ptr());
        let s: *mut Shape = &mut b.__base_1.__base;
        libc::printf(
            c"%.0f ".as_ptr() as *const libc::c_char,
            (Shape::twice(LvalueRef::bind(&raw const (*s)))),
        );
        let mut bb: *mut Both = {
            let __p = (s);
            if __p.is_null() {
                std::ptr::null_mut()
            } else {
                let __p = (__p as *mut Shape);
                let __f = (*__p).__vptr.get().__cast;
                (__f(__p, ::std::any::TypeId::of::<Both>()) as *mut Both)
            }
        };
        Both::print_virtual(LvalueRef::bind(&raw mut (*bb)), c"z".as_ptr());
        libc::printf(
            c"%d ".as_ptr() as *const libc::c_char,
            ((({
                let __p = (s);
                if __p.is_null() {
                    std::ptr::null_mut()
                } else {
                    let __p = (__p as *mut Shape);
                    let __f = (*__p).__vptr.get().__cast;
                    (__f(__p, ::std::any::TypeId::of::<Cube>()) as *mut Cube)
                }
            })
            .is_null()) as i32),
        );
        let mut side: *mut Printer = {
            let __p = (s);
            if __p.is_null() {
                std::ptr::null_mut()
            } else {
                let __p = (__p as *mut Shape);
                let __f = (*__p).__vptr.get().__cast;
                (__f(__p, ::std::any::TypeId::of::<Printer>()) as *mut Printer)
            }
        };
        Printer::print_virtual(LvalueRef::bind(&raw mut (*side)), c"w".as_ptr());
        let sq: *mut Sq = {
            let __p = {
                let __p = p;
                if __p.is_null() {
                    std::ptr::null_mut()
                } else {
                    let __p = (__p as *mut Printer);
                    let __f = (*__p).__vptr.get().__cast;
                    (__f(__p, ::std::any::TypeId::of::<Sq>()) as *mut Sq)
                }
            };
            assert!(!__p.is_null(), "std::bad_cast");
            __p
        };
        libc::printf(c"%.0f ".as_ptr() as *const libc::c_char, ((*sq).s));
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        object!(v, (CxxVector<*mut Shape>), |v| Constructor::construct(
            (v),
            ()
        ));
        {
            let mut i: i32 = 1;
            'loop_: while ((i) < (4)) {
                'for_body: {
                    CxxVector::push_back(
                        (&mut v).bind_lvalue(),
                        (base_ptr!(
                            if (((i) % (2)) != 0) {
                                (base_ptr!(
                                    {
                                        let __p: *mut Cube =
                                            Box::leak(Box::new(<Cube>::zero_init()));
                                        Cube::constructor_1(__p, (i as f64));
                                        __p
                                    },
                                    __base
                                ) as *mut Sq)
                            } else {
                                {
                                    let __p: *mut Sq = Box::leak(Box::new(<Sq>::zero_init()));
                                    Sq::constructor_1(__p, (i as f64));
                                    __p
                                }
                            },
                            __base
                        ) as *mut Shape),
                    );
                }
                i.postfix_inc();
            }
        }
        let mut t: f64 = 0_f64;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((v).size())) {
                'for_body: {
                    t += Shape::area_virtual(LvalueRef::bind(
                        &raw const (*(*(v).element((i))).cast_const()),
                    ));
                    {
                        let mut c: *mut Cube = {
                            let __p = (*(v).element((i)));
                            if __p.is_null() {
                                std::ptr::null_mut()
                            } else {
                                let __p = (__p as *mut Shape);
                                let __f = (*__p).__vptr.get().__cast;
                                (__f(__p, ::std::any::TypeId::of::<Cube>()) as *mut Cube)
                            }
                        };
                        if !(c).is_null() {
                            t += ((((*c).v).size()) as f64);
                        }
                    }
                }
                i.postfix_inc();
            }
        }
        libc::printf(c"%.0f\n".as_ptr() as *const libc::c_char, (t));
        {
            let mut __begin1: RandomAccessIterator<*mut Shape> = (v).begin();
            let mut __end1: RandomAccessIterator<*mut Shape> = (v).end();
            'loop_: for _ in Iterator::new(
                (&mut __begin1).bind_lvalue(),
                (&mut __end1).bind_lvalue_const(),
            ) {
                let mut s: *mut Shape =
                    (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                        as *mut *mut Shape));
                {
                    let __p = s;
                    if !__p.is_null() {
                        let __p = (__p as *mut Shape);
                        let __f = (*__p).__vptr.get().__delete;
                        __f(__p);
                    }
                };
            }
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        let mut p: *mut Printer = (base_ptr!(
            {
                let __p: *mut Both = Box::leak(Box::new(<Both>::zero_init()));
                Both::constructor_1(__p);
                __p
            },
            __base
        ) as *mut Printer);
        Printer::print_virtual(LvalueRef::bind(&raw mut (*p)), c"d".as_ptr());
        {
            let __p = p;
            if !__p.is_null() {
                let __p = (__p as *mut Printer);
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        object!(a, Sq::constructor_1(1_f64));
        object!(c, Cube::constructor_1(5_f64));
        assign!(a = c.__base);
        let r: *mut Shape = &mut a.__base;
        libc::printf(
            c"%.0f ".as_ptr() as *const libc::c_char,
            (Shape::area_virtual(LvalueRef::bind(&raw const (*r)))),
        );
        object!(cp, Sq::constructor_3(LvalueRef::bind(&c.__base)));
        let r2: *mut Shape = &mut cp.__base;
        libc::printf(
            c"%.0f ".as_ptr() as *const libc::c_char,
            (Shape::area_virtual(LvalueRef::bind(&raw const (*r2)))),
        );
        Shape::hello_virtual(LvalueRef::bind(&raw const (*r)));
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
