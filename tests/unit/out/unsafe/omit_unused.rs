#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut in_place_index_0: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
pub static mut log_count_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn log_creation_5() -> i32 {
    return *(*std::cell::LazyCell::force_mut(&mut *&raw mut log_count_4)).prefix_inc();
}
pub static mut created_6: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { log_creation_5() });
pub type Color = u32;
pub const Color_kGreen: Color = 1;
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
impl Shape {
    unsafe fn delete_virtual(__p: *mut Shape) {
        let __p = __p as *mut Shape;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Shape {
    pub unsafe fn twice(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const Shape;
        return (2) * (Shape::area_virtual(LvalueRef::bind(this)));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Shape>>) {
        let _a0 = _a0.as_ptr() as *const Shape;
        (&raw mut (*this).__vptr).write(VPtr::new(&Shape::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Shape::__VTABLE_0));
    }
}
impl Destructible for Shape {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Shape;
        (&raw mut (*this).__vptr).write(VPtr::new(&Shape::__VTABLE_0));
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
pub struct Square {
    pub __base: Shape,
    pub side: i32,
}
impl Square {
    const __VTABLE_0: Shape_VTable = Shape_VTable {
        __type: TypeInfo::of::<Square>(c"6Square"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, Square, __base) as *mut Square;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Square>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, Square, __base) as *mut Square;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, Square, __base) as *mut Square;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        area: |__this| unsafe {
            Square::area(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const Shape,
                Square,
                __base
            ) as *const Square))
        },
    };
}
impl Square {
    unsafe fn delete_virtual(__p: *mut Square) {
        let __p = base_ptr!(__p, __base) as *mut Shape;
        let __f = (*__p).__vptr.get().__delete;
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
        let this = this.as_ptr() as *const Square;
        return Square::compute(LvalueRef::bind(this));
    }
    pub unsafe fn operator_lt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<Square>>,
    ) -> bool {
        let this = this.as_ptr() as *const Square;
        let other = other.as_ptr() as *const Square;
        return ((*this).side) < ((*other).side);
    }
    unsafe fn compute(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const Square;
        return ((*this).side) * ((*this).side);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<Square>>) {
        let _a0 = _a0.as_ptr() as *const Square;
        Shape::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Square::__VTABLE_0));
        (&raw mut (*this).side).write((*_a0).side);
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<Square>) {
        let _a0 = _a0.as_ptr() as *mut Square;
        Shape::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Square::__VTABLE_0));
        (&raw mut (*this).side).write((*_a0).side);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Box_int_ {
    pub value: i32,
}
impl Box_int_ {
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const Box_int_;
        return (*this).value;
    }
}
pub unsafe fn pick_7(box_: LvalueRef<Const<Box_int_>>) -> i32 {
    let box_ = box_.as_ptr() as *const Box_int_;
    return Box_int_::get(LvalueRef::bind(&raw const (*box_)));
}
pub unsafe fn increment_8(mut x: i32) -> i32 {
    return (x) + (1);
}
pub static mut callbacks_10: std::cell::LazyCell<[Option<unsafe fn(i32) -> i32>; 1]> =
    std::cell::LazyCell::new(|| unsafe { [Some(increment_8 as unsafe fn(i32) -> i32)] });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(squares, CxxVector<Square>, |squares| {
        temporary!(__tmp_0: [ Square ; 2] = ZeroInitialization::zero_init());
        Constructor::construct(
            squares,
            ((&mut (CxxInitializerList::new(
                temporary!(__tmp_0, {
                    Square::constructor_1(&raw mut (*&raw mut __tmp_0)[0], 3);
                    Square::constructor_1(&raw mut (*&raw mut __tmp_0)[1], 2);
                }) as *const Square,
                2,
            )))
                .bind_parameter_object(),),
        )
    });
    &mut *CxxVector::emplace_back(
        (&mut squares).bind_lvalue(),
        (<RvalueRef<i32>>::bind(&mut (4)),),
    );
    {
        temporary!(__tmp_1: RandomAccessIterator<Square> = ZeroInitialization::zero_init());
        temporary!(__tmp_2: RandomAccessIterator<Square> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_1 = (squares).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_2 = (squares).end()))
                .bind_parameter_object()
                .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut Square {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const Square;
                let __b = __at(__y) as *const Square;
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    std::cmp::Ordering::Less
                } else if LessThanComparable::is_less(
                    __b.bind_lvalue_const(),
                    __a.bind_lvalue_const(),
                ) {
                    std::cmp::Ordering::Greater
                } else {
                    std::cmp::Ordering::Equal
                }
            });
            let __values: Vec<_> = __order
                .iter()
                .map(|&__i| std::ptr::read(__at(__i)))
                .collect();
            for (__i, __v) in (0..__n).zip(__values) {
                std::ptr::write(__at(__i), __v);
            }
        }
    };
    let shape: *const Shape = &(*(squares).element(0_usize)).__base;
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        Shape::twice(LvalueRef::bind(&raw const (*shape))),
        (*(squares).element(1_usize)).side,
    );
    {
        temporary!(__tmp_3: Box_int_ = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d %d\n".as_ptr() as *const libc::c_char,
            {
                temporary!(__tmp_3 = Box_int_ { value: 5 });
                pick_7(LvalueRef::bind(&mut __tmp_3))
            },
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut callbacks_10))[(0) as usize]).unwrap()(
                Color_kGreen as i32,
            ),
            *std::cell::LazyCell::force_mut(&mut *&raw mut log_count_4),
        )
    };
    0
}
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<i32>,), OrphanRuleMarker> for Square {
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: *mut Self,
        __args: (RvalueRef<i32>,),
    ) {
        let (args,) = __args;
        let a = a.as_ptr() as *mut CxxAllocator<Self>;
        let args = args.as_ptr() as *mut i32;
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Square::constructor_1(__p, *args);
            __p
        });
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Square {
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write(Self::operator_lt(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        ));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Square {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        Square::constructor_4(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Square {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        Square::constructor_5(__return, RvalueRef::bind(args));
    }
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
    std::cell::LazyCell::force(&*&raw const log_count_4);
    std::cell::LazyCell::force(&*&raw const created_6);
    std::cell::LazyCell::force(&*&raw const callbacks_10);
}
