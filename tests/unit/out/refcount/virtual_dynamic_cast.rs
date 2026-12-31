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
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(40)]
pub struct Shape {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Shape_VTable>,
    #[offset(8)]
    #[byte_size(32)]
    pub name: Vec<i8>,
}
pub struct Shape_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Shape>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Shape>),
    pub __destroy: fn(Ptr<Shape>),
    pub hello: fn(LvalueRef<Const<Shape>>),
    pub area: fn(LvalueRef<Const<Shape>>) -> f64,
    pub scaled: fn(LvalueRef<Const<Shape>>, f64) -> f64,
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
        hello: |__this| Shape::hello(LvalueRef::bind(__this.const_cast())),
        area: |__this| pure_virtual_call(),
        scaled: |__this, __a0| Shape::scaled(LvalueRef::bind(__this.const_cast()), __a0),
    };
    pub fn hello_virtual(this: LvalueRef<Const<Shape>>) {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().hello;
        __f(this)
    }
    pub fn area_virtual(this: LvalueRef<Const<Shape>>) -> f64 {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().area;
        __f(this)
    }
    pub fn scaled_virtual(this: LvalueRef<Const<Shape>>, __a0: f64) -> f64 {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().scaled;
        __f(this, __a0)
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
    pub fn constructor_1(this: Ptr<Self>, n: ParameterObject<Vec<i8>>) {
        let n = n.as_pointer();
        field!(this, __vptr).write(VPtr::new(&Shape::__VTABLE_0));
        field!(this, name).write((*n.upgrade().deref()).clone());
        printf!(b"S(%s) ", (field_ref!(this, name).decay()));
        ({ Shape::hello_virtual(LvalueRef::bind(this.clone())) });
    }
    pub fn hello(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        printf!(b"shape ");
    }
    pub fn scaled(this: LvalueRef<Const<Self>>, mut k: f64) -> f64 {
        let this = this.const_cast();
        return (({ Shape::area_virtual(LvalueRef::bind(this.clone())) }) * k);
    }
    pub fn twice(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return ({ Shape::scaled_virtual(LvalueRef::bind(this.clone()), 2_f64) });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Shape>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Shape::__VTABLE_0));
        field!(this, name).write(((*_a0.upgrade().deref()).name).clone());
    }
}
impl Destructible for Shape {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&Shape::__VTABLE_0));
        printf!(b"~S(%s) ", (field_ref!(this, name).decay()));
        ({ Shape::hello_virtual(LvalueRef::bind(this.clone())) });
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, name)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(48)]
pub struct Sq {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: Shape,
    #[offset(40)]
    pub s: f64,
}
impl Sq {
    const __VTABLE_0: Shape_VTable = Shape_VTable {
        __type: TypeInfo::of::<Sq>(c"2Sq"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Sq>(offset_of_field!(Sq, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Sq>() {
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
            let __p = (__this).derived_ptr::<Sq>(offset_of_field!(Sq, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<Sq>(offset_of_field!(Sq, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        hello: |__this| {
            Sq::hello(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<Sq>(offset_of_field!(Sq, __base)),
            ))
        },
        area: |__this| {
            Sq::area(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<Sq>(offset_of_field!(Sq, __base)),
            ))
        },
        scaled: |__this, __a0| Shape::scaled(LvalueRef::bind(__this.const_cast()), __a0),
    };
    pub fn hello_virtual(this: LvalueRef<Const<Sq>>) {
        Shape::hello_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn area_virtual(this: LvalueRef<Const<Sq>>) -> f64 {
        Shape::area_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<Shape> for Sq {
    fn upcast(__p: Ptr<Sq>) -> Ptr<Shape> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Sq> for Shape {
    fn downcast(__p: Ptr<Shape>) -> Ptr<Sq> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Sq>(offset_of_field!(Sq, __base)))
    }
}
impl Polymorphic for Sq {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Sq>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Sq {
    fn delete_virtual(__p: Ptr<Sq>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Sq {
    fn destroy_virtual(this: LvalueRef<Sq>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Sq {
    pub fn constructor_1(this: Ptr<Self>, mut s: f64) {
        {
            temporary!(__tmp_0: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            Shape::constructor_1(
                field_ptr!(this, __base),
                ParameterObject::bind(temporary!(
                    __tmp_0 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"sq")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
            )
        };
        field!(field!(this, __base), __vptr).write(VPtr::new(&Sq::__VTABLE_0));
        field!(this, s).write(s);
        ({ Sq::hello_virtual(LvalueRef::bind(this.clone())) });
    }
    pub fn hello(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        printf!(b"sq%.0f ", this.with(|__s| __s.s));
    }
    pub fn area(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return (this.with(|__s| __s.s) * this.with(|__s| __s.s));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Sq>>) {
        let _a0 = _a0.const_cast();
        Shape::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Sq::__VTABLE_0));
        field!(this, s).write(_a0.with(|__s| __s.s));
    }
}
impl Destructible for Sq {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(&Sq::__VTABLE_0));
        printf!(b"~Sq ");
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(72)]
pub struct Cube {
    #[offset(0)]
    #[byte_size(48)]
    pub __base: Sq,
    #[offset(48)]
    #[byte_size(24)]
    pub v: CxxVector<i32>,
}
impl Cube {
    const __VTABLE_0: Shape_VTable = Shape_VTable {
        __type: TypeInfo::of::<Cube>(c"4Cube"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<Sq>(offset_of_field!(Sq, __base))
                .derived_ptr::<Cube>(offset_of_field!(Cube, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Cube>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Sq>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<Shape>() {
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
                .derived_ptr::<Sq>(offset_of_field!(Sq, __base))
                .derived_ptr::<Cube>(offset_of_field!(Cube, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<Sq>(offset_of_field!(Sq, __base))
                .derived_ptr::<Cube>(offset_of_field!(Cube, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        hello: |__this| {
            Cube::hello(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<Sq>(offset_of_field!(Sq, __base))
                    .derived_ptr::<Cube>(offset_of_field!(Cube, __base)),
            ))
        },
        area: |__this| {
            Cube::area(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<Sq>(offset_of_field!(Sq, __base))
                    .derived_ptr::<Cube>(offset_of_field!(Cube, __base)),
            ))
        },
        scaled: |__this, __a0| {
            Cube::scaled(
                LvalueRef::bind(
                    (__this.const_cast())
                        .derived_ptr::<Sq>(offset_of_field!(Sq, __base))
                        .derived_ptr::<Cube>(offset_of_field!(Cube, __base)),
                ),
                __a0,
            )
        },
    };
    pub fn area_virtual(this: LvalueRef<Const<Cube>>) -> f64 {
        Shape::area_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
        ))
    }
    pub fn scaled_virtual(this: LvalueRef<Const<Cube>>, __a0: f64) -> f64 {
        Shape::scaled_virtual(
            LvalueRef::bind(
                (this.const_cast()).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
            ),
            __a0,
        )
    }
    pub fn hello_virtual(this: LvalueRef<Const<Cube>>) {
        Shape::hello_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
        ))
    }
}
impl Upcast<Sq> for Cube {
    fn upcast(__p: Ptr<Cube>) -> Ptr<Sq> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Cube> for Sq {
    fn downcast(__p: Ptr<Sq>) -> Ptr<Cube> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Cube>(offset_of_field!(Cube, __base)))
    }
}
impl Upcast<Shape> for Cube {
    fn upcast(__p: Ptr<Cube>) -> Ptr<Shape> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<Cube> for Shape {
    fn downcast(__p: Ptr<Shape>) -> Ptr<Cube> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<Sq>(offset_of_field!(Sq, __base))
                .derived_ptr::<Cube>(offset_of_field!(Cube, __base))
        })
    }
}
impl Polymorphic for Cube {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Cube>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Cube {
    fn delete_virtual(__p: Ptr<Cube>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Cube {
    fn destroy_virtual(this: LvalueRef<Cube>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Cube {
    pub fn constructor_1(this: Ptr<Self>, mut s: f64) {
        Sq::constructor_1(field_ptr!(this, __base), s);
        field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&Cube::__VTABLE_0));
        CxxVector::construct((field_ptr!(this, v)), ((3_usize), (1)));
    }
    pub fn area(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return (6_f64 * ({ Sq::area(LvalueRef::bind(field_ptr!(this, __base))) }));
    }
    pub fn scaled(this: LvalueRef<Const<Self>>, mut k: f64) -> f64 {
        let this = this.const_cast();
        return (({
            Shape::scaled(
                LvalueRef::bind(field_ptr!(field_ptr!(this, __base), __base)),
                k,
            )
        }) + ((((*this.upgrade().deref()).v).size()) as f64));
    }
    pub fn hello(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        printf!(b"cube ");
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Cube>>) {
        let _a0 = _a0.const_cast();
        Sq::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&Cube::__VTABLE_0));
        CxxVector::construct(
            (field_ptr!(this, v)),
            ((field_ptr!(_a0, v)).bind_lvalue_const(),),
        );
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Cube>) {
        let _a0 = _a0.as_pointer();
        Sq::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&Cube::__VTABLE_0));
        CxxVector::construct((field_ptr!(this, v)), ((field_ptr!(_a0, v)).bind_rvalue(),));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct Printer {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Printer_VTable>,
    #[offset(8)]
    pub n: i32,
}
pub struct Printer_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Printer>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Printer>),
    pub __destroy: fn(Ptr<Printer>),
    pub print: fn(LvalueRef<Printer>, Ptr<i8>),
}
impl Printer {
    const __VTABLE_0: Printer_VTable = Printer_VTable {
        __type: TypeInfo::of::<Printer>(c"7Printer"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Printer>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = __this;
            __p.delete();
        },
        __destroy: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        print: |__this, __a0| Printer::print(LvalueRef::bind(__this.as_pointer()), __a0),
    };
    pub fn print_virtual(this: LvalueRef<Printer>, __a0: Ptr<i8>) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().print;
        __f(this, __a0)
    }
}
impl Polymorphic for Printer {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Printer>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Printer {
    fn delete_virtual(__p: Ptr<Printer>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Printer {
    fn destroy_virtual(this: LvalueRef<Printer>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Printer {
    pub fn print(this: LvalueRef<Self>, mut s: Ptr<i8>) {
        let this = this.as_pointer();
        printf!(
            b"[%s%d] ",
            (s).clone(),
            field!(this, n).with_mut(|__v| __v.postfix_inc())
        );
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Printer>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Printer::__VTABLE_0));
        field!(this, n).write(_a0.with(|__s| __s.n));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Printer::__VTABLE_0));
        field!(this, n).write(0);
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(64)]
pub struct Both {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: Printer,
    #[offset(16)]
    #[byte_size(48)]
    pub __base_1: Sq,
}
impl Both {
    const __VTABLE_0: Printer_VTable = Printer_VTable {
        __type: TypeInfo::of::<Both>(c"4Both"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Both>(offset_of_field!(Both, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Both>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Printer>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<Sq>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<Shape>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base_1), __base))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Both>(offset_of_field!(Both, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<Both>(offset_of_field!(Both, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        print: |__this, __a0| {
            Both::print(
                LvalueRef::bind(
                    (__this.as_pointer()).derived_ptr::<Both>(offset_of_field!(Both, __base)),
                ),
                __a0,
            )
        },
    };
    const __VTABLE_1: Shape_VTable = Shape_VTable {
        __type: TypeInfo::of::<Both>(c"4Both"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<Sq>(offset_of_field!(Sq, __base))
                .derived_ptr::<Both>(offset_of_field!(Both, __base_1));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Both>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Printer>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<Sq>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<Shape>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base_1), __base))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<Sq>(offset_of_field!(Sq, __base))
                .derived_ptr::<Both>(offset_of_field!(Both, __base_1));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<Sq>(offset_of_field!(Sq, __base))
                .derived_ptr::<Both>(offset_of_field!(Both, __base_1));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        hello: |__this| {
            Sq::hello(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<Sq>(offset_of_field!(Sq, __base)),
            ))
        },
        area: |__this| {
            Both::area(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<Sq>(offset_of_field!(Sq, __base))
                    .derived_ptr::<Both>(offset_of_field!(Both, __base_1)),
            ))
        },
        scaled: |__this, __a0| Shape::scaled(LvalueRef::bind(__this.const_cast()), __a0),
    };
    pub fn print_virtual(this: LvalueRef<Both>, __a0: Ptr<i8>) {
        Printer::print_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn area_virtual(this: LvalueRef<Const<Both>>) -> f64 {
        Shape::area_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base_1), __base)),
        ))
    }
}
impl Upcast<Printer> for Both {
    fn upcast(__p: Ptr<Both>) -> Ptr<Printer> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Both> for Printer {
    fn downcast(__p: Ptr<Printer>) -> Ptr<Both> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Both>(offset_of_field!(Both, __base)))
    }
}
impl Upcast<Sq> for Both {
    fn upcast(__p: Ptr<Both>) -> Ptr<Sq> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base_1))
    }
}
impl Downcast<Both> for Sq {
    fn downcast(__p: Ptr<Sq>) -> Ptr<Both> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Both>(offset_of_field!(Both, __base_1)))
    }
}
impl Upcast<Shape> for Both {
    fn upcast(__p: Ptr<Both>) -> Ptr<Shape> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base_1), __base))
    }
}
impl Downcast<Both> for Shape {
    fn downcast(__p: Ptr<Shape>) -> Ptr<Both> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<Sq>(offset_of_field!(Sq, __base))
                .derived_ptr::<Both>(offset_of_field!(Both, __base_1))
        })
    }
}
impl Polymorphic for Both {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Both>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Both {
    fn delete_virtual(__p: Ptr<Both>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Both {
    fn destroy_virtual(this: LvalueRef<Both>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Both {
    pub fn constructor_1(this: Ptr<Self>) {
        Printer::constructor_1(field_ptr!(this, __base));
        Sq::constructor_1(field_ptr!(this, __base_1), 2_f64);
        field!(field!(this, __base), __vptr).write(VPtr::new(&Both::__VTABLE_0));
        field!(field!(field!(this, __base_1), __base), __vptr).write(VPtr::new(&Both::__VTABLE_1));
    }
    pub fn print(this: LvalueRef<Self>, mut s: Ptr<i8>) {
        let this = this.as_pointer();
        ({ Printer::print(LvalueRef::bind(field_ptr!(this, __base)), (s).clone()) });
        printf!(
            b"both%.0f ",
            ({ Both::area_virtual(LvalueRef::bind(this.clone()),) })
        );
    }
    pub fn area(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return 42_f64;
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Both>>) {
        let _a0 = _a0.const_cast();
        Printer::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        Sq::constructor_3(
            field_ptr!(this, __base_1),
            LvalueRef::bind(field_ptr!(_a0, __base_1)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Both::__VTABLE_0));
        field!(field!(field!(this, __base_1), __base), __vptr).write(VPtr::new(&Both::__VTABLE_1));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Both>) {
        let _a0 = _a0.as_pointer();
        Printer::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        Sq::constructor_3(
            field_ptr!(this, __base_1),
            LvalueRef::bind(field_ptr!(_a0, __base_1)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Both::__VTABLE_0));
        field!(field!(field!(this, __base_1), __base), __vptr).write(VPtr::new(&Both::__VTABLE_1));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        let p: Value<Box<[Ptr<Shape>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
            ({
                let __p = Ptr::alloc(<Sq as ZeroInitialization>::zero_init());
                Sq::constructor_1(__p.clone(), 2_f64);
                __p
            })
            .map_non_null(|__p| field_ptr!(__p, __base)),
            ({
                let __p = Ptr::alloc(<Cube as ZeroInitialization>::zero_init());
                Cube::constructor_1(__p.clone(), 3_f64);
                __p
            })
            .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
            ({
                let __p = Ptr::alloc(<Both as ZeroInitialization>::zero_init());
                Both::constructor_1(__p.clone());
                __p
            })
            .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base_1), __base)),
        ])));
        printf!(b"\n");
        {
            let __begin1: Value<Ptr<Ptr<Shape>>> = Rc::new(RefCell::new(p.decay()));
            let __end1: Value<Ptr<Ptr<Shape>>> =
                Rc::new(RefCell::new(p.decay().offset((3_i64) as isize)));
            'loop_: for _ in Iterator::new(
                (__begin1.as_pointer()).bind_lvalue(),
                (__end1.as_pointer()).bind_lvalue_const(),
            ) {
                let mut q: Ptr<Shape> = ((*__begin1.borrow()).read());
                printf!(
                    b"%.0f %.0f %.0f ",
                    ({ Shape::area_virtual(LvalueRef::bind((q).clone()),) }),
                    ({ Shape::scaled_virtual(LvalueRef::bind((q).clone()), 3_f64,) }),
                    ({ Shape::twice(LvalueRef::bind((q).clone()),) })
                );
                ({ Shape::hello_virtual(LvalueRef::bind((q).clone())) });
            }
        }
        printf!(b"\n");
        {
            let __begin1: Value<Ptr<Ptr<Shape>>> = Rc::new(RefCell::new(p.decay()));
            let __end1: Value<Ptr<Ptr<Shape>>> =
                Rc::new(RefCell::new(p.decay().offset((3_i64) as isize)));
            'loop_: for _ in Iterator::new(
                (__begin1.as_pointer()).bind_lvalue(),
                (__end1.as_pointer()).bind_lvalue_const(),
            ) {
                let mut q: Ptr<Shape> = ((*__begin1.borrow()).read());
                {
                    let __p = (q).clone();
                    if !__p.is_null() {
                        let __p = __p.clone();
                        let __f = __p.with(|__s| __s.__vptr).get().__delete;
                        __f(__p);
                    }
                };
            }
        }
        printf!(b"\n");
    }
    {
        object!(b, Both::constructor_1());
        let p: Ptr<Printer> = field_ptr!(b.as_pointer(), __base);
        ({
            Printer::print_virtual(
                LvalueRef::bind((p).clone()),
                Ptr::<i8>::from_string_literal(b"x"),
            )
        });
        let mut pp: Ptr<Printer> = (field_ptr!(b.as_pointer(), __base));
        ({
            Printer::print_virtual(
                LvalueRef::bind((pp).clone()),
                Ptr::<i8>::from_string_literal(b"y"),
            )
        });
        let s: Ptr<Shape> = field_ptr!(field_ptr!(b.as_pointer(), __base_1), __base);
        printf!(b"%.0f ", ({ Shape::twice(LvalueRef::bind((s).clone()),) }));
        let mut bb: Ptr<Both> = {
            let __p = (s).clone();
            if __p.is_null() {
                Ptr::<Both>::null()
            } else {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__cast;
                __f(__p.clone(), ::std::any::TypeId::of::<Both>())
                    .map_or(Ptr::<Both>::null(), |__r| *__r.downcast().unwrap())
            }
        };
        ({
            Both::print_virtual(
                LvalueRef::bind((bb).clone()),
                Ptr::<i8>::from_string_literal(b"z"),
            )
        });
        printf!(
            b"%d ",
            ((({
                let __p = (s).clone();
                if __p.is_null() {
                    Ptr::<Cube>::null()
                } else {
                    let __p = __p.clone();
                    let __f = __p.with(|__s| __s.__vptr).get().__cast;
                    __f(__p.clone(), ::std::any::TypeId::of::<Cube>())
                        .map_or(Ptr::<Cube>::null(), |__r| *__r.downcast().unwrap())
                }
            })
            .is_null()) as i32)
        );
        let mut side: Ptr<Printer> = {
            let __p = (s).clone();
            if __p.is_null() {
                Ptr::<Printer>::null()
            } else {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__cast;
                __f(__p.clone(), ::std::any::TypeId::of::<Printer>())
                    .map_or(Ptr::<Printer>::null(), |__r| *__r.downcast().unwrap())
            }
        };
        ({
            Printer::print_virtual(
                LvalueRef::bind((side).clone()),
                Ptr::<i8>::from_string_literal(b"w"),
            )
        });
        let sq: Ptr<Sq> = {
            let __p = {
                let __p = (p).clone();
                if __p.is_null() {
                    Ptr::<Sq>::null()
                } else {
                    let __p = __p.clone();
                    let __f = __p.with(|__s| __s.__vptr).get().__cast;
                    __f(__p.clone(), ::std::any::TypeId::of::<Sq>())
                        .map_or(Ptr::<Sq>::null(), |__r| *__r.downcast().unwrap())
                }
            };
            assert!(!__p.is_null(), "std::bad_cast");
            __p
        };
        printf!(b"%.0f ", sq.with(|__s| __s.s));
    }
    printf!(b"\n");
    {
        object!(mut v, (CxxVector<Ptr<Shape>>), |v| CxxVector::construct(
            (v),
            ()
        ));
        {
            let mut i: i32 = 1;
            'loop_: while (i < 4) {
                'for_body: {
                    CxxVector::push_back(
                        (&mut v),
                        ((if ((i % 2) != 0) {
                            ({
                                let __p = Ptr::alloc(<Cube as ZeroInitialization>::zero_init());
                                Cube::constructor_1(__p.clone(), (i as f64));
                                __p
                            })
                            .map_non_null(|__p| field_ptr!(__p, __base))
                        } else {
                            {
                                let __p = Ptr::alloc(<Sq as ZeroInitialization>::zero_init());
                                Sq::constructor_1(__p.clone(), (i as f64));
                                __p
                            }
                        })
                        .map_non_null(|__p| field_ptr!(__p, __base))),
                    );
                }
                i.postfix_inc();
            }
        }
        let mut t: f64 = 0_f64;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < (v).size()) {
                'for_body: {
                    t += ({ Shape::area_virtual(LvalueRef::bind(((v).element((i)).read()))) });
                    {
                        let mut c: Ptr<Cube> = {
                            let __p = ((v).element((i)).read());
                            if __p.is_null() {
                                Ptr::<Cube>::null()
                            } else {
                                let __p = __p.clone();
                                let __f = __p.with(|__s| __s.__vptr).get().__cast;
                                __f(__p.clone(), ::std::any::TypeId::of::<Cube>())
                                    .map_or(Ptr::<Cube>::null(), |__r| *__r.downcast().unwrap())
                            }
                        };
                        if !(c).is_null() {
                            t += ((((*c.upgrade().deref()).v).size()) as f64);
                        }
                    }
                }
                i.postfix_inc();
            }
        }
        printf!(b"%.0f\n", t);
        {
            let __begin1: Value<RandomAccessIterator<Ptr<Shape>>> =
                Rc::new(RefCell::new((v).begin()));
            let __end1: Value<RandomAccessIterator<Ptr<Shape>>> = Rc::new(RefCell::new((v).end()));
            'loop_: for _ in Iterator::new(
                (__begin1.as_pointer()).bind_lvalue(),
                (__end1.as_pointer()).bind_lvalue_const(),
            ) {
                let mut s: Ptr<Shape> =
                    ((Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                        .as_pointer()
                        .read());
                {
                    let __p = (s).clone();
                    if !__p.is_null() {
                        let __p = __p.clone();
                        let __f = __p.with(|__s| __s.__vptr).get().__delete;
                        __f(__p);
                    }
                };
            }
        }
    }
    printf!(b"\n");
    {
        let mut p: Ptr<Printer> = ({
            let __p = Ptr::alloc(<Both as ZeroInitialization>::zero_init());
            Both::constructor_1(__p.clone());
            __p
        })
        .map_non_null(|__p| field_ptr!(__p, __base));
        ({
            Printer::print_virtual(
                LvalueRef::bind((p).clone()),
                Ptr::<i8>::from_string_literal(b"d"),
            )
        });
        {
            let __p = (p).clone();
            if !__p.is_null() {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
    printf!(b"\n");
    {
        object!(a, Sq::constructor_1(1_f64));
        object!(c, Cube::constructor_1(5_f64));
        assign!(a = *field_ptr!(c.as_pointer(), __base));
        let r: Ptr<Shape> = field_ptr!(a.as_pointer(), __base);
        printf!(
            b"%.0f ",
            ({ Shape::area_virtual(LvalueRef::bind((r).clone()),) })
        );
        object!(
            cp,
            Sq::constructor_3(LvalueRef::bind(field_ptr!(c.as_pointer(), __base)))
        );
        let r2: Ptr<Shape> = field_ptr!(cp.as_pointer(), __base);
        printf!(
            b"%.0f ",
            ({ Shape::area_virtual(LvalueRef::bind((r2).clone()),) })
        );
        ({ Shape::hello_virtual(LvalueRef::bind((r).clone())) });
    }
    printf!(b"\n");
    0
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
