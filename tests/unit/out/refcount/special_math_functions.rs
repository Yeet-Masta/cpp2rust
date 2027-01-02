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
#[derive(CppRecord, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_logic_error {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
    #[offset(8)]
    #[byte_size(32)]
    __what: Vec<i8>,
}
impl std_logic_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_logic_error>(c"St11logic_error"),
        __cast: |__this, __type| {
            let __p =
                (__this).derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p =
                (__this).derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p =
                (__this).derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_logic_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base)),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_logic_error>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std_logic_error {
    fn delete_virtual(__p: Ptr<std_logic_error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_logic_error {
    fn destroy_virtual(this: LvalueRef<std_logic_error>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_logic_error {
    pub fn constructor_1(this: Ptr<Self>, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what).write((*what.upgrade().deref()).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn constructor_2(this: Ptr<Self>, mut what: Ptr<i8>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what).write({
            let mut __bytes = (what).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_logic_error>>) {
        let _a0 = _a0.const_cast();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what).write(((*_a0.upgrade().deref()).__what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_logic_error>) {
        let _a0 = _a0.as_pointer();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what)
            .write(field!(_a0, __what).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field_ref!(this, __what).decay();
    }
}
impl Destructible for std_logic_error {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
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
#[byte_size(40)]
pub struct std_domain_error {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_logic_error,
}
impl std_domain_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_domain_error>(c"St12domain_error"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_domain_error>(offset_of_field!(std_domain_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_domain_error>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_domain_error>(offset_of_field!(std_domain_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_domain_error>(offset_of_field!(std_domain_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_logic_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base)),
            ))
        },
    };
}
impl std_domain_error {
    fn delete_virtual(__p: Ptr<std_domain_error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_domain_error {
    fn destroy_virtual(this: LvalueRef<std_domain_error>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_domain_error {
    pub fn constructor_1(this: Ptr<Self>, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        std_logic_error::constructor_1(field_ptr!(this, __base), LvalueRef::bind((what).clone()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_domain_error::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, mut what: Ptr<i8>) {
        std_logic_error::constructor_2(field_ptr!(this, __base), (what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_domain_error::__VTABLE_0));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_domain_error>>) {
        let _a0 = _a0.const_cast();
        std_logic_error::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_domain_error::__VTABLE_0));
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_domain_error>) {
        let _a0 = _a0.as_pointer();
        std_logic_error::constructor_4(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_domain_error::__VTABLE_0));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    printf!(
        b"%.9g %.9g %.6g\n",
        { laguerre_2(4_u32, 1.5_f64,) },
        { assoc_laguerre_3(4_u32, 2_u32, 1.5_f64,) },
        ({ laguerref_4(3_u32, 0.5_f32,) }) as f64
    );
    printf!(
        b"%.9g %.9g %.9g\n",
        { legendre_5(5_u32, 0.3_f64,) },
        { assoc_legendre_6(5_u32, 2_u32, 0.3_f64,) },
        { sph_legendre_7(5_u32, 2_u32, 0.3_f64,) }
    );
    printf!(
        b"%.9g %.9g %.9g\n",
        { hermite_8(7_u32, 1.1_f64,) },
        { beta_9(2.5_f64, 3.5_f64,) },
        { beta_10(120, 90.5_f64,) }
    );
    printf!(
        b"%.9g %.9g %.9g\n",
        { comp_ellint_1_11(0.5_f64,) },
        { comp_ellint_2_12(0.5_f64,) },
        { comp_ellint_3_13(0.5_f64, 0.25_f64,) }
    );
    printf!(
        b"%.9g %.9g %.9g\n",
        { ellint_1_14(0.5_f64, 2_f64,) },
        { ellint_2_15(0.5_f64, 2_f64,) },
        { ellint_3_16(0.5_f64, 0.25_f64, 2_f64,) }
    );
    printf!(
        b"%.9g %.9g %.9g %.9g\n",
        { expint_17(-3_f64,) },
        { expint_17(0.5_f64,) },
        { expint_17(50_f64,) },
        { expint_18(3,) }
    );
    printf!(
        b"%.9g %.9g %.9g %.9g\n",
        { riemann_zeta_19(2,) },
        { riemann_zeta_20(-3.5_f64,) },
        { riemann_zeta_20(0.5_f64,) },
        { riemann_zeta_20(0_f64,) }
    );
    {
        temporary!(__tmp_1: Value<Box<[ f64 ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_0: Value<CxxInitializerList<f64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<CxxInitializerList<f64>> = temporary!(
            __tmp_0 = Rc::new(RefCell::new(CxxInitializerList::new(
                temporary!(
                    __tmp_1 = Rc::new(RefCell::new(Box::<[_]>::from([
                        0.5_f64, 1.9_f64, 5_f64, 40_f64,
                    ])))
                )
                .decay(),
                4
            )))
        );
        let __begin1: Value<Ptr<f64>> =
            Rc::new(RefCell::new({ (*__range1.upgrade().deref()).begin() }));
        let __end1: Value<Ptr<f64>> =
            Rc::new(RefCell::new({ (*__range1.upgrade().deref()).end() }));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut x: f64 = (*__begin1.borrow()).read();
            printf!(
                b"%.9g %.9g %.9g %.9g\n",
                { cyl_bessel_j_21(1.25_f64, x,) },
                { cyl_neumann_22(1.25_f64, x,) },
                { cyl_bessel_i_23(1.25_f64, x,) },
                { cyl_bessel_k_24(1.25_f64, x,) }
            );
            printf!(b"%.9g %.9g\n", { sph_bessel_25(3_u32, x,) }, {
                sph_neumann_26(3_u32, x)
            });
        }
    }
    printf!(
        b"%d %g %g\n",
        (({ expint_17(f64::NAN,) }).is_nan()) as i32,
        { cyl_neumann_27(1, 0_f64,) },
        { cyl_bessel_kl_28(0_f64, 2_f64,) }
    );
    match ::libcc2rs::catch::<()>(&["St12domain_error"], || {
        printf!(b"%g\n", { legendre_5(2_u32, 1.5_f64,) });
        {
            comp_ellint_1_11(1.5_f64)
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_domain_error>>("St12domain_error") {
                {
                    let mut __bytes =
                        (Ptr::<i8>::from_string_literal(b"domain error")).to_c_u8_bytes();
                    __bytes.push(b'\n');
                    match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                        true => __bytes.len() as i32,
                        false => -1,
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    0
}
thread_local!(
    pub static __pi_29: Value<f64> = Rc::new(RefCell::new(3.141592653589793_f64));
);
thread_local!(
    pub static __euler_30: Value<f64> = Rc::new(RefCell::new(0.5772156649015329_f64));
);
thread_local!(
    pub static __epsilon_31: Value<f64> = Rc::new(RefCell::new(2.220446049250313e-16_f64 as f64));
);
thread_local!(
    pub static __infinity_32: Value<f64> = Rc::new(RefCell::new(f64::INFINITY));
);
thread_local!(
    pub static __nan_33: Value<f64> = Rc::new(RefCell::new(f64::NAN));
);
pub fn __assoc_laguerre_34(mut n: u32, mut m: u32, mut x: f64) -> f64 {
    if x < 0_f64 {
        {
            throwing___throw_domain_error_35(Ptr::<i8>::from_string_literal(
                b"negative argument of a Laguerre polynomial",
            ))
        };
    }
    if (x).is_nan() {
        return f64::NAN;
    }
    let mut last: f64 = 0_f64;
    let mut value: f64 = 1_f64;
    {
        let mut k: u32 = 0_u32;
        'loop_: while k < n {
            'for_body: {
                let mut next: f64 = ((((((2_f64 * (k as f64)) + 1_f64) + (m as f64)) - x) * value)
                    - (((k as f64) + (m as f64)) * last))
                    / ((k as f64) + 1_f64);
                last = value;
                value = next;
            }
            k.prefix_inc();
        }
    }
    return value;
}
pub fn __hermite_36(mut n: u32, mut x: f64) -> f64 {
    if (x).is_nan() {
        return f64::NAN;
    }
    let mut last: f64 = 0_f64;
    let mut value: f64 = 1_f64;
    {
        let mut k: u32 = 0_u32;
        'loop_: while k < n {
            'for_body: {
                let mut next: f64 = 2_f64 * ((x * value) - ((k as f64) * last));
                last = value;
                value = next;
            }
            k.prefix_inc();
        }
    }
    return value;
}
pub fn __assoc_legendre_37(mut l: u32, mut m: u32, mut x: f64) -> f64 {
    if (x).is_nan() {
        return f64::NAN;
    }
    if m > l {
        return 0_f64;
    }
    let mut last: f64 = 0_f64;
    let mut value: f64 = 1_f64;
    let mut root: f64 = ((1_f64 - x) * (1_f64 + x)).sqrt();
    {
        let mut k: u32 = 0_u32;
        'loop_: while k < m {
            'for_body: {
                value *= ((2_f64 * (k as f64)) + 1_f64) * root;
            }
            k.prefix_inc();
        }
    }
    {
        let mut k: u32 = m;
        'loop_: while k < l {
            'for_body: {
                let mut next: f64 = (((((2_f64 * (k as f64)) + 1_f64) * x) * value)
                    - (((k as f64) + (m as f64)) * last))
                    / ((((k).wrapping_sub(m)) as f64) + 1_f64);
                last = value;
                value = next;
            }
            k.prefix_inc();
        }
    }
    return value;
}
pub fn __sph_legendre_38(mut l: u32, mut m: u32, mut theta: f64) -> f64 {
    if (theta).is_nan() {
        return f64::NAN;
    }
    if m > l {
        return 0_f64;
    }
    let mut x: f64 = (theta).cos();
    let mut root: f64 = ((theta).sin()).abs();
    let mut last: f64 = 0_f64;
    let mut value: f64 =
        (((2_f64 * (m as f64)) + 1_f64) / (4_f64 * (3.141592653589793_f64 as f64))).sqrt();
    {
        let mut k: u32 = 1_u32;
        'loop_: while k <= m {
            'for_body: {
                value *= -root * (((2_f64 * (k as f64)) - 1_f64) / (2_f64 * (k as f64))).sqrt();
            }
            k.prefix_inc();
        }
    }
    let mut mm: f64 = (m as f64) * (m as f64);
    let mut factor: f64 = 0_f64;
    {
        let mut k: u32 = (m).wrapping_add(1_u32);
        'loop_: while k <= l {
            'for_body: {
                let mut kk: f64 = (k as f64) * (k as f64);
                let mut next_factor: f64 = (((4_f64 * kk) - 1_f64) / (kk - mm)).sqrt();
                let mut next: f64 = next_factor
                    * ((x * value)
                        - (if factor == 0_f64 {
                            0_f64
                        } else {
                            last / factor
                        }));
                last = value;
                value = next;
                factor = next_factor;
            }
            k.prefix_inc();
        }
    }
    return value;
}
pub fn __stirling_rest_39(mut x: f64) -> f64 {
    let mut r: f64 = 1_f64 / (x * x);
    return ((1_f64 / 12_f64)
        - (r * ((1_f64 / 360_f64)
            - (r * ((1_f64 / 1260_f64)
                - (r * ((1_f64 / 1680_f64) - (r * (1_f64 / 1188_f64)))))))))
        / x;
}
pub fn __beta_40(mut x: f64, mut y: f64) -> f64 {
    if ((x).is_nan()) || ((y).is_nan()) {
        return f64::NAN;
    }
    let mut a: f64 = if x < y { x } else { y };
    let mut b: f64 = if x < y { y } else { x };
    let mut sum: f64 = a + b;
    if sum < 170_f64 {
        return libcc2rs::math::tgamma(a)
            * (libcc2rs::math::tgamma(b) / libcc2rs::math::tgamma(sum));
    }
    if a < 15_f64 {
        return ((libcc2rs::math::tgamma(a) * (b / sum).powf(b - 0.5_f64)) * (sum).powf(-a))
            * ((a + ({ __stirling_rest_39(b) })) - ({ __stirling_rest_39(sum) })).exp();
    }
    return ((((2_f64 * (3.141592653589793_f64 as f64)) / b).sqrt() * (a / sum).powf(a - 0.5_f64))
        * (b / sum).powf(b))
        * ((({ __stirling_rest_39(a) }) + ({ __stirling_rest_39(b) }))
            - ({ __stirling_rest_39(sum) }))
        .exp();
}
pub fn __max_of_3_41(mut x: f64, mut y: f64, mut z: f64) -> f64 {
    return ((x).abs()).max(((y).abs()).max((z).abs()));
}
pub fn __carlson_rc_42(mut x: f64, mut y: f64) -> f64 {
    'loop_: while true {
        let mut mean: f64 = (x + (2_f64 * y)) / 3_f64;
        let mut s: f64 = (y - mean) / mean;
        if (s).abs() < 0.001_f64 {
            let mut series: f64 = 1_f64
                + ((s * s)
                    * ((3_f64 / 10_f64)
                        + (s * ((1_f64 / 7_f64)
                            + (s * ((3_f64 / 8_f64)
                                + (s * ((9_f64 / 22_f64) + ((s * 159_f64) / 208_f64)))))))));
            return series / (mean).sqrt();
        }
        let mut lambda: f64 = ((2_f64 * (x).sqrt()) * (y).sqrt()) + y;
        x = (x + lambda) / 4_f64;
        y = (y + lambda) / 4_f64;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __carlson_rf_43(mut x: f64, mut y: f64, mut z: f64) -> f64 {
    'loop_: while true {
        let mut mean: f64 = ((x + y) + z) / 3_f64;
        let mut dx: f64 = 1_f64 - (x / mean);
        let mut dy: f64 = 1_f64 - (y / mean);
        let mut dz: f64 = 1_f64 - (z / mean);
        if ({ __max_of_3_41(dx, dy, dz) }) < 0.001_f64 {
            let mut e2: f64 = (dx * dy) - (dz * dz);
            let mut e3: f64 = (dx * dy) * dz;
            return ((((1_f64 - (e2 / 10_f64)) + (e3 / 14_f64)) + ((e2 * e2) / 24_f64))
                - (((3_f64 * e2) * e3) / 44_f64))
                / (mean).sqrt();
        }
        let mut lambda: f64 =
            (((x).sqrt() * (y).sqrt()) + ((x).sqrt() * (z).sqrt())) + ((y).sqrt() * (z).sqrt());
        x = (x + lambda) / 4_f64;
        y = (y + lambda) / 4_f64;
        z = (z + lambda) / 4_f64;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __carlson_rj_44(mut x: f64, mut y: f64, mut z: f64, mut p: f64) -> f64 {
    let mut sum: f64 = 0_f64;
    let mut scale: f64 = 1_f64;
    'loop_: while true {
        let mut mean: f64 = (((x + y) + z) + (2_f64 * p)) / 5_f64;
        let mut dx: f64 = 1_f64 - (x / mean);
        let mut dy: f64 = 1_f64 - (y / mean);
        let mut dz: f64 = 1_f64 - (z / mean);
        let mut dp: f64 = -((dx + dy) + dz) / 2_f64;
        if ({ __max_of_3_41(dx, dy, ((dz).abs()).max((dp).abs())) }) < 0.001_f64 {
            let mut e2: f64 = (((dx * dy) + (dx * dz)) + (dy * dz)) - ((3_f64 * dp) * dp);
            let mut e3: f64 = (((dx * dy) * dz) + ((2_f64 * e2) * dp)) + (((4_f64 * dp) * dp) * dp);
            let mut e4: f64 =
                (((((2_f64 * dx) * dy) * dz) + (e2 * dp)) + (((3_f64 * dp) * dp) * dp)) * dp;
            let mut e5: f64 = (((dx * dy) * dz) * dp) * dp;
            return (3_f64 * sum)
                + ((scale
                    * ((((((1_f64 - ((3_f64 * e2) / 14_f64)) + (e3 / 6_f64))
                        + (((9_f64 * e2) * e2) / 88_f64))
                        - ((3_f64 * e4) / 22_f64))
                        - (((9_f64 * e2) * e3) / 52_f64))
                        + ((3_f64 * e5) / 26_f64)))
                    / (mean * (mean).sqrt()));
        }
        let mut rx: f64 = (x).sqrt();
        let mut ry: f64 = (y).sqrt();
        let mut rz: f64 = (z).sqrt();
        let mut lambda: f64 = ((rx * ry) + (rx * rz)) + (ry * rz);
        let mut alpha: f64 = (p * ((rx + ry) + rz)) + ((rx * ry) * rz);
        let mut beta: f64 = (p * (p + lambda)) * (p + lambda);
        sum += scale * ({ __carlson_rc_42(alpha * alpha, beta) });
        scale /= 4_f64;
        x = (x + lambda) / 4_f64;
        y = (y + lambda) / 4_f64;
        z = (z + lambda) / 4_f64;
        p = (p + lambda) / 4_f64;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __check_modulus_45(mut k: f64) {
    if (k).abs() > 1_f64 {
        {
            throwing___throw_domain_error_35(Ptr::<i8>::from_string_literal(
                b"modulus of an elliptic integral out of range",
            ))
        };
    }
}
pub fn __comp_ellint_1_46(mut k: f64) -> f64 {
    if ((k).is_nan()) || ((k).abs() >= 1_f64) {
        return f64::NAN;
    }
    return { __carlson_rf_43(0_f64, (1_f64 - k) * (1_f64 + k), 1_f64) };
}
pub fn __comp_ellint_2_47(mut k: f64) -> f64 {
    if (k).is_nan() {
        return f64::NAN;
    }
    if (k).abs() == 1_f64 {
        return 1_f64;
    }
    ({ __check_modulus_45(k) });
    let mut y: f64 = (1_f64 - k) * (1_f64 + k);
    return ({ __carlson_rf_43(0_f64, y, 1_f64) })
        - (((k * k) / 3_f64) * ({ __carlson_rj_44(0_f64, y, 1_f64, 1_f64) }));
}
pub fn __comp_ellint_3_48(mut k: f64, mut nu: f64) -> f64 {
    if ((k).is_nan()) || ((nu).is_nan()) {
        return f64::NAN;
    }
    if nu == 1_f64 {
        return f64::INFINITY;
    }
    ({ __check_modulus_45(k) });
    if nu > 1_f64 {
        {
            throwing___throw_domain_error_35(Ptr::<i8>::from_string_literal(
                b"argument of an elliptic integral out of range",
            ))
        };
    }
    let mut y: f64 = (1_f64 - k) * (1_f64 + k);
    return ({ __carlson_rf_43(0_f64, y, 1_f64) })
        + ((nu / 3_f64) * ({ __carlson_rj_44(0_f64, y, 1_f64, 1_f64 - nu) }));
}
pub fn __ellint_49(mut kind: i32, mut k: f64, mut nu: f64, mut phi: f64) -> f64 {
    if ((k).is_nan()) || ((nu).is_nan()) || ((phi).is_nan()) {
        return f64::NAN;
    }
    ({ __check_modulus_45(k) });
    let mut periods: f64 = ((phi / (3.141592653589793_f64 as f64)) + 0.5_f64).floor();
    let mut rest: f64 = phi - (periods * (3.141592653589793_f64 as f64));
    let mut s: f64 = (rest).sin();
    let mut c: f64 = (rest).cos();
    let mut y: f64 = (1_f64 - (k * s)) * (1_f64 + (k * s));
    let mut value: f64 = s * ({ __carlson_rf_43(c * c, y, 1_f64) });
    if kind == 2 {
        value -=
            (((((k * k) * s) * s) * s) / 3_f64) * ({ __carlson_rj_44(c * c, y, 1_f64, 1_f64) });
    } else if kind == 3 {
        let mut p: f64 = 1_f64 - ((nu * s) * s);
        if p <= 0_f64 {
            {
                throwing___throw_domain_error_35(Ptr::<i8>::from_string_literal(
                    b"argument of an elliptic integral out of range",
                ))
            };
        }
        value += ((((nu * s) * s) * s) / 3_f64) * ({ __carlson_rj_44(c * c, y, 1_f64, p) });
    }
    if periods != 0_f64 {
        value += (2_f64 * periods)
            * (if kind == 1 {
                { __comp_ellint_1_46(k) }
            } else {
                if kind == 2 {
                    { __comp_ellint_2_47(k) }
                } else {
                    { __comp_ellint_3_48(k, nu) }
                }
            });
    }
    return value;
}
pub fn __expint_50(mut x: f64) -> f64 {
    if (x).is_nan() {
        return f64::NAN;
    }
    if x == 0_f64 {
        return -(f64::INFINITY);
    }
    if x < (-1_i32 as f64) {
        let mut b: f64 = 1_f64 - x;
        let mut c: f64 = f64::INFINITY;
        let mut d: f64 = 1_f64 / b;
        let mut value: f64 = d;
        {
            let mut i: i32 = 1;
            'loop_: while i < 1000 {
                'for_body: {
                    let mut a: f64 = -(i as f64) * (i as f64);
                    b += 2_f64;
                    d = 1_f64 / ((a * d) + b);
                    c = b + (a / c);
                    value *= c * d;
                    if ((c * d) - 1_f64).abs() < (2.220446049250313e-16_f64 as f64) {
                        break 'loop_;
                    }
                }
                i.prefix_inc();
            }
        }
        return -value * (x).exp();
    }
    if x > 40_f64 {
        let mut sum: f64 = 1_f64;
        let mut term: f64 = 1_f64;
        {
            let mut i: i32 = 1;
            'loop_: while (i as f64) < x {
                'for_body: {
                    term *= (i as f64) / x;
                    if term < ((2.220446049250313e-16_f64 as f64) / 4_f64) {
                        break 'loop_;
                    }
                    sum += term;
                }
                i.prefix_inc();
            }
        }
        return if x > 709_f64 {
            ((x / 2_f64).exp() * ((x / 2_f64).exp() / x)) * sum
        } else {
            ((x).exp() / x) * sum
        };
    }
    let mut sum: f64 = 0_f64;
    let mut term: f64 = 1_f64;
    {
        let mut i: i32 = 1;
        'loop_: while i < 1000 {
            'for_body: {
                term *= x / (i as f64);
                sum += term / (i as f64);
                if (term).abs() < (((2.220446049250313e-16_f64 as f64) / 4_f64) * (sum).abs()) {
                    break 'loop_;
                }
            }
            i.prefix_inc();
        }
    }
    return ((0.5772156649015329_f64 as f64) + ((x).abs()).ln()) + sum;
}
pub fn __riemann_zeta_51(mut s: f64) -> f64 {
    if (s).is_nan() {
        return f64::NAN;
    }
    if s == 1_f64 {
        return f64::INFINITY;
    }
    if s < 0_f64 {
        let mut rest: f64 = libcc2rs::math::remainder(s, 2_f64);
        let mut sign: f64 = if (s - rest) % (4_f64) == 0_f64 {
            1
        } else {
            -1_i32
        } as f64;
        let mut value: f64 = ((2_f64 * sign)
            * (((3.141592653589793_f64 as f64) / 2_f64) * rest).sin())
            * ({ __riemann_zeta_51(1_f64 - s) });
        return if s > (-150_i32 as f64) {
            (value * (2_f64 * (3.141592653589793_f64 as f64)).powf(s - 1_f64))
                * libcc2rs::math::tgamma(1_f64 - s)
        } else {
            value
                * (libcc2rs::math::lgamma(1_f64 - s)
                    + ((s - 1_f64) * (2_f64 * (3.141592653589793_f64 as f64)).ln()))
                .exp()
        };
    }
    let mut kTerms: i32 = 24;
    let mut sums: [f64; 25] = [0_f64; 25];
    let mut term: f64 = 1_f64;
    let mut sum: f64 = 0_f64;
    {
        let mut i: i32 = 0;
        'loop_: while i <= kTerms {
            'for_body: {
                sum += term;
                sums[(i) as usize] = sum;
                term *= ((4_f64 * ((kTerms + i) as f64)) * ((kTerms - i) as f64))
                    / ((((2 * i) + 1) * ((2 * i) + 2)) as f64);
            }
            i.prefix_inc();
        }
    }
    let mut value: f64 = 0_f64;
    {
        let mut i: i32 = kTerms - 1;
        'loop_: while i >= 0 {
            'for_body: {
                let mut part: f64 =
                    (1_f64 - (sums[(i) as usize] / sum)) * ((i as f64) + 1_f64).powf(-s);
                value += if (i % 2) == 0 { part } else { -part };
            }
            i.prefix_dec();
        }
    }
    return -value / ((1_f64 - s) * (2_f64).ln()).exp_m1();
}
pub fn __check_bessel_52(mut nu: f64, mut x: f64) {
    if (nu < 0_f64) || (x < 0_f64) {
        {
            throwing___throw_domain_error_35(Ptr::<i8>::from_string_literal(
                b"argument of a Bessel function out of range",
            ))
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct cpp2rust_library___bessel_pair {
    #[offset(0)]
    pub first: f64,
    #[offset(8)]
    pub second: f64,
}
pub fn __temme_53(mut mu: f64, mut x: f64, mut modified: bool) -> cpp2rust_library___bessel_pair {
    let mut even: [f64; 11] = [
        1_f64,
        -0.6558780715202539_f64,
        0.16653861138229148_f64,
        -0.009621971527876973_f64,
        -0.0011651675918590652_f64,
        0.0001280502823881162_f64,
        -1.2504934821426706e-06_f64,
        -2.056338416977607e-07_f64,
        5.002007644469223e-09_f64,
        1.0434267116911005e-10_f64,
        -3.696805618642206e-12_f64,
    ];
    let mut odd: [f64; 11] = [
        -0.5772156649015329_f64,
        0.04200263503409524_f64,
        0.04219773455554433_f64,
        -0.0072189432466631_f64,
        0.00021524167411495098_f64,
        2.013485478078824e-05_f64,
        -1.133027231981696e-06_f64,
        -6.116095104481416e-09_f64,
        1.18127457048702e-09_f64,
        -7.782263439905071e-12_f64,
        -5.100370287454476e-13_f64,
    ];
    let mut g1: f64 = 0_f64;
    let mut g2: f64 = 0_f64;
    {
        let mut i: i32 = 10;
        'loop_: while i >= 0 {
            'for_body: {
                g1 = ((g1 * mu) * mu) + odd[(i) as usize];
                g2 = ((g2 * mu) * mu) + even[(i) as usize];
            }
            i.prefix_dec();
        }
    }
    let mut log: f64 = (2_f64 / x).ln();
    let mut sigma: f64 = mu * log;
    let mut angle: f64 = (3.141592653589793_f64 as f64) * mu;
    let mut ratio: f64 = if (angle).abs() < 1e-09_f64 {
        1_f64
    } else {
        angle / (angle).sin()
    };
    let mut sinh: f64 = if (sigma).abs() < 1e-09_f64 {
        1_f64
    } else {
        (sigma).sinh() / sigma
    };
    let mut scale: f64 = if modified {
        1_f64
    } else {
        2_f64 / (3.141592653589793_f64 as f64)
    };
    let mut f: f64 = (scale * ratio) * (((sigma).cosh() * g1) + ((sinh * log) * g2));
    let mut p: f64 = ((scale / 2_f64) * (sigma).exp()) / (g2 - (mu * g1));
    let mut q: f64 = ((scale / 2_f64) * (-sigma).exp()) / (g2 + (mu * g1));
    let mut half: f64 = if (angle).abs() < 1e-09_f64 {
        1_f64
    } else {
        (angle / 2_f64).sin() / (angle / 2_f64)
    };
    let mut r: f64 = if modified {
        0_f64
    } else {
        ((((3.141592653589793_f64 as f64) * angle) / 2_f64) * half) * half
    };
    let mut step: f64 = if modified {
        (x * x) / 4_f64
    } else {
        (-x * x) / 4_f64
    };
    let mut c: f64 = 1_f64;
    let mut first: f64 = f + (r * q);
    let mut second: f64 = p;
    {
        let mut k: i32 = 1;
        'loop_: while k < 1000 {
            'for_body: {
                f = ((((k as f64) * f) + p) + q) / (((k * k) as f64) - (mu * mu));
                c *= step / (k as f64);
                p /= (k as f64) - mu;
                q /= (k as f64) + mu;
                let mut g: f64 = f + (r * q);
                let mut part: f64 = c * g;
                first += part;
                second += c * (p - ((k as f64) * g));
                if ((part).abs() < (((2.220446049250313e-16_f64 as f64) / 4_f64) * (first).abs()))
                    && ((part * (k as f64)).abs()
                        < (((2.220446049250313e-16_f64 as f64) / 4_f64) * (second).abs()))
                {
                    break 'loop_;
                }
            }
            k.prefix_inc();
        }
    }
    if modified {
        return cpp2rust_library___bessel_pair {
            first: first,
            second: ((second * 2_f64) / x),
        };
    }
    return cpp2rust_library___bessel_pair {
        first: -first,
        second: ((-second * 2_f64) / x),
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct cpp2rust_library___bessel_values {
    #[offset(0)]
    pub regular: f64,
    #[offset(8)]
    pub irregular: f64,
}
pub fn __bessel_of_big_54(mut nu: f64, mut x: f64) -> cpp2rust_library___bessel_values {
    let mut mu: f64 = (4_f64 * nu) * nu;
    let mut term: f64 = 1_f64;
    let mut p: f64 = 1_f64;
    let mut q: f64 = 0_f64;
    {
        let mut k: i32 = 1;
        'loop_: while k < 100 {
            'for_body: {
                let mut odd: f64 = (2_f64 * (k as f64)) - 1_f64;
                let mut next: f64 = (term * (mu - (odd * odd))) / (((k * 8) as f64) * x);
                if (next == 0_f64) || (((k as f64) > nu) && ((next).abs() >= (term).abs())) {
                    break 'loop_;
                }
                term = next;
                if (k % 2) == 1 {
                    q += if (k % 4) == 1 { term } else { -term };
                } else {
                    p += if (k % 4) == 0 { term } else { -term };
                }
                if (term).abs() < ((2.220446049250313e-16_f64 as f64) / 4_f64) {
                    break 'loop_;
                }
            }
            k.prefix_inc();
        }
    }
    let mut turn: f64 = ((nu / 2_f64) + 0.25_f64) % (2_f64) * (3.141592653589793_f64 as f64);
    let mut c: f64 = ((x).cos() * (turn).cos()) + ((x).sin() * (turn).sin());
    let mut s: f64 = ((x).sin() * (turn).cos()) - ((x).cos() * (turn).sin());
    let mut scale: f64 = (2_f64 / ((3.141592653589793_f64 as f64) * x)).sqrt();
    return cpp2rust_library___bessel_values {
        regular: (scale * ((p * c) - (q * s))),
        irregular: (scale * ((p * s) + (q * c))),
    };
}
pub fn __bessel_55(mut nu: f64, mut x: f64) -> cpp2rust_library___bessel_values {
    if (x > 25_f64) && (x > ((nu * nu) / 8_f64)) {
        return { __bessel_of_big_54(nu, x) };
    }
    let mut count: i32 = if x < 2_f64 {
        nu + 0.5_f64
    } else {
        (0_f64).max((nu - x) + 1.5_f64)
    } as i32;
    let mut mu: f64 = nu - (count as f64);
    let mut tiny: f64 = 1e-300_f64;
    let mut sign: i32 = 1;
    let mut b: f64 = (2_f64 * nu) / x;
    let mut f: f64 = (nu / x).max(tiny);
    let mut c: f64 = f;
    let mut d: f64 = 0_f64;
    {
        let mut i: i32 = 0;
        'loop_: while i < 100000 {
            'for_body: {
                b += 2_f64 / x;
                d = b - d;
                d = if (d).abs() < tiny { tiny } else { d };
                c = b - (1_f64 / c);
                c = if (c).abs() < tiny { tiny } else { c };
                d = 1_f64 / d;
                let mut change: f64 = c * d;
                f *= change;
                if d < 0_f64 {
                    sign = -sign;
                }
                if (change - 1_f64).abs() < (2.220446049250313e-16_f64 as f64) {
                    break 'loop_;
                }
            }
            i.prefix_inc();
        }
    }
    let mut start: f64 = (sign as f64) * 1e-250_f64;
    let mut j: f64 = start;
    let mut dj: f64 = f * j;
    let mut order: f64 = nu;
    {
        let mut i: i32 = 0;
        'loop_: while i < count {
            'for_body: {
                let mut lower: f64 = ((order / x) * j) + dj;
                order -= 1_f64;
                dj = ((order / x) * lower) - j;
                j = lower;
                if (j).abs() > 1e+250_f64 {
                    return cpp2rust_library___bessel_values {
                        regular: 0_f64,
                        irregular: -(f64::INFINITY),
                    };
                }
            }
            i.prefix_inc();
        }
    }
    if j == 0_f64 {
        j = (2.220446049250313e-16_f64 as f64) * start;
    }
    let mut f_mu: f64 = dj / j;
    let mut wronskian: f64 = 2_f64 / ((3.141592653589793_f64 as f64) * x);
    let mut j_mu: f64 = 0_f64;
    let mut y: f64 = 0_f64;
    let mut y1: f64 = 0_f64;
    if x < 2_f64 {
        let mut pair: cpp2rust_library___bessel_pair = { __temme_53(mu, x, false) };
        y = pair.first;
        y1 = pair.second;
        j_mu = wronskian / ((((mu / x) * y) - y1) - (f_mu * y));
    } else {
        let mut square: f64 = mu * mu;
        let mut ar: f64 = 0.25_f64 - square;
        let mut br: f64 = 2_f64 * x;
        let mut bi: f64 = 2_f64;
        let mut p: f64 = -0.5_f64 / x;
        let mut q: f64 = 1_f64;
        let mut norm: f64 = (p * p) + (q * q);
        let mut cr: f64 = br + (((ar / x) * q) / norm);
        let mut ci: f64 = bi + (((ar / x) * p) / norm);
        norm = (br * br) + (bi * bi);
        let mut dr: f64 = br / norm;
        let mut di: f64 = -bi / norm;
        let mut er: f64 = (cr * dr) - (ci * di);
        let mut ei: f64 = (cr * di) + (ci * dr);
        let mut next: f64 = (p * er) - (q * ei);
        q = (p * ei) + (q * er);
        p = next;
        {
            let mut i: i32 = 2;
            'loop_: while i < 100000 {
                'for_body: {
                    ar += (2 * (i - 1)) as f64;
                    bi += 2_f64;
                    dr = (ar * dr) + br;
                    di = (ar * di) + bi;
                    norm = (cr * cr) + (ci * ci);
                    cr = br + ((ar * cr) / norm);
                    ci = bi - ((ar * ci) / norm);
                    norm = (dr * dr) + (di * di);
                    dr /= norm;
                    di /= -norm;
                    er = (cr * dr) - (ci * di);
                    ei = (cr * di) + (ci * dr);
                    next = (p * er) - (q * ei);
                    q = (p * ei) + (q * er);
                    p = next;
                    if ((er - 1_f64).abs() + (ei).abs()) < (2.220446049250313e-16_f64 as f64) {
                        break 'loop_;
                    }
                }
                i.prefix_inc();
            }
        }
        let mut g: f64 = (p - f_mu) / q;
        j_mu = (wronskian / (((p - f_mu) * g) + q)).sqrt();
        j_mu = (j_mu).copysign(j);
        y = j_mu * g;
        y1 = ((mu / x) * y) - (y * (p + (q / g)));
        if g == 0_f64 {
            y1 = -j_mu * q;
        }
    }
    order = mu;
    {
        let mut i: i32 = 0;
        'loop_: while i < count {
            'for_body: {
                order += 1_f64;
                let mut next: f64 = (((2_f64 * order) / x) * y1) - y;
                y = y1;
                y1 = next;
            }
            i.prefix_inc();
        }
    }
    return cpp2rust_library___bessel_values {
        regular: (start * (j_mu / j)),
        irregular: y,
    };
}
pub fn __modified_bessel_56(mut nu: f64, mut x: f64) -> cpp2rust_library___bessel_values {
    let mut count: i32 = (nu + 0.5_f64) as i32;
    let mut mu: f64 = nu - (count as f64);
    if (x > 700_f64) && (x > (nu * nu)) {
        let mut term: f64 = 1_f64;
        let mut sum: f64 = 1_f64;
        let mut alternating: f64 = 1_f64;
        {
            let mut k: i32 = 1;
            'loop_: while k < 100 {
                'for_body: {
                    let mut odd: f64 = (2_f64 * (k as f64)) - 1_f64;
                    term *= (((4_f64 * nu) * nu) - (odd * odd)) / (((k * 8) as f64) * x);
                    if (term).abs() < ((2.220446049250313e-16_f64 as f64) / 4_f64) {
                        break 'loop_;
                    }
                    sum += term;
                    alternating += if (k % 2) == 1 { -term } else { term };
                }
                k.prefix_inc();
            }
        }
        let mut scale: f64 =
            (x / 2_f64).exp() / ((2_f64 * (3.141592653589793_f64 as f64)) * x).sqrt();
        return cpp2rust_library___bessel_values {
            regular: ((scale * alternating) * (x / 2_f64).exp()),
            irregular: ((((3.141592653589793_f64 as f64) / (2_f64 * x)).sqrt() * (-x).exp()) * sum),
        };
    }
    let mut b: f64 = (2_f64 * nu) / x;
    let mut f: f64 = (nu / x).max(1e-300_f64);
    let mut c: f64 = f;
    let mut d: f64 = 0_f64;
    {
        let mut i: i32 = 0;
        'loop_: while i < 100000 {
            'for_body: {
                b += 2_f64 / x;
                d = 1_f64 / (b + d);
                c = b + (1_f64 / c);
                let mut change: f64 = c * d;
                f *= change;
                if (change - 1_f64).abs() < (2.220446049250313e-16_f64 as f64) {
                    break 'loop_;
                }
            }
            i.prefix_inc();
        }
    }
    let mut start: f64 = 1e-250_f64;
    let mut i_value: f64 = start;
    let mut di: f64 = f * i_value;
    let mut order: f64 = nu;
    {
        let mut i: i32 = 0;
        'loop_: while i < count {
            'for_body: {
                let mut lower: f64 = ((order / x) * i_value) + di;
                order -= 1_f64;
                di = ((order / x) * lower) + i_value;
                i_value = lower;
                if i_value > 1e+250_f64 {
                    return cpp2rust_library___bessel_values {
                        regular: 0_f64,
                        irregular: (f64::INFINITY),
                    };
                }
            }
            i.prefix_inc();
        }
    }
    let mut f_mu: f64 = di / i_value;
    let mut k0: f64 = 0_f64;
    let mut k1: f64 = 0_f64;
    if x < 2_f64 {
        let mut pair: cpp2rust_library___bessel_pair = { __temme_53(mu, x, true) };
        k0 = pair.first;
        k1 = pair.second;
    } else {
        let mut bb: f64 = 2_f64 * (1_f64 + x);
        let mut dd: f64 = 1_f64 / bb;
        let mut change: f64 = dd;
        let mut h: f64 = dd;
        let mut q1: f64 = 0_f64;
        let mut q2: f64 = 1_f64;
        let mut a1: f64 = 0.25_f64 - (mu * mu);
        let mut cc: f64 = a1;
        let mut q: f64 = a1;
        let mut a: f64 = -a1;
        let mut sum: f64 = 1_f64 + (q * change);
        {
            let mut i: i32 = 2;
            'loop_: while i < 100000 {
                'for_body: {
                    a -= (2 * (i - 1)) as f64;
                    cc = (-a * cc) / (i as f64);
                    let mut next: f64 = (q1 - (bb * q2)) / a;
                    q1 = q2;
                    q2 = next;
                    q += cc * next;
                    bb += 2_f64;
                    dd = 1_f64 / (bb + (a * dd));
                    change = ((bb * dd) - 1_f64) * change;
                    h += change;
                    let mut part: f64 = q * change;
                    sum += part;
                    if (part / sum).abs() < (2.220446049250313e-16_f64 as f64) {
                        break 'loop_;
                    }
                }
                i.prefix_inc();
            }
        }
        k0 = (((3.141592653589793_f64 as f64) / (2_f64 * x)).sqrt() * (-x).exp()) / sum;
        k1 = (k0 * (((mu + x) + 0.5_f64) - (a1 * h))) / x;
    }
    let mut i_mu: f64 = 1_f64 / (x * (((f_mu * k0) - ((mu / x) * k0)) + k1));
    order = mu;
    {
        let mut i: i32 = 0;
        'loop_: while i < count {
            'for_body: {
                order += 1_f64;
                let mut next: f64 = (((2_f64 * order) / x) * k1) + k0;
                k0 = k1;
                k1 = next;
            }
            i.prefix_inc();
        }
    }
    return cpp2rust_library___bessel_values {
        regular: (start * (i_mu / i_value)),
        irregular: k0,
    };
}
pub fn __cyl_bessel_j_57(mut nu: f64, mut x: f64) -> f64 {
    {
        __check_bessel_52(nu, x)
    };
    if ((nu).is_nan()) || ((x).is_nan()) {
        return f64::NAN;
    }
    return if x == 0_f64 {
        (if nu == 0_f64 { 1 } else { 0 }) as f64
    } else {
        { ({ __bessel_55(nu, x) }).regular }
    };
}
pub fn __cyl_neumann_58(mut nu: f64, mut x: f64) -> f64 {
    {
        __check_bessel_52(nu, x)
    };
    if ((nu).is_nan()) || ((x).is_nan()) {
        return f64::NAN;
    }
    return if x == 0_f64 {
        -(f64::INFINITY)
    } else {
        { ({ __bessel_55(nu, x) }).irregular }
    };
}
pub fn __cyl_bessel_i_59(mut nu: f64, mut x: f64) -> f64 {
    {
        __check_bessel_52(nu, x)
    };
    if ((nu).is_nan()) || ((x).is_nan()) {
        return f64::NAN;
    }
    return if x == 0_f64 {
        (if nu == 0_f64 { 1 } else { 0 }) as f64
    } else {
        { ({ __modified_bessel_56(nu, x) }).regular }
    };
}
pub fn __cyl_bessel_k_60(mut nu: f64, mut x: f64) -> f64 {
    {
        __check_bessel_52(nu, x)
    };
    if ((nu).is_nan()) || ((x).is_nan()) {
        return f64::NAN;
    }
    return if x == 0_f64 {
        f64::INFINITY
    } else {
        { ({ __modified_bessel_56(nu, x) }).irregular }
    };
}
pub fn __sph_bessel_61(mut n: u32, mut x: f64) -> f64 {
    {
        __check_bessel_52(0_f64, x)
    };
    if (x).is_nan() {
        return f64::NAN;
    }
    return if x == 0_f64 {
        (if n == 0_u32 { 1 } else { 0 }) as f64
    } else {
        ((3.141592653589793_f64 as f64) / (2_f64 * x)).sqrt() * {
            ({ __bessel_55((n as f64) + 0.5_f64, x) }).regular
        }
    };
}
pub fn __sph_neumann_62(mut n: u32, mut x: f64) -> f64 {
    {
        __check_bessel_52(0_f64, x)
    };
    if (x).is_nan() {
        return f64::NAN;
    }
    return if x == 0_f64 {
        -(f64::INFINITY)
    } else {
        ((3.141592653589793_f64 as f64) / (2_f64 * x)).sqrt() * {
            ({ __bessel_55((n as f64) + 0.5_f64, x) }).irregular
        }
    };
}
pub fn assoc_laguerre_3(mut n: u32, mut m: u32, mut x: f64) -> f64 {
    return ({ __assoc_laguerre_34(n, m, x) }) as f64;
}
pub fn assoc_legendre_6(mut l: u32, mut m: u32, mut x: f64) -> f64 {
    return ({ __assoc_legendre_37(l, m, x) }) as f64;
}
pub fn beta_9(mut x: f64, mut y: f64) -> f64 {
    return ({ __beta_40(x, y) }) as f64;
}
pub fn beta_10(mut x: i32, mut y: f64) -> f64 {
    return ({ __beta_40(x as f64, y) }) as f64;
}
pub fn comp_ellint_1_11(mut k: f64) -> f64 {
    return ({ __comp_ellint_1_46(k) }) as f64;
}
pub fn comp_ellint_2_12(mut k: f64) -> f64 {
    return ({ __comp_ellint_2_47(k) }) as f64;
}
pub fn comp_ellint_3_13(mut k: f64, mut nu: f64) -> f64 {
    return ({ __comp_ellint_3_48(k, nu) }) as f64;
}
pub fn cyl_bessel_i_23(mut nu: f64, mut x: f64) -> f64 {
    return ({ __cyl_bessel_i_59(nu, x) }) as f64;
}
pub fn cyl_bessel_j_21(mut nu: f64, mut x: f64) -> f64 {
    return ({ __cyl_bessel_j_57(nu, x) }) as f64;
}
pub fn cyl_bessel_kl_28(mut nu: f64, mut x: f64) -> f64 {
    return { __cyl_bessel_k_60(nu, x) };
}
pub fn cyl_bessel_k_24(mut nu: f64, mut x: f64) -> f64 {
    return ({ __cyl_bessel_k_60(nu, x) }) as f64;
}
pub fn cyl_neumann_22(mut nu: f64, mut x: f64) -> f64 {
    return ({ __cyl_neumann_58(nu, x) }) as f64;
}
pub fn cyl_neumann_27(mut nu: i32, mut x: f64) -> f64 {
    return ({ __cyl_neumann_58(nu as f64, x) }) as f64;
}
pub fn ellint_1_14(mut k: f64, mut phi: f64) -> f64 {
    return ({ __ellint_49(1, k, 0_f64, phi) }) as f64;
}
pub fn ellint_2_15(mut k: f64, mut phi: f64) -> f64 {
    return ({ __ellint_49(2, k, 0_f64, phi) }) as f64;
}
pub fn ellint_3_16(mut k: f64, mut nu: f64, mut phi: f64) -> f64 {
    return ({ __ellint_49(3, k, nu, phi) }) as f64;
}
pub fn expint_17(mut x: f64) -> f64 {
    return ({ __expint_50(x) }) as f64;
}
pub fn expint_18(mut x: i32) -> f64 {
    return ({ __expint_50(x as f64) }) as f64;
}
pub fn hermite_8(mut n: u32, mut x: f64) -> f64 {
    return ({ __hermite_36(n, x) }) as f64;
}
pub fn laguerref_4(mut n: u32, mut x: f32) -> f32 {
    return ({ __assoc_laguerre_34(n, 0_u32, x as f64) }) as f32;
}
pub fn laguerre_2(mut n: u32, mut x: f64) -> f64 {
    return ({ __assoc_laguerre_34(n, 0_u32, x) }) as f64;
}
pub fn legendre_5(mut l: u32, mut x: f64) -> f64 {
    return ({ __assoc_legendre_37(l, 0_u32, x) }) as f64;
}
pub fn riemann_zeta_19(mut s: i32) -> f64 {
    return ({ __riemann_zeta_51(s as f64) }) as f64;
}
pub fn riemann_zeta_20(mut s: f64) -> f64 {
    return ({ __riemann_zeta_51(s) }) as f64;
}
pub fn sph_bessel_25(mut n: u32, mut x: f64) -> f64 {
    return ({ __sph_bessel_61(n, x) }) as f64;
}
pub fn sph_legendre_7(mut l: u32, mut m: u32, mut theta: f64) -> f64 {
    return ({ __sph_legendre_38(l, m, theta) }) as f64;
}
pub fn sph_neumann_26(mut n: u32, mut x: f64) -> f64 {
    return ({ __sph_neumann_62(n, x) }) as f64;
}
pub fn throwing___throw_domain_error_35(mut what: Ptr<i8>) {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_domain_error as ZeroInitialization>::zero_init());
            std_domain_error::constructor_2(__p.clone(), (what).clone());
            __p
        },
        "std::domain_error",
        [
            ("St12domain_error", |__p| Box::new(__p)),
            ("St11logic_error", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))
            }),
        ],
    );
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
    let _ = __pi_29.with(|_| ());
    let _ = __euler_30.with(|_| ());
    let _ = __epsilon_31.with(|_| ());
    let _ = __infinity_32.with(|_| ());
    let _ = __nan_33.with(|_| ());
}
