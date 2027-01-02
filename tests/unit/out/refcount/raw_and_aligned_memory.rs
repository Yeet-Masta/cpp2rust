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
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct Dy {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<Dy>,
    #[offset(8)]
    pub k: i32,
}
impl Dy {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<Dy>, mut k: i32) {
        field!(this, p).write((p).clone());
        field!(this, k).write(k);
    }
}
impl Destructible for Dy {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        printf!(b"~Dy%d\n", field!(this, k).read());
    }
}
pub fn get_0() -> i32 {
    return 3;
}
thread_local!(
    pub static dy_1: Value<Dy> = {
        let __static: Value<Dy> = <Value<Dy> as ZeroInitialization>::zero_init();
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                dy_1.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
fn __init_dy_1() {
    Dy::constructor_1(
        dy_1.with(Value::clone).as_pointer(),
        dy_1.with(|v| v.as_pointer()),
        { get_0() },
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct Ag {
    #[offset(0)]
    #[byte_size(32)]
    pub s: Vec<i8>,
    #[offset(32)]
    #[byte_size(8)]
    pub a: Ptr<Ag>,
}
impl Ag {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Ag>) {
        let _a0 = _a0.as_pointer();
        field!(this, s).write(field!(_a0, s).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        field!(this, a).write({ (*_a0.upgrade().deref()).a.clone() });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, s).write(vec![0]);
        field!(this, a).write(Ptr::<Ag>::null());
    }
}
thread_local!(
    pub static ag_3: Value<Ag> = {
        let __static: Value<Ag> = <Value<Ag> as ZeroInitialization>::zero_init();
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                ag_3.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
fn __init_ag_3() {
    {
        (field_ptr!(ag_3.with(Value::clone).as_pointer(), s)).write({
            let mut __tmp2 = {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
                __bytes.push(0);
                __bytes
            };
            __tmp2.pop();
            (Ptr::<i8>::from_string_literal(b"y")).with_c_str(|__s| __tmp2.extend_from_slice(__s));
            __tmp2.push(0);
            __tmp2
        });
        (field_ptr!(ag_3.with(Value::clone).as_pointer(), a)).write(ag_3.with(|v| v.as_pointer()));
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
#[byte_align(32)]
pub struct Al {
    #[offset(0)]
    pub v: i32,
}
impl Al {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Al {
    fn default() -> Self {
        { Al { v: 7 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct SI {
    #[offset(0)]
    #[byte_size(8)]
    pub me: Ptr<SI>,
    #[offset(8)]
    pub k: i32,
}
thread_local!(
    pub static si_4: Value<SI> = <Value<SI> as ZeroInitialization>::zero_init();
);
fn __init_si_4() {
    {
        (field_ptr!(si_4.with(Value::clone).as_pointer(), me)).write(si_4.with(|v| v.as_pointer()));
        (field_ptr!(si_4.with(Value::clone).as_pointer(), k)).write(4);
    };
}
thread_local!(
    pub static arr_5: Value<Box<[SI]>> = Rc::new(RefCell::new(
        (0..2).map(|_| <SI>::default()).collect::<Box<[SI]>>(),
    ));
);
fn __init_arr_5() {
    {
        ((arr_5.with(Value::clone).as_pointer()).decay().offset(0)).write(SI {
            me: (arr_5.with(|v| v.decay()).offset(1)),
            k: 1,
        });
        ((arr_5.with(Value::clone).as_pointer()).decay().offset(1)).write(SI {
            me: (arr_5.with(|v| v.decay()).offset(0)),
            k: 2,
        });
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct Node {
    #[offset(0)]
    #[byte_size(32)]
    pub n: Vec<i8>,
    #[offset(32)]
    #[byte_size(8)]
    pub up: Ptr<Node>,
}
impl Node {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Node>) {
        let _a0 = _a0.as_pointer();
        field!(this, n).write(field!(_a0, n).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        field!(this, up).write({ (*_a0.upgrade().deref()).up.clone() });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, n).write(vec![0]);
        field!(this, up).write(Ptr::<Node>::null());
    }
}
thread_local!(
    pub static root_6: Value<Node> = {
        let __static: Value<Node> = Rc::new(RefCell::new(Node {
            n: {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"root")).to_c_bytes();
                __bytes.push(0);
                __bytes
            },
            up: Ptr::<Node>::null(),
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                root_6.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    pub static kid_7: Value<Node> = {
        let __static: Value<Node> = Rc::new(RefCell::new(Node {
            n: {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"kid")).to_c_bytes();
                __bytes.push(0);
                __bytes
            },
            up: (root_6.with(|v| v.as_pointer())),
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                kid_7.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
pub fn acc_8(a: LvalueRef<i32>, b: LvalueRef<i32>) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    a.write(1);
    b.write(2);
    {
        let __rhs = b.read();
        a.with_mut(|__v| *__v = *__v + __rhs)
    };
    printf!(b"%d %d\n", a.read(), b.read());
}
pub fn app_9(a: LvalueRef<Vec<i8>>, b: LvalueRef<Const<Vec<i8>>>) {
    let a = a.as_pointer();
    let b = b.const_cast();
    {
        let mut __tmp_0 = { (*b.upgrade().deref()).clone() };
        a.with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_0).chars()));
    };
    {
        let mut __tmp_1 = { (*b.upgrade().deref()).clone() };
        a.with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_1).chars()));
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct P {
    #[offset(0)]
    #[byte_size(24)]
    pub v: CxxVector<i32>,
}
impl P {
    pub fn add(this: LvalueRef<Self>, x: LvalueRef<Const<i32>>) {
        let this = this.as_pointer();
        let x = x.const_cast();
        CxxVector::push_back((field_ptr!(this, v)).bind_lvalue(), x.read());
        CxxVector::push_back((field_ptr!(this, v)).bind_lvalue(), x.read());
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<P>) {
        let _a0 = _a0.as_pointer();
        CxxVector::construct(field_ptr!(this, v), ((field_ptr!(_a0, v)).bind_rvalue(),));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        CxxVector::construct(field_ptr!(this, v), ());
    }
}
pub fn pick_10(a: LvalueRef<i32>, b: LvalueRef<i32>, mut c: bool) -> LvalueRef<i32> {
    let a = a.as_pointer();
    let b = b.as_pointer();
    return LvalueRef::bind(if c { (a).clone() } else { (b).clone() });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    printf!(
        b"%d %s\n",
        field!({ (*dy_1.with(Value::clone).borrow()).p.clone() }, k).read(),
        field_ref!({ (*ag_3.with(Value::clone).borrow()).a.clone() }, s).decay()
    );
    let mut p: Ptr<Al> = Ptr::alloc(<Al>::default());
    printf!(
        b"%d %d\n",
        field!(p, v).read(),
        ((p.to_int()).wrapping_rem(32_usize)) as i32
    );
    p.delete();
    let mut q: Ptr<i32> = Ptr::alloc(3);
    printf!(b"%d\n", q.read());
    q.delete();
    printf!(
        b"%d %d %d\n",
        field!(
            field!({ (*si_4.with(Value::clone).borrow()).me.clone() }, me).cloned(),
            k
        )
        .read(),
        field!(
            {
                (*arr_5.with(Value::clone).borrow())[(0) as usize]
                    .me
                    .clone()
            },
            k
        )
        .read(),
        field!(
            {
                (*arr_5.with(Value::clone).borrow())[(1) as usize]
                    .me
                    .clone()
            },
            k
        )
        .read()
    );
    printf!(
        b"%s\n",
        field_ref!({ (*kid_7.with(Value::clone).borrow()).up.clone() }, n).decay()
    );
    let z: Value<i32> = Rc::new(RefCell::new(0_i32));
    {
        acc_8(
            LvalueRef::bind(z.as_pointer()),
            LvalueRef::bind(z.as_pointer()),
        )
    };
    let s: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"ab")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_s = DestroyGuard::new(&s);
    {
        app_9(
            LvalueRef::bind(s.as_pointer()),
            LvalueRef::bind(s.as_pointer()),
        )
    };
    printf!(b"%s\n", s.decay());
    object!(pp, P::constructor_1());
    {
        temporary!(__tmp_3: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_2: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            CxxVector::assign_list(
                (field_ptr!(pp.as_pointer(), v)).bind_lvalue(),
                (temporary!(
                    __tmp_2 = Rc::new(RefCell::new(CxxInitializerList::new(
                        temporary!(__tmp_3 = Rc::new(RefCell::new(Box::<[_]>::from([5,])))).decay(),
                        1
                    )))
                ))
                .bind_parameter_object(),
            );
        }
    };
    CxxVector::reserve((field_ptr!(pp.as_pointer(), v)).bind_lvalue(), 9_usize);
    {
        P::add(
            LvalueRef::bind(pp.as_pointer()),
            LvalueRef::bind({ ((*pp.borrow()).v).element(0_usize) }),
        )
    };
    printf!(
        b"%zu %d\n",
        { ((*pp.borrow()).v).size() },
        ({ ((*pp.borrow()).v).element(2_usize) }).read()
    );
    let a: Value<i32> = Rc::new(RefCell::new(1));
    let b: Value<i32> = Rc::new(RefCell::new(2));
    ({
        pick_10(
            LvalueRef::bind(a.as_pointer()),
            LvalueRef::bind(b.as_pointer()),
            false,
        )
    })
    .as_pointer()
    .write(9);
    swap(
        (({
            pick_10(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
                true,
            )
        })
        .as_pointer())
        .bind_lvalue(),
        (({
            pick_10(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
                false,
            )
        })
        .as_pointer())
        .bind_lvalue(),
    );
    printf!(b"%d %d\n", *a.borrow(), *b.borrow());
    let mut raw_: AnyPtr =
        libcc2rs::c_malloc((3_usize).wrapping_mul(::std::mem::size_of::<[i32; 2]>() as usize));
    let mut m: Ptr<Box<[i32]>> = raw_.reinterpret_cast::<i32>().to_array(2);
    elem!(m.offset((1) as isize).decay(), 1).write(6);
    elem!(m.offset((2) as isize).decay(), 0).write(5);
    printf!(
        b"%d %d\n",
        elem!(m.offset((1) as isize).decay(), 1).read(),
        (m.offset((1) as isize).decay().offset((2) as isize)).read()
    );
    libcc2rs::c_free((raw_).clone());
    let buf: Value<Box<[i8]>> = Rc::new(RefCell::new((0..64).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let mut sp: Ptr<Vec<i8>> = {
        let __p = ((buf.decay()).to_any()).reinterpret_cast::<Vec<i8>>();
        (__p.clone()).write({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"place")).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        __p
    };
    printf!(b"%s\n", sp.decay());
    {
        destroy_at_11((sp).clone())
    };
    let mm: Value<[u128; 2]> = Rc::new(RefCell::new([0; 2]));
    printf!(b"%zu\n", 16usize);
    let _ = ls_12.with(|_| ());
    printf!(b"%s\n", ls_12.with(Ptr::clone).decay());
    return 0;
}
thread_local!(
    static __static_tmp_0: Value<Vec<i8>> = {
        let __static: Value<Vec<i8>> = Rc::new(RefCell::new({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"ext")).to_c_bytes();
            __bytes.push(0);
            __bytes
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                __static_tmp_0.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
    static ls_12: Ptr<Vec<i8>> = __static_tmp_0.with(Value::as_pointer);
);
pub fn allocator_operator_EqualEqual_13(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    _a1: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn destroy_object_14(mut location: Ptr<Vec<i8>>) {
    {
        Destructible::destroy(ReferenceBinding::bind_lvalue((location).clone()));
    }
}
pub fn destroy_at_11(mut location: Ptr<Vec<i8>>) {
    {
        destroy_object_14((location).clone())
    };
}
pub fn allocator_allocate_15(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_16(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_construct_17(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: Ptr<i32>,
    args: LvalueRef<Const<i32>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_18(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: Ptr<i32>,
    args: RvalueRef<i32>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_destroy_19(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn __cpp2rust_init_globals() {
    __init_si_4();
    __init_arr_5();
    let _ = dy_1.with(|_| ());
    __init_dy_1();
    let _ = ag_3.with(|_| ());
    __init_ag_3();
    let _ = si_4.with(|_| ());
    let _ = arr_5.with(|_| ());
    let _ = root_6.with(|_| ());
    let _ = kid_7.with(|_| ());
}
