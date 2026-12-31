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
    pub id: i32,
}
pub struct Shape_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Shape, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Shape),
    pub __destroy: unsafe fn(*mut Shape),
    pub area: unsafe fn(LvalueRef<Const<Shape>>) -> f64,
    pub move_to: unsafe fn(LvalueRef<Shape>, *mut ::libc::c_void) -> *mut Shape,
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
        move_to: |__this, __a0| pure_virtual_call(),
    };
    pub unsafe fn area_virtual(this: LvalueRef<Const<Shape>>) -> f64 {
        let __f = (*(this.as_ptr() as *const Shape)).__vptr.get().area;
        __f(this)
    }
    pub unsafe fn move_to_virtual(this: LvalueRef<Shape>, __a0: *mut ::libc::c_void) -> *mut Shape {
        let __f = (*(this.as_ptr() as *mut Shape)).__vptr.get().move_to;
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
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Shape>>) {
        let _a0 = (_a0.as_ptr() as *const Shape);
        (&raw mut (*this).__vptr).write(VPtr::new(&Shape::__VTABLE_0));
        (&raw mut (*this).id).write((*_a0).id);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Shape::__VTABLE_0));
        (&raw mut (*this).id).write(1);
    }
}
impl Destructible for Shape {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Shape);
        (&raw mut (*this).__vptr).write(VPtr::new(&Shape::__VTABLE_0));
        {
            (*libcc2rs::cout_unsafe()).put_str(
                ::std::ffi::CStr::from_ptr((c"~S ".as_ptr()) as *const libc::c_char).to_bytes(),
            );
        };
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
        area: |__this| unsafe {
            Sq::area(LvalueRef::bind(
                (derived_ptr!((__this.as_ptr() as *const Shape), Sq, __base) as *const Sq),
            ))
        },
        move_to: |__this, __a0| unsafe {
            Sq::move_to(
                LvalueRef::bind(
                    (derived_ptr!((__this.as_ptr() as *mut Shape), Sq, __base) as *mut Sq),
                ),
                __a0,
            )
        },
    };
    pub unsafe fn area_virtual(this: LvalueRef<Const<Sq>>) -> f64 {
        Shape::area_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const Sq), __base) as *const Shape),
        ))
    }
    pub unsafe fn move_to_virtual(this: LvalueRef<Sq>, __a0: *mut ::libc::c_void) -> *mut Shape {
        Shape::move_to_virtual(
            LvalueRef::bind((base_ptr!((this.as_ptr() as *mut Sq), __base) as *mut Shape)),
            __a0,
        )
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
        Shape::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Sq::__VTABLE_0));
        (&raw mut (*this).s).write(s);
    }
    pub unsafe fn area(this: LvalueRef<Const<Self>>) -> f64 {
        let this = (this.as_ptr() as *const Sq);
        return (((*this).s) * ((*this).s));
    }
    pub unsafe fn move_to(this: LvalueRef<Self>, mut p: *mut ::libc::c_void) -> *mut Shape {
        let this = (this.as_ptr() as *mut Sq);
        return (base_ptr!(
            {
                let __p: *mut Sq = (p).cast();
                Sq::constructor_4(__p, RvalueRef::bind(&mut (*this)));
                __p
            },
            __base
        ) as *mut Shape);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<Sq>>) {
        let _a0 = (_a0.as_ptr() as *const Sq);
        Shape::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Sq::__VTABLE_0));
        (&raw mut (*this).s).write((*_a0).s);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Sq>) {
        let _a0 = (_a0.as_ptr() as *mut Sq);
        Shape::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Sq::__VTABLE_0));
        (&raw mut (*this).s).write((*_a0).s);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Named {
    pub __base: Shape,
    pub n: Vec<libc::c_char>,
}
impl Named {
    const __VTABLE_0: Shape_VTable = Shape_VTable {
        __type: TypeInfo::of::<Named>(c"5Named"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, Named, __base) as *mut Named);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Named>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Shape>() {
                return (base_ptr!(__p, __base) as *mut Shape).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, Named, __base) as *mut Named);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, Named, __base) as *mut Named);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        area: |__this| unsafe {
            Named::area(LvalueRef::bind(
                (derived_ptr!((__this.as_ptr() as *const Shape), Named, __base) as *const Named),
            ))
        },
        move_to: |__this, __a0| unsafe {
            Named::move_to(
                LvalueRef::bind(
                    (derived_ptr!((__this.as_ptr() as *mut Shape), Named, __base) as *mut Named),
                ),
                __a0,
            )
        },
    };
    pub unsafe fn area_virtual(this: LvalueRef<Const<Named>>) -> f64 {
        Shape::area_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const Named), __base) as *const Shape),
        ))
    }
    pub unsafe fn move_to_virtual(this: LvalueRef<Named>, __a0: *mut ::libc::c_void) -> *mut Shape {
        Shape::move_to_virtual(
            LvalueRef::bind((base_ptr!((this.as_ptr() as *mut Named), __base) as *mut Shape)),
            __a0,
        )
    }
}
impl Upcast<Shape> for Named {
    unsafe fn upcast(__p: *mut Named) -> *mut Shape {
        (base_ptr!(__p, __base) as *mut Shape)
    }
}
impl Downcast<Named> for Shape {
    unsafe fn downcast(__p: *mut Shape) -> *mut Named {
        (derived_ptr!(__p, Named, __base) as *mut Named)
    }
}
impl Polymorphic for Named {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Named) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut Shape);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Named {
    unsafe fn delete_virtual(__p: *mut Named) {
        let __p = (base_ptr!(__p, __base) as *mut Shape);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Named {
    unsafe fn destroy_virtual(this: LvalueRef<Named>) {
        let __p = (this.as_ptr() as *mut Named);
        let __p = (base_ptr!(__p, __base) as *mut Shape);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Named {
    pub unsafe fn constructor_1(this: *mut Self, n: ParameterObject<Vec<libc::c_char>>) {
        let n = (n.as_ptr() as *mut Vec<libc::c_char>);
        Shape::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Named::__VTABLE_0));
        (&raw mut (*this).n).write(std::mem::replace((&mut (*n)), vec![0]));
        (*this).__base.id = 2;
    }
    pub unsafe fn area(this: LvalueRef<Const<Self>>) -> f64 {
        let this = (this.as_ptr() as *const Named);
        return ((((*this).n).len() - 1) as f64);
    }
    pub unsafe fn move_to(this: LvalueRef<Self>, mut p: *mut ::libc::c_void) -> *mut Shape {
        let this = (this.as_ptr() as *mut Named);
        return (base_ptr!(
            {
                let __p: *mut Named = (p).cast();
                Named::constructor_3(__p, LvalueRef::bind(&(*this)));
                __p
            },
            __base
        ) as *mut Shape);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<Named>>) {
        let _a0 = (_a0.as_ptr() as *const Named);
        Shape::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Named::__VTABLE_0));
        (&raw mut (*this).n).write(((*_a0).n).clone());
    }
}
impl Destructible for Named {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Named);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Named::__VTABLE_0));
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put_str(
                        ::std::ffi::CStr::from_ptr((c"~N".as_ptr()) as *const libc::c_char)
                            .to_bytes(),
                    );
                };
                {
                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&(*this).n)));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).n));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
impl Holder {
    pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: Tag<Sq>, a: RvalueRef<f64>) {
        let a = (a.as_ptr() as *mut f64);
        (&raw mut (*this).b_).write([0_u8; 64]);
        (&raw mut (*this).p_).write(
            (base_ptr!(
                {
                    let __p: *mut Sq = ((*this).b_.as_mut_ptr() as *mut ::libc::c_void).cast();
                    Sq::constructor_1(__p, (*a));
                    __p
                },
                __base
            ) as *mut Shape),
        );
    }
}
impl Holder {
    pub unsafe fn constructor_1_2(
        this: *mut Self,
        mut _a0: Tag<Named>,
        a: *const [libc::c_char; 4],
    ) {
        (&raw mut (*this).b_).write([0_u8; 64]);
        (&raw mut (*this).p_).write(
            (base_ptr!(
                {
                    let __p: *mut Named = ((*this).b_.as_mut_ptr() as *mut ::libc::c_void).cast();
                    {
                        temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
                        Named::constructor_1(
                            __p,
                            ParameterObject::bind(temporary!(
                                __tmp_0 = {
                                    let mut __tmp_1 = { (*a).as_ptr() };
                                    std::slice::from_raw_parts(
                                        (__tmp_1),
                                        (0..).take_while(|&i| *(__tmp_1).add(i) != 0).count() + 1,
                                    )
                                    .to_vec()
                                }
                            )),
                        )
                    };
                    __p
                },
                __base
            ) as *mut Shape),
        );
    }
}
#[repr(C, align(16))]
#[derive(TypeTraits, CppRecord)]
pub struct Holder {
    b_: [u8; 64],
    p_: *mut Shape,
}
impl Holder {
    pub unsafe fn constructor_2(this: *mut Self, o: RvalueRef<Holder>) {
        let o = (o.as_ptr() as *mut Holder);
        (&raw mut (*this).b_).write([0_u8; 64]);
        (&raw mut (*this).p_).write(Shape::move_to_virtual(
            LvalueRef::bind(&raw mut (*(*o).p_)),
            ((*this).b_.as_mut_ptr() as *mut ::libc::c_void),
        ));
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Self>) -> *mut Shape {
        let this = (this.as_ptr() as *mut Holder);
        return (*this).p_;
    }
    pub unsafe fn here(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const Holder);
        return (((*this).p_ as *const ::libc::c_void)
            == ((*this).b_.as_ptr() as *const ::libc::c_void));
    }
}
impl Destructible for Holder {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Holder);
        Shape::destroy_virtual(LvalueRef::bind(&raw mut (*(*this).p_)));
    }
}
impl Fn_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ {
    pub unsafe fn constructor_1_1(this: *mut Self, mut f: FnPtr<fn(*mut Vec<libc::c_char>, i32)>) {
        (&raw mut (*this).b_).write(<std_aligned_storage_48__16__type>::default());
        (&raw mut (*this).o_).write(Fn_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::ops_1_class__lambda_at_small_buffer_objects_cpp_84_26_ ( ) );
        const _: () = assert!(
            ((::std::mem::size_of::<FnPtr<fn(*mut Vec<libc::c_char>, i32)>>()) <= (48_usize)),
            "sizeof(F) <= 48"
        );;
        {
            let __p: *mut FnPtr<fn(*mut Vec<libc::c_char>, i32)> =
                ((&mut (*this).b_ as *mut std_aligned_storage_48__16__type) as *mut ::libc::c_void)
                    .cast();
            (__p).write(f.move_from());
            __p
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
struct Fn_std_basic_string_char___int___Ops {
    pub call: Option<unsafe fn(*mut Vec<libc::c_char>, *mut ::libc::c_void, i32)>,
    pub destroy: Option<unsafe fn(*mut ::libc::c_void)>,
    pub copy: Option<unsafe fn(*const ::libc::c_void, *mut ::libc::c_void)>,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Fn_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ {
    b_: std_aligned_storage_48__16__type,
    o_: *const Fn_std_basic_string_char___int___Ops,
}
impl Fn_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        x: LvalueRef<
            Const<Fn_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>,
        >,
    ) {
        let x = (x.as_ptr()
            as *const Fn_std_basic_string_char__std_char_traits_char___std_allocator_char____int__);
        (&raw mut (*this).b_).write(<std_aligned_storage_48__16__type>::default());
        (&raw mut (*this).o_).write((*x).o_);
        ({
            let _arg0: *const ::libc::c_void = ((&mut (*(&raw const (*x).b_).cast_mut())
                as *mut std_aligned_storage_48__16__type)
                as *const ::libc::c_void);
            let _arg1: *mut ::libc::c_void =
                ((&mut (*this).b_ as *mut std_aligned_storage_48__16__type) as *mut ::libc::c_void);
            ((*(*this).o_).copy).unwrap()(_arg0, _arg1)
        });
    }
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut a: i32,
    ) {
        let this = (this.as_ptr()
            as *const Fn_std_basic_string_char__std_char_traits_char___std_allocator_char____int__);
        ({
            let _arg0: *mut ::libc::c_void = ((&mut (*(&raw const (*this).b_).cast_mut())
                as *mut std_aligned_storage_48__16__type)
                as *mut ::libc::c_void);
            ((*(*this).o_).call).unwrap()(__return, _arg0, a)
        });
        return;
    }
    unsafe fn ops_1_class__lambda_at_small_buffer_objects_cpp_84_26_()
    -> *const Fn_std_basic_string_char___int___Ops {
        return (&raw const (*libcc2rs::LazyStatic::get(&raw mut o_0))
            as *const Fn_std_basic_string_char___int___Ops);
    }
}
impl Destructible for Fn_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut Fn_std_basic_string_char__std_char_traits_char___std_allocator_char____int__);
        ({
            let _arg0: *mut ::libc::c_void =
                ((&mut (*this).b_ as *mut std_aligned_storage_48__16__type) as *mut ::libc::c_void);
            ((*(*this).o_).destroy).unwrap()(_arg0)
        });
    }
}
impl Fn_int__int__ {
    pub unsafe fn constructor_1_1(this: *mut Self, mut f: FnPtr<fn(i32) -> i32>) {
        (&raw mut (*this).b_).write(<std_aligned_storage_48__16__type>::default());
        (&raw mut (*this).o_)
            .write(Fn_int__int__::ops_1_class__lambda_at_small_buffer_objects_cpp_92_15_());
        const _: () = assert!(
            ((::std::mem::size_of::<FnPtr<fn(i32) -> i32>>()) <= (48_usize)),
            "sizeof(F) <= 48"
        );;
        {
            let __p: *mut FnPtr<fn(i32) -> i32> =
                ((&mut (*this).b_ as *mut std_aligned_storage_48__16__type) as *mut ::libc::c_void)
                    .cast();
            (__p).write(f.move_from());
            __p
        };
    }
}
impl Fn_int__int__ {
    pub unsafe fn constructor_1_2(this: *mut Self, mut f: FnPtr<fn(i32) -> i32>) {
        (&raw mut (*this).b_).write(<std_aligned_storage_48__16__type>::default());
        (&raw mut (*this).o_)
            .write(Fn_int__int__::ops_1_class__lambda_at_small_buffer_objects_cpp_93_15_());
        const _: () = assert!(
            ((::std::mem::size_of::<FnPtr<fn(i32) -> i32>>()) <= (48_usize)),
            "sizeof(F) <= 48"
        );;
        {
            let __p: *mut FnPtr<fn(i32) -> i32> =
                ((&mut (*this).b_ as *mut std_aligned_storage_48__16__type) as *mut ::libc::c_void)
                    .cast();
            (__p).write(f.move_from());
            __p
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
struct Fn_int__int___Ops {
    pub call: Option<unsafe fn(*mut ::libc::c_void, i32) -> i32>,
    pub destroy: Option<unsafe fn(*mut ::libc::c_void)>,
    pub copy: Option<unsafe fn(*const ::libc::c_void, *mut ::libc::c_void)>,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Fn_int__int__ {
    b_: std_aligned_storage_48__16__type,
    o_: *const Fn_int__int___Ops,
}
impl Fn_int__int__ {
    pub unsafe fn constructor_2(this: *mut Self, x: LvalueRef<Const<Fn_int__int__>>) {
        let x = (x.as_ptr() as *const Fn_int__int__);
        (&raw mut (*this).b_).write(<std_aligned_storage_48__16__type>::default());
        (&raw mut (*this).o_).write((*x).o_);
        ({
            let _arg0: *const ::libc::c_void = ((&mut (*(&raw const (*x).b_).cast_mut())
                as *mut std_aligned_storage_48__16__type)
                as *const ::libc::c_void);
            let _arg1: *mut ::libc::c_void =
                ((&mut (*this).b_ as *mut std_aligned_storage_48__16__type) as *mut ::libc::c_void);
            ((*(*this).o_).copy).unwrap()(_arg0, _arg1)
        });
    }
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut a: i32) -> i32 {
        let this = (this.as_ptr() as *const Fn_int__int__);
        return ({
            let _arg0: *mut ::libc::c_void = ((&mut (*(&raw const (*this).b_).cast_mut())
                as *mut std_aligned_storage_48__16__type)
                as *mut ::libc::c_void);
            ((*(*this).o_).call).unwrap()(_arg0, a)
        });
    }
    unsafe fn ops_1_class__lambda_at_small_buffer_objects_cpp_92_15_() -> *const Fn_int__int___Ops {
        return (&raw const (*libcc2rs::LazyStatic::get(&raw mut o_1)) as *const Fn_int__int___Ops);
    }
    unsafe fn ops_1_class__lambda_at_small_buffer_objects_cpp_93_15_() -> *const Fn_int__int___Ops {
        return (&raw const (*libcc2rs::LazyStatic::get(&raw mut o_2)) as *const Fn_int__int___Ops);
    }
}
impl Destructible for Fn_int__int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Fn_int__int__);
        ({
            let _arg0: *mut ::libc::c_void =
                ((&mut (*this).b_ as *mut std_aligned_storage_48__16__type) as *mut ::libc::c_void);
            ((*(*this).o_).destroy).unwrap()(_arg0)
        });
    }
}
static mut o_0: libcc2rs::LazyStatic<Fn_std_basic_string_char___int___Ops> =
    libcc2rs::LazyStatic::new(|| unsafe {
        Fn_std_basic_string_char___int___Ops {
            call: Some(
                |__return: *mut Vec<libc::c_char>, mut p: *mut ::libc::c_void, mut a: i32| unsafe {
                    (*(p as *mut FnPtr<fn(*mut Vec<libc::c_char>, i32)>)).call(__return, a);
                    return;
                },
            ),
            destroy: Some(|mut p: *mut ::libc::c_void| unsafe {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    (p as *mut FnPtr<fn(*mut Vec<libc::c_char>, i32)>),
                ));
            }),
            copy: Some(
                |mut s: *const ::libc::c_void, mut d: *mut ::libc::c_void| unsafe {
                    {
                        let __p: *mut FnPtr<fn(*mut Vec<libc::c_char>, i32)> = (d).cast();
                        (__p).write(
                            (*(s as *const FnPtr<fn(*mut Vec<libc::c_char>, i32)>)).copy_from(),
                        );
                        __p
                    };
                },
            ),
        }
    });
static mut o_1: libcc2rs::LazyStatic<Fn_int__int___Ops> = libcc2rs::LazyStatic::new(|| unsafe {
    Fn_int__int___Ops {
        call: Some(|mut p: *mut ::libc::c_void, mut a: i32| -> i32 {
            unsafe {
                return (*(p as *mut FnPtr<fn(i32) -> i32>)).call(a);
            }
        }),
        destroy: Some(|mut p: *mut ::libc::c_void| unsafe {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                (p as *mut FnPtr<fn(i32) -> i32>),
            ));
        }),
        copy: Some(
            |mut s: *const ::libc::c_void, mut d: *mut ::libc::c_void| unsafe {
                {
                    let __p: *mut FnPtr<fn(i32) -> i32> = (d).cast();
                    (__p).write((*(s as *const FnPtr<fn(i32) -> i32>)).copy_from());
                    __p
                };
            },
        ),
    }
});
static mut o_2: libcc2rs::LazyStatic<Fn_int__int___Ops> = libcc2rs::LazyStatic::new(|| unsafe {
    Fn_int__int___Ops {
        call: Some(|mut p: *mut ::libc::c_void, mut a: i32| -> i32 {
            unsafe {
                return (*(p as *mut FnPtr<fn(i32) -> i32>)).call(a);
            }
        }),
        destroy: Some(|mut p: *mut ::libc::c_void| unsafe {}),
        copy: Some(
            |mut s: *const ::libc::c_void, mut d: *mut ::libc::c_void| unsafe {
                {
                    let __p: *mut FnPtr<fn(i32) -> i32> = (d).cast();
                    (__p).write((*(s as *const FnPtr<fn(i32) -> i32>)).copy_from());
                    __p
                };
            },
        ),
    }
});
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        object!(a, (Holder), |a| {
            temporary!(__tmp_2: f64 = ZeroInitialization::zero_init());
            Holder::constructor_1_1(
                a,
                unsafe { copy_constructed(&Tag::new()) },
                RvalueRef::bind(temporary!(__tmp_2 = 3_f64)),
            )
        });
        object!(
            b,
            Holder::constructor_1_2(
                unsafe { copy_constructed(&Tag::new()) },
                &std::mem::transmute(*b"abc\0")
            )
        );
        {
            match ((match ((match ((match (({
                let mut __tmp_7 = {
                    Shape::area_virtual(LvalueRef::bind(
                        &raw const (*(Holder::operator_arrow(LvalueRef::bind(&raw mut a)))
                            .cast_const()),
                    ))
                };
                {
                    (*libcc2rs::cout_unsafe()).put((__tmp_7));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_6,) => {
                    (*__tmp_6).put(
                        (Shape::area_virtual(LvalueRef::bind(
                            &raw const (*(Holder::operator_arrow(LvalueRef::bind(&raw mut b)))
                                .cast_const()),
                        ))),
                    );
                    &raw mut (*__tmp_6)
                }
            } as *mut Stream),)
            {
                (__tmp_5,) => {
                    (*__tmp_5).put((Holder::here(LvalueRef::bind(&raw const a))));
                    &raw mut (*__tmp_5)
                }
            } as *mut Stream),)
            {
                (__tmp_4,) => {
                    (*__tmp_4).put((Holder::here(LvalueRef::bind(&raw const b))));
                    &raw mut (*__tmp_4)
                }
            } as *mut Stream),)
            {
                (__tmp_3,) => {
                    (*__tmp_3).put(((*Holder::operator_arrow(LvalueRef::bind(&raw mut b))).id));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        };
        object!(c, Holder::constructor_2(RvalueRef::bind(&mut b)));
        (*Holder::operator_arrow(LvalueRef::bind(&raw mut c))).id = 9;
        {
            match ((match ((match (({
                let mut __tmp_11 = {
                    Shape::area_virtual(LvalueRef::bind(
                        &raw const (*(Holder::operator_arrow(LvalueRef::bind(&raw mut c)))
                            .cast_const()),
                    ))
                };
                {
                    (*libcc2rs::cout_unsafe()).put((__tmp_11));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_10,) => {
                    (*__tmp_10).put(
                        (Shape::area_virtual(LvalueRef::bind(
                            &raw const (*(Holder::operator_arrow(LvalueRef::bind(&raw mut b)))
                                .cast_const()),
                        ))),
                    );
                    &raw mut (*__tmp_10)
                }
            } as *mut Stream),)
            {
                (__tmp_9,) => {
                    (*__tmp_9).put(((*Holder::operator_arrow(LvalueRef::bind(&raw mut c))).id));
                    &raw mut (*__tmp_9)
                }
            } as *mut Stream),)
            {
                (__tmp_8,) => {
                    (*__tmp_8).put(((*Holder::operator_arrow(LvalueRef::bind(&raw mut b))).id));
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
    let mut s: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"cap".as_ptr()),
        (0..)
            .take_while(|&i| *(c"cap".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_s = DestroyGuard::new(&raw mut s);
    let mut n: i32 = 0;
    object!(f, Fn_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_1_1(lambda! ( { let s : Vec<libc::c_char> = (s ).clone() ;
let n : i32 = n ;
} , | __return: *mut Vec<libc::c_char> , mut k : i32 , | { n += k ;
__return .write ( { temporary!(__tmp_12: Vec<libc::c_char> = ZeroInitialization::zero_init());{let mut __s = ((s ).clone()); __s.append_chars(((*temporary!(__tmp_12 = (n ).format_into(&mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as libc::c_char).chain([0]).collect::<Vec<_>>() ) ) ).chars()); __s} } ) ;
return ;
;
} ) ));
    object!(
        g,
        Fn_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_2(
            LvalueRef::bind(&f)
        )
    );
    {
        temporary!(__tmp_15: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_16: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_17: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            match ((match (({
                ((*libcc2rs::cout_unsafe()) ).put_str(&string_bytes((&(*temporary!(__tmp_15, Fn_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ :: operator_call ( LvalueRef::bind(&raw const f ) , &raw mut __tmp_15 , 1 , ) ) ) )));
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream),)
            {
                (__tmp_14,) => {
                    (( * __tmp_14 ) ).put_str(&string_bytes((&(*temporary!(__tmp_16, Fn_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ :: operator_call ( LvalueRef::bind(&raw const f ) , &raw mut __tmp_16 , 2 , ) ) ) )));
                    &raw mut (*__tmp_14)
                }
            } as *mut Stream),)
            {
                (__tmp_13,) => {
                    (( * __tmp_13 ) ).put_str(&string_bytes((&(*temporary!(__tmp_17, Fn_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ :: operator_call ( LvalueRef::bind(&raw const g ) , &raw mut __tmp_17 , 5 , ) ) ) )));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    object!(v, (CxxVector<Fn_int__int__>), |v| Constructor::construct(
        (v),
        ()
    ));
    object!(base, (CxxVector<i32>), |base| Constructor::construct(
        (base),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2,]) as *const i32), 2)))
                .bind_parameter_object(),
        )
    ));
    {
        temporary!(__tmp_18: Fn_int__int__ = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut v).bind_lvalue(),
            (temporary!(
                __tmp_18,
                Fn_int__int__::constructor_1_1(
                    &raw mut __tmp_18,
                    lambda!(
                        {
                            let base: CxxVector<i32> = {
                                let mut __v: CxxVector<i32> = ZeroInitialization::zero_init();
                                Constructor::construct(
                                    (&raw mut __v),
                                    ((&mut base).bind_lvalue_const(),),
                                );
                                __v
                            };
                        },
                        |mut i: i32| -> i32 {
                            return (*(base).element((i as usize)));
                        }
                    )
                )
            ))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_19: Fn_int__int__ = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut v).bind_lvalue(),
            (temporary!(
                __tmp_19,
                Fn_int__int__::constructor_1_2(
                    &raw mut __tmp_19,
                    FnPtr::<fn(i32) -> i32>::new(|mut i: i32| -> i32 {
                        unsafe {
                            return -i;
                        }
                    })
                )
            ))
            .bind_rvalue(),
        )
    };
    {
        let mut __begin1: RandomAccessIterator<Fn_int__int__> = (v).begin();
        let mut __end1: RandomAccessIterator<Fn_int__int__> = (v).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let h: *mut Fn_int__int__ =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut Fn_int__int__));
            {
                {
                    let mut __tmp_20 =
                        { Fn_int__int__::operator_call(LvalueRef::bind(&raw const (*h)), 1) };
                    (*libcc2rs::cout_unsafe()).put((__tmp_20));
                };
                {
                    (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                }
            };
        }
    }
    {
        (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
    };
    0
}
impl Constructor<(RvalueRef<Self>,)> for Fn_int__int__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        Fn_int__int__::constructor_2(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Fn_int__int__ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        Fn_int__int__::constructor_2(__return, LvalueRef::bind(args));
    }
}
#[repr(C, align(16))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct anon_3 {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union std_aligned_storage_48__16__type {
    pub __data: [u8; 48],
    pub __align: anon_3,
}
pub unsafe fn __cpp2rust_init_globals() {}
