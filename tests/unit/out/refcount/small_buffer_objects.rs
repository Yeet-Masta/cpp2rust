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
#[byte_size(16)]
pub struct Shape {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Shape_VTable>,
    #[offset(8)]
    pub id: i32,
}
pub struct Shape_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Shape>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Shape>),
    pub __destroy: fn(Ptr<Shape>),
    pub area: fn(LvalueRef<Const<Shape>>) -> f64,
    pub move_to: fn(LvalueRef<Shape>, AnyPtr) -> Ptr<Shape>,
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
        move_to: |__this, __a0| pure_virtual_call(),
    };
    pub fn area_virtual(this: LvalueRef<Const<Shape>>) -> f64 {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().area;
        __f(this)
    }
    pub fn move_to_virtual(this: LvalueRef<Shape>, __a0: AnyPtr) -> Ptr<Shape> {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().move_to;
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
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Shape>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Shape::__VTABLE_0));
        field!(this, id).write(_a0.with(|__s| __s.id));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Shape::__VTABLE_0));
        field!(this, id).write(1);
    }
}
impl Destructible for Shape {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&Shape::__VTABLE_0));
        {
            let __bytes = (Ptr::<i8>::from_string_literal(b"~S ")).to_c_u8_bytes();
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
        };
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct Sq {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: Shape,
    #[offset(16)]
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
        area: |__this| {
            Sq::area(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<Sq>(offset_of_field!(Sq, __base)),
            ))
        },
        move_to: |__this, __a0| {
            Sq::move_to(
                LvalueRef::bind(
                    (__this.as_pointer()).derived_ptr::<Sq>(offset_of_field!(Sq, __base)),
                ),
                __a0,
            )
        },
    };
    pub fn area_virtual(this: LvalueRef<Const<Sq>>) -> f64 {
        Shape::area_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn move_to_virtual(this: LvalueRef<Sq>, __a0: AnyPtr) -> Ptr<Shape> {
        Shape::move_to_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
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
        Shape::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Sq::__VTABLE_0));
        field!(this, s).write(s);
    }
    pub fn area(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return (this.with(|__s| __s.s) * this.with(|__s| __s.s));
    }
    pub fn move_to(this: LvalueRef<Self>, mut p: AnyPtr) -> Ptr<Shape> {
        let this = this.as_pointer();
        return ({
            let __p = (p).reinterpret_cast::<Sq>();
            Sq::constructor_4(__p.clone(), RvalueRef::bind((this).clone()));
            __p
        })
        .map_non_null(|__p| field_ptr!(__p, __base));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Sq>>) {
        let _a0 = _a0.const_cast();
        Shape::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Sq::__VTABLE_0));
        field!(this, s).write(_a0.with(|__s| __s.s));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Sq>) {
        let _a0 = _a0.as_pointer();
        Shape::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Sq::__VTABLE_0));
        field!(this, s).write({ (*_a0.upgrade().deref()).s });
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(48)]
pub struct Named {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: Shape,
    #[offset(16)]
    #[byte_size(32)]
    pub n: Vec<i8>,
}
impl Named {
    const __VTABLE_0: Shape_VTable = Shape_VTable {
        __type: TypeInfo::of::<Named>(c"5Named"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Named>(offset_of_field!(Named, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Named>() {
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
            let __p = (__this).derived_ptr::<Named>(offset_of_field!(Named, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<Named>(offset_of_field!(Named, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        area: |__this| {
            Named::area(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<Named>(offset_of_field!(Named, __base)),
            ))
        },
        move_to: |__this, __a0| {
            Named::move_to(
                LvalueRef::bind(
                    (__this.as_pointer()).derived_ptr::<Named>(offset_of_field!(Named, __base)),
                ),
                __a0,
            )
        },
    };
    pub fn area_virtual(this: LvalueRef<Const<Named>>) -> f64 {
        Shape::area_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn move_to_virtual(this: LvalueRef<Named>, __a0: AnyPtr) -> Ptr<Shape> {
        Shape::move_to_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl Upcast<Shape> for Named {
    fn upcast(__p: Ptr<Named>) -> Ptr<Shape> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Named> for Shape {
    fn downcast(__p: Ptr<Shape>) -> Ptr<Named> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Named>(offset_of_field!(Named, __base)))
    }
}
impl Polymorphic for Named {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Named>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Named {
    fn delete_virtual(__p: Ptr<Named>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Named {
    fn destroy_virtual(this: LvalueRef<Named>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Named {
    pub fn constructor_1(this: Ptr<Self>, n: ParameterObject<Vec<i8>>) {
        let n = n.as_pointer();
        Shape::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Named::__VTABLE_0));
        field!(this, n).write(n.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        field!(field!(this, __base), id).write(2);
    }
    pub fn area(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return ((((*this.upgrade().deref()).n).len() - 1) as f64);
    }
    pub fn move_to(this: LvalueRef<Self>, mut p: AnyPtr) -> Ptr<Shape> {
        let this = this.as_pointer();
        return ({
            let __p = (p).reinterpret_cast::<Named>();
            Named::constructor_3(__p.clone(), LvalueRef::bind((this).clone()));
            __p
        })
        .map_non_null(|__p| field_ptr!(__p, __base));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Named>>) {
        let _a0 = _a0.const_cast();
        Shape::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Named::__VTABLE_0));
        field!(this, n).write(((*_a0.upgrade().deref()).n).clone());
    }
}
impl Destructible for Named {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(&Named::__VTABLE_0));
        {
            {
                {
                    let __bytes = (Ptr::<i8>::from_string_literal(b"~N")).to_c_u8_bytes();
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_str(&string_bytes((&(*this.upgrade().deref()).n)))
                    });
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, n)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
impl Holder {
    pub fn constructor_1_1(this: Ptr<Self>, _a0: Tag<Sq>, a: RvalueRef<f64>) {
        let a = a.as_pointer();
        let _a0: Value<Tag<Sq>> = Rc::new(RefCell::new(_a0));
        field!(this, b_).write((0..64).map(|_| 0_u8).collect::<Box<[u8]>>());
        field!(this, p_).write(
            ({
                let __p = ((array_field_ptr!(this, b_)).to_any()).reinterpret_cast::<Sq>();
                Sq::constructor_1(__p.clone(), (a.read()));
                __p
            })
            .map_non_null(|__p| field_ptr!(__p, __base)),
        );
    }
}
impl Holder {
    pub fn constructor_1_2(this: Ptr<Self>, _a0: Tag<Named>, a: Ptr<i8>) {
        let _a0: Value<Tag<Named>> = Rc::new(RefCell::new(_a0));
        field!(this, b_).write((0..64).map(|_| 0_u8).collect::<Box<[u8]>>());
        field!(this, p_).write(({ let __p = ((array_field_ptr!(this , b_) ).to_any() ).reinterpret_cast::<Named >(); { temporary!(__tmp_0: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));Named::constructor_1(__p.clone(), ParameterObject::bind(temporary!(__tmp_0 = Rc::new(RefCell::new({let mut __bytes = (a ).to_c_bytes(); __bytes.push(0); __bytes} )))) ) } ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) );
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(80)]
pub struct Holder {
    #[offset(0)]
    #[byte_size(64)]
    #[array_len(64)]
    b_: Box<[u8]>,
    #[offset(64)]
    #[byte_size(8)]
    p_: Ptr<Shape>,
}
impl Holder {
    pub fn constructor_2(this: Ptr<Self>, o: RvalueRef<Holder>) {
        let o = o.as_pointer();
        field!(this, b_).write((0..64).map(|_| 0_u8).collect::<Box<[u8]>>());
        field!(this, p_).write(
            ({
                Shape::move_to_virtual(
                    LvalueRef::bind(o.with(|__s| __s.p_.clone())),
                    (array_field_ptr!(this, b_)).to_any(),
                )
            }),
        );
    }
    pub fn operator_arrow(this: LvalueRef<Self>) -> Ptr<Shape> {
        let this = this.as_pointer();
        return this.with(|__s| __s.p_.clone());
    }
    pub fn here(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ (this.with(|__s| __s.p_.clone())).to_any() } == {
            (array_field_ptr!(this, b_)).to_any()
        });
    }
}
impl Destructible for Holder {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ Shape::destroy_virtual(LvalueRef::bind(this.with(|__s| __s.p_.clone()))) });
    }
}
impl Fn_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ {
    pub fn constructor_1_1(this: Ptr<Self>, f: FnPtr<fn(Ptr<Vec<i8>>, i32)>) {
        let f: Value<FnPtr<fn(Ptr<Vec<i8>>, i32)>> = Rc::new(RefCell::new(f));
        field!(this, b_).write(<std_aligned_storage_48__16__type>::default());
        field!(this, o_).write(( { Fn_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::ops_1_class__lambda_at_small_buffer_objects_cpp_84_26_ ( ) } ) );
        const _: () = assert!((40usize <= 48_usize), "sizeof(F) <= 48");;
        {
            let __p = ((field_ptr!(this, b_)).to_any())
                .reinterpret_cast::<FnPtr<fn(Ptr<Vec<i8>>, i32)>>();
            (__p.clone()).write((*f.borrow()).move_from());
            __p
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(24)]
struct Fn_std_basic_string_char___int___Ops {
    #[offset(0)]
    #[byte_size(8)]
    pub call: FnPtr<fn(Ptr<Vec<i8>>, AnyPtr, i32)>,
    #[offset(8)]
    #[byte_size(8)]
    pub destroy: FnPtr<fn(AnyPtr)>,
    #[offset(16)]
    #[byte_size(8)]
    pub copy: FnPtr<fn(AnyPtr, AnyPtr)>,
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(64)]
pub struct Fn_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ {
    #[offset(0)]
    #[byte_size(48)]
    b_: std_aligned_storage_48__16__type,
    #[offset(48)]
    #[byte_size(8)]
    o_: Ptr<Fn_std_basic_string_char___int___Ops>,
}
impl Fn_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ {
    pub fn constructor_2(
        this: Ptr<Self>,
        x: LvalueRef<
            Const<Fn_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>,
        >,
    ) {
        let x = x.const_cast();
        field!(this, b_).write(<std_aligned_storage_48__16__type>::default());
        field!(this, o_).write(x.with(|__s| __s.o_.clone()));
        ({
            this.with(|__s| __s.o_.clone())
                .with(|__s| __s.copy.clone())
                .call(
                    (field_ptr!(x, b_)).to_any(),
                    (field_ptr!(this, b_)).to_any(),
                )
        });
    }
    pub fn operator_call(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>, mut a: i32) {
        let this = this.const_cast();
        ({
            this.with(|__s| __s.o_.clone())
                .with(|__s| __s.call.clone())
                .call(__return.clone(), (field_ptr!(this, b_)).to_any(), a)
        });
        return;
    }
    fn ops_1_class__lambda_at_small_buffer_objects_cpp_84_26_()
    -> Ptr<Fn_std_basic_string_char___int___Ops> {
        return (o_0.with(|v| v.as_pointer()));
    }
}
impl Destructible for Fn_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            this.with(|__s| __s.o_.clone())
                .with(|__s| __s.destroy.clone())
                .call((field_ptr!(this, b_)).to_any())
        });
    }
}
impl Fn_int__int__ {
    pub fn constructor_1_1(this: Ptr<Self>, f: FnPtr<fn(i32) -> i32>) {
        let f: Value<FnPtr<fn(i32) -> i32>> = Rc::new(RefCell::new(f));
        field!(this, b_).write(<std_aligned_storage_48__16__type>::default());
        field!(this, o_)
            .write(({ Fn_int__int__::ops_1_class__lambda_at_small_buffer_objects_cpp_92_15_() }));
        const _: () = assert!((24usize <= 48_usize), "sizeof(F) <= 48");;
        {
            let __p = ((field_ptr!(this, b_)).to_any()).reinterpret_cast::<FnPtr<fn(i32) -> i32>>();
            (__p.clone()).write((*f.borrow()).move_from());
            __p
        };
    }
}
impl Fn_int__int__ {
    pub fn constructor_1_2(this: Ptr<Self>, f: FnPtr<fn(i32) -> i32>) {
        let f: Value<FnPtr<fn(i32) -> i32>> = Rc::new(RefCell::new(f));
        field!(this, b_).write(<std_aligned_storage_48__16__type>::default());
        field!(this, o_)
            .write(({ Fn_int__int__::ops_1_class__lambda_at_small_buffer_objects_cpp_93_15_() }));
        const _: () = assert!((1usize <= 48_usize), "sizeof(F) <= 48");;
        {
            let __p = ((field_ptr!(this, b_)).to_any()).reinterpret_cast::<FnPtr<fn(i32) -> i32>>();
            (__p.clone()).write((*f.borrow()).move_from());
            __p
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(24)]
struct Fn_int__int___Ops {
    #[offset(0)]
    #[byte_size(8)]
    pub call: FnPtr<fn(AnyPtr, i32) -> i32>,
    #[offset(8)]
    #[byte_size(8)]
    pub destroy: FnPtr<fn(AnyPtr)>,
    #[offset(16)]
    #[byte_size(8)]
    pub copy: FnPtr<fn(AnyPtr, AnyPtr)>,
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(64)]
pub struct Fn_int__int__ {
    #[offset(0)]
    #[byte_size(48)]
    b_: std_aligned_storage_48__16__type,
    #[offset(48)]
    #[byte_size(8)]
    o_: Ptr<Fn_int__int___Ops>,
}
impl Fn_int__int__ {
    pub fn constructor_2(this: Ptr<Self>, x: LvalueRef<Const<Fn_int__int__>>) {
        let x = x.const_cast();
        field!(this, b_).write(<std_aligned_storage_48__16__type>::default());
        field!(this, o_).write(x.with(|__s| __s.o_.clone()));
        ({
            this.with(|__s| __s.o_.clone())
                .with(|__s| __s.copy.clone())
                .call(
                    (field_ptr!(x, b_)).to_any(),
                    (field_ptr!(this, b_)).to_any(),
                )
        });
    }
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut a: i32) -> i32 {
        let this = this.const_cast();
        return ({
            this.with(|__s| __s.o_.clone())
                .with(|__s| __s.call.clone())
                .call((field_ptr!(this, b_)).to_any(), a)
        });
    }
    fn ops_1_class__lambda_at_small_buffer_objects_cpp_92_15_() -> Ptr<Fn_int__int___Ops> {
        return (o_1.with(|v| v.as_pointer()));
    }
    fn ops_1_class__lambda_at_small_buffer_objects_cpp_93_15_() -> Ptr<Fn_int__int___Ops> {
        return (o_2.with(|v| v.as_pointer()));
    }
}
impl Destructible for Fn_int__int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            this.with(|__s| __s.o_.clone())
                .with(|__s| __s.destroy.clone())
                .call((field_ptr!(this, b_)).to_any())
        });
    }
}
libcc2rs::shared_static!(
    static o_0: Value<Fn_std_basic_string_char___int___Ops> =
        Rc::new(RefCell::new(Fn_std_basic_string_char___int___Ops {
            call: FnPtr::<fn(Ptr<Vec<i8>>, AnyPtr, i32)>::new(
                |__return: Ptr<Vec<i8>>, mut p: AnyPtr, mut a: i32| {
                    ({
                        ({
                            (*p.reinterpret_cast::<FnPtr<fn(Ptr<Vec<i8>>, i32)>>()
                                .upgrade()
                                .deref())
                            .clone()
                        })
                        .call(__return.clone(), a)
                    });
                    return;
                },
            ),
            destroy: FnPtr::<fn(AnyPtr)>::new(|mut p: AnyPtr| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    p.reinterpret_cast::<FnPtr<fn(Ptr<Vec<i8>>, i32)>>(),
                ));
            }),
            copy: FnPtr::<fn(AnyPtr, AnyPtr)>::new(|mut s: AnyPtr, mut d: AnyPtr| {
                {
                    let __p = (d).reinterpret_cast::<FnPtr<fn(Ptr<Vec<i8>>, i32)>>();
                    (__p.clone()).write({
                        (*s.reinterpret_cast::<FnPtr<fn(Ptr<Vec<i8>>, i32)>>()
                            .upgrade()
                            .deref())
                        .copy_from()
                    });
                    __p
                };
            }),
        }));
);
libcc2rs::shared_static!(
    static o_1: Value<Fn_int__int___Ops> = Rc::new(RefCell::new(Fn_int__int___Ops {
        call: FnPtr::<fn(AnyPtr, i32) -> i32>::new(|mut p: AnyPtr, mut a: i32| -> i32 {
            {
                return ({
                    ({
                        (*p.reinterpret_cast::<FnPtr<fn(i32) -> i32>>()
                            .upgrade()
                            .deref())
                        .clone()
                    })
                    .call(a)
                });
            }
        }),
        destroy: FnPtr::<fn(AnyPtr)>::new(|mut p: AnyPtr| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                p.reinterpret_cast::<FnPtr<fn(i32) -> i32>>(),
            ));
        }),
        copy: FnPtr::<fn(AnyPtr, AnyPtr)>::new(|mut s: AnyPtr, mut d: AnyPtr| {
            {
                let __p = (d).reinterpret_cast::<FnPtr<fn(i32) -> i32>>();
                (__p.clone()).write({
                    (*s.reinterpret_cast::<FnPtr<fn(i32) -> i32>>()
                        .upgrade()
                        .deref())
                    .copy_from()
                });
                __p
            };
        }),
    }));
);
libcc2rs::shared_static!(
    static o_2: Value<Fn_int__int___Ops> = Rc::new(RefCell::new(Fn_int__int___Ops {
        call: FnPtr::<fn(AnyPtr, i32) -> i32>::new(|mut p: AnyPtr, mut a: i32| -> i32 {
            {
                return ({
                    ({
                        (*p.reinterpret_cast::<FnPtr<fn(i32) -> i32>>()
                            .upgrade()
                            .deref())
                        .clone()
                    })
                    .call(a)
                });
            }
        }),
        destroy: FnPtr::<fn(AnyPtr)>::new(|mut p: AnyPtr| {}),
        copy: FnPtr::<fn(AnyPtr, AnyPtr)>::new(|mut s: AnyPtr, mut d: AnyPtr| {
            {
                let __p = (d).reinterpret_cast::<FnPtr<fn(i32) -> i32>>();
                (__p.clone()).write(
                    (*s.reinterpret_cast::<FnPtr<fn(i32) -> i32>>()
                        .upgrade()
                        .deref())
                    .copy_from(),
                );
                __p
            };
        }),
    }));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        object!(a, (Holder), |a| {
            temporary!(__tmp_1: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            Holder::constructor_1_1(
                a.clone(),
                Tag::new(),
                RvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(3_f64)))),
            )
        });
        object!(
            b,
            Holder::constructor_1_2(Tag::new(), Ptr::<i8>::from_string_literal(b"abc"))
        );
        {
            match (
                match (
                    match (
                        match (
                            {
                                let mut __tmp_6 = {
                                    ({
                                        Shape::area_virtual(LvalueRef::bind(
                                            ({
                                                Holder::operator_arrow(LvalueRef::bind(
                                                    a.as_pointer(),
                                                ))
                                            }),
                                        ))
                                    })
                                };
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_6)));
                                libcc2rs::cout()
                            },
                            {
                                ({
                                    Shape::area_virtual(LvalueRef::bind(
                                        ({
                                            Holder::operator_arrow(LvalueRef::bind(b.as_pointer()))
                                        }),
                                    ))
                                })
                            },
                        ) {
                            (__tmp_5, mut __tmp_7) => {
                                __tmp_5.with_mut(|__v: &mut Stream| __v.put((__tmp_7)));
                                (__tmp_5).clone()
                            }
                        },
                        { ({ Holder::here(LvalueRef::bind(a.as_pointer())) }) },
                    ) {
                        (__tmp_4, mut __tmp_8) => {
                            __tmp_4.with_mut(|__v: &mut Stream| __v.put((__tmp_8)));
                            (__tmp_4).clone()
                        }
                    },
                    { ({ Holder::here(LvalueRef::bind(b.as_pointer())) }) },
                ) {
                    (__tmp_3, mut __tmp_9) => {
                        __tmp_3.with_mut(|__v: &mut Stream| __v.put((__tmp_9)));
                        (__tmp_3).clone()
                    }
                },
                {
                    ({ Holder::operator_arrow(LvalueRef::bind(b.as_pointer())) }).with(|__s| __s.id)
                },
            ) {
                (__tmp_2, mut __tmp_10) => {
                    __tmp_2.with_mut(|__v: &mut Stream| __v.put((__tmp_10)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        };
        object!(c, Holder::constructor_2(RvalueRef::bind(b.as_pointer())));
        field!(
            ({ Holder::operator_arrow(LvalueRef::bind(c.as_pointer()),) }),
            id
        )
        .write(9);
        {
            match (
                match (
                    match (
                        {
                            let mut __tmp_14 = {
                                ({
                                    Shape::area_virtual(LvalueRef::bind(
                                        ({
                                            Holder::operator_arrow(LvalueRef::bind(c.as_pointer()))
                                        }),
                                    ))
                                })
                            };
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_14)));
                            libcc2rs::cout()
                        },
                        {
                            ({
                                Shape::area_virtual(LvalueRef::bind(
                                    ({ Holder::operator_arrow(LvalueRef::bind(b.as_pointer())) }),
                                ))
                            })
                        },
                    ) {
                        (__tmp_13, mut __tmp_15) => {
                            __tmp_13.with_mut(|__v: &mut Stream| __v.put((__tmp_15)));
                            (__tmp_13).clone()
                        }
                    },
                    {
                        ({ Holder::operator_arrow(LvalueRef::bind(c.as_pointer())) })
                            .with(|__s| __s.id)
                    },
                ) {
                    (__tmp_12, mut __tmp_16) => {
                        __tmp_12.with_mut(|__v: &mut Stream| __v.put((__tmp_16)));
                        (__tmp_12).clone()
                    }
                },
                {
                    ({ Holder::operator_arrow(LvalueRef::bind(b.as_pointer())) }).with(|__s| __s.id)
                },
            ) {
                (__tmp_11, mut __tmp_17) => {
                    __tmp_11.with_mut(|__v: &mut Stream| __v.put((__tmp_17)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        };
    }
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
    };
    let s: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"cap")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_s = DestroyGuard::new(&s);
    let n: Value<i32> = Rc::new(RefCell::new(0));
    object!(f, Fn_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_1_1({ lambda! ( { let s : Value<Vec<i8> > = Rc::new(RefCell::new((((*s.borrow()) ) ).clone())) ;
let n : Value<i32 > = Rc::new(RefCell::new((*n.borrow()) )) ;
} , | __return: Ptr< Vec<i8> > , mut k : i32 , | { (*n.borrow_mut()) += k ;
__return .write ( { temporary!(__tmp_18: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{let mut __s = ({ ((*s.borrow()) ).clone() }); __s.append_chars(((*temporary!(__tmp_18 = Rc::new(RefCell::new(({ (*n.borrow())  }).format_into(&mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as i8).chain([0]).collect::<Vec<_>>() ))) .upgrade().deref()) ).chars()); __s} } ) ;
return ;
;
} )  }));
    object!(
        g,
        Fn_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_2(
            LvalueRef::bind(f.as_pointer())
        )
    );
    {
        match (
            match (
                {
                    let mut __tmp_21 = {
                        {
                            let __v: Value<Vec<i8>> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            Fn_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ :: operator_call ( LvalueRef::bind(f .as_pointer() ) , __v.as_pointer() , 1 , ) ;
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        }
                    };
                    libcc2rs::cout()
                        .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_21))));
                    libcc2rs::cout()
                },
                {
                    {
                        let __v: Value<Vec<i8>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        Fn_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ :: operator_call ( LvalueRef::bind(f .as_pointer() ) , __v.as_pointer() , 2 , ) ;
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    }
                },
            ) {
                (__tmp_20, mut __tmp_22) => {
                    __tmp_20.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_22))));
                    (__tmp_20).clone()
                }
            },
            {
                {
                    let __v: Value<Vec<i8>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    Fn_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ :: operator_call ( LvalueRef::bind(g .as_pointer() ) , __v.as_pointer() , 5 , ) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            },
        ) {
            (__tmp_19, mut __tmp_23) => {
                __tmp_19.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_23))));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    object!(mut v, (CxxVector<Fn_int__int__>), |v| CxxVector::construct(
        (v),
        ()
    ));
    object!(base, (CxxVector<i32>), |base| CxxVector::construct(
        (base.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2,])))).decay()),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_24: Value<Fn_int__int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(
            (&mut v),
            (temporary!(
                __tmp_24,
                Fn_int__int__::constructor_1_1(
                    __tmp_24.as_pointer(),
                    lambda!(
                        {
                            let base: Value<CxxVector<i32>> = Rc::new(RefCell::new({
                                let __v: Value<CxxVector<i32>> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                CxxVector::construct(
                                    (__v.as_pointer()),
                                    ((base.as_pointer()).bind_lvalue_const(),),
                                );
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            }));
                        },
                        |mut i: i32| -> i32 {
                            return (({ (*base.borrow()).element((i as usize)) }).read());
                        }
                    )
                )
            ))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_25: Value<Fn_int__int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(
            (&mut v),
            (temporary!(
                __tmp_25,
                Fn_int__int__::constructor_1_2(
                    __tmp_25.as_pointer(),
                    FnPtr::<fn(i32) -> i32>::new(|mut i: i32| -> i32 {
                        {
                            return -i;
                        }
                    })
                )
            ))
            .bind_rvalue(),
        )
    };
    {
        let __begin1: Value<RandomAccessIterator<Fn_int__int__>> =
            Rc::new(RefCell::new((v).begin()));
        let __end1: Value<RandomAccessIterator<Fn_int__int__>> = Rc::new(RefCell::new((v).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let h: Ptr<Fn_int__int__> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            {
                {
                    let mut __tmp_26 =
                        { ({ Fn_int__int__::operator_call(LvalueRef::bind((h).clone()), 1) }) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_26)));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                }
            };
        }
    }
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
    };
    0
}
impl Constructor<(RvalueRef<Self>,)> for Fn_int__int__ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Fn_int__int__::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Fn_int__int__ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        Fn_int__int__::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct anon_3 {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(48)]
pub struct std_aligned_storage_48__16__type {
    #[offset(0)]
    #[byte_size(48)]
    #[array_len(48)]
    __bytes: Box<[u8]>,
}
impl std_aligned_storage_48__16__type {
    pub fn __data(this: Ptr<Self>) -> Ptr<u8> {
        this.reinterpret_cast()
    }
    pub fn __align(this: Ptr<Self>) -> Ptr<anon_3> {
        this.reinterpret_cast()
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
libcc2rs::foreign_struct!(std_aligned_storage_48__16__type);
libcc2rs::foreign_struct!(anon_3);
pub fn __cpp2rust_init_globals() {}
