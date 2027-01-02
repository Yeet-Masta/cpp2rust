extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static in_place_index_0: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
thread_local!(
    pub static log_count_4: Value<i32> = Rc::new(RefCell::new(0));
);
pub fn log_creation_5() -> i32 {
    return *(*log_count_4.with(Value::clone).borrow_mut()).prefix_inc();
}
thread_local!(
    pub static created_6: Value<i32> = Rc::new(RefCell::new({ log_creation_5() }));
);
pub type Color = u32;
pub const Color_kGreen: Color = 1;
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
impl Shape {
    fn delete_virtual(__p: Ptr<Shape>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Shape {
    pub fn twice(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return 2 * ({ Shape::area_virtual(LvalueRef::bind(this.clone())) });
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Shape>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Shape::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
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
}
impl Square {
    fn delete_virtual(__p: Ptr<Square>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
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
        return { Square::compute(LvalueRef::bind(this.clone())) };
    }
    pub fn operator_lt(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<Square>>) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return { field!(this, side).read() } < { field!(other, side).read() };
    }
    fn compute(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, side).read() * field!(this, side).read();
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<Square>>) {
        let _a0 = _a0.const_cast();
        Shape::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Square::__VTABLE_0));
        field!(this, side).write(field!(_a0, side).read());
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<Square>) {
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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Box_int_ {
    #[offset(0)]
    pub value: i32,
}
impl Box_int_ {
    pub fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, value).read();
    }
}
pub fn pick_7(box_: LvalueRef<Const<Box_int_>>) -> i32 {
    let box_ = box_.const_cast();
    return { Box_int_::get(LvalueRef::bind((box_).clone())) };
}
pub fn increment_8(mut x: i32) -> i32 {
    return x + 1;
}
thread_local!(
    pub static callbacks_10: Value<Box<[FnPtr<fn(i32) -> i32>]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([
            FnPtr::<fn(i32) -> i32>::new(increment_8),
        ])));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(mut squares, CxxVector<Square>, |squares| {
        temporary!(__tmp_0: Value<Box<[ Square ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        CxxVector::construct(
            squares,
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                temporary!(__tmp_0, {
                    Square::constructor_1(__tmp_0.as_pointer().decay().offset(0), 3);
                    Square::constructor_1(__tmp_0.as_pointer().decay().offset(1), 2);
                })
                .decay(),
                2,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    CxxVector::emplace_back(
        &mut squares,
        (<RvalueRef<i32>>::bind(
            (Rc::new(RefCell::new(4))).as_pointer(),
        ),),
    );
    {
        temporary!(__tmp_1: Value<RandomAccessIterator<Square> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<RandomAccessIterator<Square> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(__tmp_1 = Rc::new(RefCell::new((squares).begin()))))
                .bind_parameter_object();
            let __last = (temporary!(__tmp_2 = Rc::new(RefCell::new((squares).end()))))
                .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<Square> {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                Subscripting::subscripting(
                    __first.as_pointer().bind_lvalue_const(),
                    __index.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x).into(), &__at(__y).into()));
            reorder(__order, __at);
        }
    };
    let shape: Ptr<Shape> = field_ptr!((squares).element(0_usize), __base);
    printf!(
        b"%d %d\n",
        { Shape::twice(LvalueRef::bind((shape).clone()),) },
        field!((squares).element(1_usize), side).read()
    );
    {
        temporary!(__tmp_3: Value<Box_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d %d\n",
            {
                temporary!(__tmp_3 = Rc::new(RefCell::new(Box_int_ { value: 5 })));
                pick_7(LvalueRef::bind(__tmp_3.as_pointer()))
            },
            {
                ({
                    let __idx0 = (0) as usize;
                    callbacks_10.with(|rc| rc.borrow()[__idx0].clone())
                })
                .call(Color_kGreen as i32)
            },
            log_count_4.with(|rc| *rc.borrow())
        )
    };
    0
}
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<i32>,), OrphanRuleMarker> for Square {
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: Ptr<Self>,
        __args: (RvalueRef<i32>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Square::constructor_1(__p.clone(), args.read());
            __p
        });
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Square {
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write({
            Self::operator_lt(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        });
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Square {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        Square::constructor_4(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Square {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Square::constructor_5(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
#[derive(
    Clone,
    Copy,
    Default,
    ByteRepr,
    VaArg,
    FnPtrArg,
    ZeroInitialization,
    Destructible,
    TriviallyDestructible,
)]
#[byte_size(1)]
pub struct std_in_place_index_t_0_;
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
    let _ = log_count_4.with(|_| ());
    let _ = created_6.with(|_| ());
    let _ = callbacks_10.with(|_| ());
}
