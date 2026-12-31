extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct Shape {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Shape_VTable>,
}
pub struct Shape_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Shape>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Shape>),
    pub __destroy: fn(Ptr<Shape>),
    pub area: fn(LvalueRef<Const<Shape>>) -> i32,
}
impl Shape {
    const __VTABLE_0: Shape_VTable = Shape_VTable {
        __type: TypeInfo::of::<Shape>(c"5Shape"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Shape>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        area: |__this| pure_virtual_call(),
    };
    pub fn area_virtual(this: LvalueRef<Const<Shape>>) -> i32 {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().area;
        __f(this)
    }
}
impl Polymorphic for Shape {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Shape>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Shape {
    fn delete_virtual(__p: Ptr<Shape>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Shape {
    fn destroy_virtual(this: LvalueRef<Shape>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Shape {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Shape::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Shape>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Shape::__VTABLE_0));
    }
}
impl Destructible for Shape {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&Shape::__VTABLE_0));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
pub fn area_of_0(shape: LvalueRef<Const<Shape>>) -> i32 {
    let shape = shape.const_cast();
    return ({ Shape::area_virtual(LvalueRef::bind((shape).clone())) });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut square: Ptr<Shape> = ({ make_square_1(3) });
    assert!((({ area_of_0(LvalueRef::bind((square).clone()),) }) == 9));
    {
        let __p = (square).clone();
        if !__p.is_null() {
            let __p = __p.clone();
            let __f = __p.with(|__s| __s.__vptr).get().__delete;
            __f(__p);
        }
    };
    assert!((({ use_circle_2() }) == 12));
    return 0;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct Square {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Shape,
    #[offset(8)]
    pub side: i32,
}
impl Square {
    const __VTABLE_0: Shape_VTable = Shape_VTable {
        __type: TypeInfo::of::<Square>(c"6Square"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Square>(offset_of_field!(Square, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Square>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Shape>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Square>(offset_of_field!(Square, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<Square>(offset_of_field!(Square, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        area: |__this| {
            Square::area(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<Square>(offset_of_field!(Square, __base)),
            ))
        },
    };
    pub fn area_virtual(this: LvalueRef<Const<Square>>) -> i32 {
        Shape::area_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<Shape> for Square {
    fn upcast(__p: Ptr<Square>) -> Ptr<Shape> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Square> for Shape {
    fn downcast(__p: Ptr<Shape>) -> Ptr<Square> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Square>(offset_of_field!(Square, __base)))
    }
}
impl Polymorphic for Square {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Square>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Square {
    fn delete_virtual(__p: Ptr<Square>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Square {
    fn destroy_virtual(this: LvalueRef<Square>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Square {
    pub fn constructor_1(this: Ptr<Self>, mut side: i32) {
        Shape::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Square::__VTABLE_0));
        field!(this, side).write(side);
    }
    pub fn area(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return (this.with(|__s| __s.side) * this.with(|__s| __s.side));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Square>>) {
        let _a0 = _a0.const_cast();
        Shape::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Square::__VTABLE_0));
        field!(this, side).write(_a0.with(|__s| __s.side));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Square>) {
        let _a0 = _a0.as_pointer();
        Shape::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Square::__VTABLE_0));
        field!(this, side).write({ (*_a0.upgrade().deref()).side });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct Circle {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Shape,
    #[offset(8)]
    pub radius: i32,
}
impl Circle {
    const __VTABLE_0: Shape_VTable = Shape_VTable {
        __type: TypeInfo::of::<Circle>(c"6Circle"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Circle>(offset_of_field!(Circle, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Circle>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Shape>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Circle>(offset_of_field!(Circle, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<Circle>(offset_of_field!(Circle, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        area: |__this| {
            Circle::area(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<Circle>(offset_of_field!(Circle, __base)),
            ))
        },
    };
    pub fn area_virtual(this: LvalueRef<Const<Circle>>) -> i32 {
        Shape::area_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<Shape> for Circle {
    fn upcast(__p: Ptr<Circle>) -> Ptr<Shape> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Circle> for Shape {
    fn downcast(__p: Ptr<Shape>) -> Ptr<Circle> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Circle>(offset_of_field!(Circle, __base)))
    }
}
impl Polymorphic for Circle {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Circle>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Circle {
    fn delete_virtual(__p: Ptr<Circle>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Circle {
    fn destroy_virtual(this: LvalueRef<Circle>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Circle {
    pub fn area(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return ((3 * this.with(|__s| __s.radius)) * this.with(|__s| __s.radius));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Circle>>) {
        let _a0 = _a0.const_cast();
        Shape::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Circle::__VTABLE_0));
        field!(this, radius).write(_a0.with(|__s| __s.radius));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Circle>) {
        let _a0 = _a0.as_pointer();
        Shape::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Circle::__VTABLE_0));
        field!(this, radius).write({ (*_a0.upgrade().deref()).radius });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Shape::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Circle::__VTABLE_0));
        field!(this, radius).write(2);
    }
}
pub fn make_square_1(mut side: i32) -> Ptr<Shape> {
    return ({
        let __p = Ptr::alloc(<Square as ZeroInitialization>::zero_init());
        Square::constructor_1(__p.clone(), side);
        __p
    })
    .map_non_null(|__p| field_ptr!(__p, __base));
}
pub fn use_circle_2() -> i32 {
    let mut shape: Ptr<Shape> = ({
        let __p = Ptr::alloc(<Circle as ZeroInitialization>::zero_init());
        Circle::constructor_1(__p.clone());
        __p
    })
    .map_non_null(|__p| field_ptr!(__p, __base));
    let mut area: i32 = if !({
        let __p = (shape).clone();
        if __p.is_null() {
            Ptr::<Square>::null()
        } else {
            let __p = __p.clone();
            let __f = __p.with(|__s| __s.__vptr).get().__cast;
            __f(__p.clone(), ::std::any::TypeId::of::<Square>())
                .map_or(Ptr::<Square>::null(), |__r| *__r.downcast().unwrap())
        }
    })
    .is_null()
    {
        -1_i32
    } else {
        ({ Shape::area_virtual(LvalueRef::bind((shape).clone())) })
    };
    {
        let __p = (shape).clone();
        if !__p.is_null() {
            let __p = __p.clone();
            let __f = __p.with(|__s| __s.__vptr).get().__delete;
            __f(__p);
        }
    };
    return area;
}
pub fn __cpp2rust_init_globals() {}
