extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn __cpp2rust_invoke_memfun_ref_0(
    f: LvalueRef<Const<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<Vec<i8>>>) -> u64>>>>,
    object: LvalueRef<Vec<i8>>,
) -> u64 {
    let f = f.const_cast();
    let object = object.as_pointer();
    return ({ (f.read()).call(LvalueRef::bind((object).clone())) });
}
pub fn __invoke_1(
    f: LvalueRef<Const<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<Vec<i8>>>) -> u64>>>>,
    args: LvalueRef<Vec<i8>>,
) -> u64 {
    let f = f.const_cast();
    let args = args.as_pointer();
    {
        {
            return ({
                __cpp2rust_invoke_memfun_ref_0(
                    LvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            });
        }
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_mem_fn_unsigned_long__std_basic_string_char__ptr____const_noexcept_ {
    #[offset(0)]
    #[byte_size(16)]
    member_: MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<Vec<i8>>>) -> u64>>,
}
impl std___cpp2rust_mem_fn_unsigned_long__std_basic_string_char__ptr____const_noexcept_ {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut member: MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<Vec<i8>>>) -> u64>>,
    ) {
        field!(this, member_).write((member).clone());
    }
    pub fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        args: LvalueRef<Vec<i8>>,
    ) -> u64 {
        let this = this.const_cast();
        let args = args.as_pointer();
        return ({
            __invoke_1(
                LvalueRef::bind(field_ptr!(this, member_)),
                LvalueRef::bind((args).clone()),
            )
        });
    }
}
pub fn mem_fn_2(
    mut member: MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<Vec<i8>>>) -> u64>>,
) -> std___cpp2rust_mem_fn_unsigned_long__std_basic_string_char__ptr____const_noexcept_ {
    return {
        let __v: Value<
            std___cpp2rust_mem_fn_unsigned_long__std_basic_string_char__ptr____const_noexcept_,
        > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std___cpp2rust_mem_fn_unsigned_long__std_basic_string_char__ptr____const_noexcept_::constructor_1(__v.as_pointer(), (member ).clone() ) ;
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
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
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct B {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<B_VTable>,
    #[offset(8)]
    pub a: i32,
}
pub struct B_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<B>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub f: fn(LvalueRef<B>, i32) -> i32,
}
impl B {
    const __VTABLE_0: B_VTable = B_VTable {
        __type: TypeInfo::of::<B>(c"1B"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<B>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        f: |__this, __a0| B::f(LvalueRef::bind(__this.as_pointer()), __a0),
    };
    pub fn f_virtual(this: LvalueRef<B>, __a0: i32) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().f;
        __f(this, __a0)
    }
}
impl Polymorphic for B {
    fn dynamic_cast<__D: 'static>(__p: Ptr<B>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl B {
    pub fn f(this: LvalueRef<Self>, mut x: i32) -> i32 {
        let this = this.as_pointer();
        return (x + this.with(|__s| __s.a));
    }
    pub fn g(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return (this.with(|__s| __s.a) * 2);
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&B::__VTABLE_0));
        field!(this, a).write(1);
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<B>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&B::__VTABLE_0));
        field!(this, a).write(_a0.with(|__s| __s.a));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<B>) {
        let _a0 = _a0.as_pointer();
        field!(this, __vptr).write(VPtr::new(&B::__VTABLE_0));
        field!(this, a).write({ (*_a0.upgrade().deref()).a });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct D {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: B,
    #[offset(12)]
    pub b: i32,
}
impl D {
    const __VTABLE_0: B_VTable = B_VTable {
        __type: TypeInfo::of::<D>(c"1D"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<D>(offset_of_field!(D, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<D>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<B>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        f: |__this, __a0| {
            D::f(
                LvalueRef::bind(
                    (__this.as_pointer()).derived_ptr::<D>(offset_of_field!(D, __base)),
                ),
                __a0,
            )
        },
    };
    pub fn f_virtual(this: LvalueRef<D>, __a0: i32) -> i32 {
        B::f_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl Upcast<B> for D {
    fn upcast(__p: Ptr<D>) -> Ptr<B> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<D> for B {
    fn downcast(__p: Ptr<B>) -> Ptr<D> {
        (__p).map_non_null(|__p| __p.derived_ptr::<D>(offset_of_field!(D, __base)))
    }
}
impl Polymorphic for D {
    fn dynamic_cast<__D: 'static>(__p: Ptr<D>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl D {
    pub fn f(this: LvalueRef<Self>, mut x: i32) -> i32 {
        let this = this.as_pointer();
        return (x - this.with(|__s| __s.b));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        B::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&D::__VTABLE_0));
        field!(this, b).write(2);
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<D>>) {
        let _a0 = _a0.const_cast();
        B::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&D::__VTABLE_0));
        field!(this, b).write(_a0.with(|__s| __s.b));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<D>) {
        let _a0 = _a0.as_pointer();
        B::constructor_3(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&D::__VTABLE_0));
        field!(this, b).write({ (*_a0.upgrade().deref()).b });
    }
}
pub fn sum_3(n: i32, __args: Box<[VaArg]>) -> i32 {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
    let n: Value<i32> = Rc::new(RefCell::new(n));
    let ap: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
    (*ap.borrow_mut()) = __args.decay();
    let mut s: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while (i < (*n.borrow())) {
            'for_body: {
                s += (*ap.borrow_mut()).arg::<i32>();
            }
            i.prefix_inc();
        }
    };
    return s;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut pf: MemberFunctionPointer<FnPtr<fn(LvalueRef<B>, i32) -> i32>> =
        MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<B>, i32) -> i32>::new(B::f_virtual));
    object!(d, D::constructor_1());
    let mut b: Ptr<B> = (field_ptr!(d.as_pointer(), __base));
    printf!(
        b"%d %d\n",
        ({ pf.call(LvalueRef::bind((b).clone()), 10,) }),
        ({ pf.call(LvalueRef::bind(field_ptr!(d.as_pointer(), __base)), 3,) })
    );
    let mut pg: MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<D>>) -> i32>> =
        (MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<Const<B>>) -> i32>::new(B::g)))
            .with_object(
                |__this: LvalueRef<Const<D>>| {
                    LvalueRef::bind(
                        (__this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
                    )
                },
                ((offset_of_field!(D, __base)) as isize),
            );
    printf!(b"%d\n", ({ pg.call(LvalueRef::bind(d.as_pointer()),) }));
    let mut pm: DataMemberPointer = DataMemberPointer::from_offset(offset_of_field!(B, a) as isize);
    let mut pd: DataMemberPointer = (pm).convert(((offset_of_field!(D, __base)) as isize));
    (d.as_pointer()).member::<i32>(pd).write(9);
    printf!(
        b"%d %d\n",
        { (*d.borrow()).__base.a },
        ((b).member::<i32>(pm).read())
    );
    let mut ps: FnPtr<fn(i32, Box<[VaArg]>) -> i32> =
        FnPtr::<fn(i32, Box<[VaArg]>) -> i32>::new(sum_3);
    printf!(
        b"%d\n",
        ({ ps.call(3, Box::new([(1).into(), (2).into(), (3).into(),])) })
    );
    let mut pp: FnPtr<fn(Ptr<i8>, Box<[VaArg]>) -> i32> =
        FnPtr::<fn(Ptr<i8>, Box<[VaArg]>) -> i32>::new(printf_pointer_4);
    ({
        pp.call(
            Ptr::<i8>::from_string_literal(b"%s\n"),
            Box::new([(Ptr::<i8>::from_string_literal(b"hi")).into()]),
        )
    });
    let mut sz: MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<Vec<i8>>>) -> usize>> =
        MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<Const<Vec<i8>>>) -> usize>::new(
            size_pointer_5,
        ));
    let s: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"abc")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_s = DestroyGuard::new(&s);
    printf!(b"%zu\n", ({ sz.call(LvalueRef::bind(s.as_pointer()),) }));
    let mut pb: MemberFunctionPointer<FnPtr<fn(LvalueRef<CxxVector<i32>>, LvalueRef<Const<i32>>)>> =
        MemberFunctionPointer::new(
            FnPtr::<fn(LvalueRef<CxxVector<i32>>, LvalueRef<Const<i32>>)>::new(push_back_pointer_6),
        );
    object!(v, (CxxVector<i32>), |v| CxxVector::construct(
        (v.clone()),
        ()
    ));
    {
        temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_0 = Rc::new(RefCell::new(4)));
            pb.call(
                LvalueRef::bind(v.as_pointer()),
                LvalueRef::bind(__tmp_0.as_pointer()),
            )
        })
    };
    printf!(b"%d\n", (({ (*v.borrow()).element((0_usize)) }).read()));
    let mf: Value<
        std___cpp2rust_mem_fn_unsigned_long__std_basic_string_char__ptr____const_noexcept_,
    > = Rc::new(RefCell::new(
        ({
            mem_fn_2(
                (MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<Const<Vec<i8>>>) -> usize>::new(
                    length_pointer_7,
                )))
                .cast::<fn(LvalueRef<Const<Vec<i8>>>) -> u64>(),
            )
        }),
    ));
    printf!(
        b"%zu\n",
        ({
            std___cpp2rust_mem_fn_unsigned_long__std_basic_string_char__ptr____const_noexcept_ :: operator_call_2_class_std_basic_string_char__ref ( LvalueRef::bind(mf .as_pointer() ) , LvalueRef ::bind ( s .as_pointer() ) , )
        })
    );
    printf!(
        b"%d %d\n",
        ((pf == MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<B>, i32) -> i32>::new(
            B::f_virtual
        ))) as i32),
        ((!((pf).is_null())) as i32)
    );
    0
}
pub fn printf_pointer_4(arg0: Ptr<i8>, __args: Box<[VaArg]>) -> i32 {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
    let arg0: Value<Ptr<i8>> = Rc::new(RefCell::new(arg0));
    let list: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
    (*list.borrow_mut()) = __args.decay();
    return libcc2rs::c_vfprintf(
        libcc2rs::c_stdout(),
        ({ (*arg0.borrow()).clone() }),
        ({ (*list.borrow()).clone() }),
    );
}
pub fn size_pointer_5(arg0: LvalueRef<Const<Vec<i8>>>) -> usize {
    let arg0 = arg0.const_cast();
    return ((*arg0.upgrade().deref()).len() - 1);
}
pub fn push_back_pointer_6(arg0: LvalueRef<CxxVector<i32>>, arg1: LvalueRef<Const<i32>>) {
    let arg0 = arg0.as_pointer();
    let arg1 = arg1.const_cast();
    CxxVector::push_back(((arg0).clone()).bind_lvalue(), (arg1.read()));
    return;
}
pub fn length_pointer_7(arg0: LvalueRef<Const<Vec<i8>>>) -> usize {
    let arg0 = arg0.const_cast();
    return ((*arg0.upgrade().deref()).len() - 1);
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
