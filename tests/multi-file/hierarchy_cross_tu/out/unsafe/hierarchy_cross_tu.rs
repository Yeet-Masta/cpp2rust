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
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Shape {
    pub __vptr: VPtr<Shape_VTable>,
}
pub struct Shape_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Shape, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Shape),
    pub __destroy: unsafe fn(*mut Shape),
    pub area: unsafe fn(LvalueRef<Const<Shape>>) -> i32,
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
        area: |__this| pure_virtual_call(),
    };
    pub unsafe fn area_virtual(this: LvalueRef<Const<Shape>>) -> i32 {
        let __f = (*(this.as_ptr() as *const Shape)).__vptr.get().area;
        __f(this)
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
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Shape::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Shape>>) {
        let _a0 = (_a0.as_ptr() as *const Shape);
        (&raw mut (*this).__vptr).write(VPtr::new(&Shape::__VTABLE_0));
    }
}
impl Destructible for Shape {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Shape);
        (&raw mut (*this).__vptr).write(VPtr::new(&Shape::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
pub unsafe fn area_of_0(shape: LvalueRef<Const<Shape>>) -> i32 {
    let shape = (shape.as_ptr() as *const Shape);
    return Shape::area_virtual(LvalueRef::bind(&raw const (*shape)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut square: *mut Shape = make_square_1(3);
    assert!(((area_of_0(LvalueRef::bind(&(*square)),)) == (9)));
    {
        let __p = square;
        if !__p.is_null() {
            let __p = (__p as *mut Shape);
            let __f = (*__p).__vptr.get().__delete;
            __f(__p);
        }
    };
    assert!(((use_circle_2()) == (12)));
    return 0;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct Square {
    pub __base: Shape,
    pub side: i32,
}
impl Square {
    const __VTABLE_0: Shape_VTable = Shape_VTable {
        __type: TypeInfo::of::<Square>(c"6Square"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, Square, __base) as *mut Square);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Square>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Shape>() {
                return (base_ptr!(__p, __base) as *mut Shape).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, Square, __base) as *mut Square);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, Square, __base) as *mut Square);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        area: |__this| unsafe {
            Square::area(LvalueRef::bind(
                (derived_ptr!((__this.as_ptr() as *const Shape), Square, __base) as *const Square),
            ))
        },
    };
    pub unsafe fn area_virtual(this: LvalueRef<Const<Square>>) -> i32 {
        Shape::area_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const Square), __base) as *const Shape),
        ))
    }
}
impl Upcast<Shape> for Square {
    unsafe fn upcast(__p: *mut Square) -> *mut Shape {
        (base_ptr!(__p, __base) as *mut Shape)
    }
}
impl Downcast<Square> for Shape {
    unsafe fn downcast(__p: *mut Shape) -> *mut Square {
        (derived_ptr!(__p, Square, __base) as *mut Square)
    }
}
impl Polymorphic for Square {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Square) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut Shape);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Square {
    unsafe fn delete_virtual(__p: *mut Square) {
        let __p = (base_ptr!(__p, __base) as *mut Shape);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Square {
    unsafe fn destroy_virtual(this: LvalueRef<Square>) {
        let __p = (this.as_ptr() as *mut Square);
        let __p = (base_ptr!(__p, __base) as *mut Shape);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Square {
    pub unsafe fn constructor_1(this: *mut Self, mut side: i32) {
        Shape::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Square::__VTABLE_0));
        (&raw mut (*this).side).write(side);
    }
    pub unsafe fn area(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const Square);
        return (((*this).side) * ((*this).side));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<Square>>) {
        let _a0 = (_a0.as_ptr() as *const Square);
        Shape::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Square::__VTABLE_0));
        (&raw mut (*this).side).write((*_a0).side);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Square>) {
        let _a0 = (_a0.as_ptr() as *mut Square);
        Shape::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Square::__VTABLE_0));
        (&raw mut (*this).side).write((*_a0).side);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct Circle {
    pub __base: Shape,
    pub radius: i32,
}
impl Circle {
    const __VTABLE_0: Shape_VTable = Shape_VTable {
        __type: TypeInfo::of::<Circle>(c"6Circle"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, Circle, __base) as *mut Circle);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Circle>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Shape>() {
                return (base_ptr!(__p, __base) as *mut Shape).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, Circle, __base) as *mut Circle);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, Circle, __base) as *mut Circle);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        area: |__this| unsafe {
            Circle::area(LvalueRef::bind(
                (derived_ptr!((__this.as_ptr() as *const Shape), Circle, __base) as *const Circle),
            ))
        },
    };
    pub unsafe fn area_virtual(this: LvalueRef<Const<Circle>>) -> i32 {
        Shape::area_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const Circle), __base) as *const Shape),
        ))
    }
}
impl Upcast<Shape> for Circle {
    unsafe fn upcast(__p: *mut Circle) -> *mut Shape {
        (base_ptr!(__p, __base) as *mut Shape)
    }
}
impl Downcast<Circle> for Shape {
    unsafe fn downcast(__p: *mut Shape) -> *mut Circle {
        (derived_ptr!(__p, Circle, __base) as *mut Circle)
    }
}
impl Polymorphic for Circle {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Circle) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut Shape);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Circle {
    unsafe fn delete_virtual(__p: *mut Circle) {
        let __p = (base_ptr!(__p, __base) as *mut Shape);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Circle {
    unsafe fn destroy_virtual(this: LvalueRef<Circle>) {
        let __p = (this.as_ptr() as *mut Circle);
        let __p = (base_ptr!(__p, __base) as *mut Shape);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Circle {
    pub unsafe fn area(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const Circle);
        return (((3) * ((*this).radius)) * ((*this).radius));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Circle>>) {
        let _a0 = (_a0.as_ptr() as *const Circle);
        Shape::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Circle::__VTABLE_0));
        (&raw mut (*this).radius).write((*_a0).radius);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Circle>) {
        let _a0 = (_a0.as_ptr() as *mut Circle);
        Shape::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Circle::__VTABLE_0));
        (&raw mut (*this).radius).write((*_a0).radius);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Shape::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Circle::__VTABLE_0));
        (&raw mut (*this).radius).write(2);
    }
}
pub unsafe fn make_square_1(mut side: i32) -> *mut Shape {
    return (base_ptr!(
        {
            let __p: *mut Square = Box::leak(Box::new(<Square>::zero_init()));
            Square::constructor_1(__p, side);
            __p
        },
        __base
    ) as *mut Shape);
}
pub unsafe fn use_circle_2() -> i32 {
    let mut shape: *mut Shape = (base_ptr!(
        {
            let __p: *mut Circle = Box::leak(Box::new(<Circle>::zero_init()));
            Circle::constructor_1(__p);
            __p
        },
        __base
    ) as *mut Shape);
    let mut area: i32 = if !({
        let __p = shape;
        if __p.is_null() {
            std::ptr::null_mut()
        } else {
            let __p = (__p as *mut Shape);
            let __f = (*__p).__vptr.get().__cast;
            (__f(__p, ::std::any::TypeId::of::<Square>()) as *mut Square)
        }
    })
    .is_null()
    {
        -1_i32
    } else {
        Shape::area_virtual(LvalueRef::bind(&raw const (*(shape).cast_const())))
    };
    {
        let __p = shape;
        if !__p.is_null() {
            let __p = (__p as *mut Shape);
            let __f = (*__p).__vptr.get().__delete;
            __f(__p);
        }
    };
    return area;
}
pub unsafe fn __cpp2rust_init_globals() {}
