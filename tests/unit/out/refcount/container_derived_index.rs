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
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct S {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: Vec<i8>,
    #[offset(32)]
    pub extra: i32,
}
impl S {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __base).write(vec![0]);
        field!(this, extra).write(3);
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<S>) {
        let _a0 = _a0.as_pointer();
        field!(this, __base)
            .write(field!(_a0, __base).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        field!(this, extra).write({ (*_a0.upgrade().deref()).extra });
    }
    pub fn constructor_12_1(
        this: Ptr<Self>,
        mut __a0: Ptr<i8>,
        __a1: LvalueRef<Const<CxxAllocator<i8>>>,
    ) {
        let __a1 = __a1.const_cast();
        field!(this, __base).write({
            let mut __bytes = (__a0).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        field!(this, extra).write(3);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct V {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: CxxVector<i32>,
}
impl V {
    pub fn constructor_1(this: Ptr<Self>) {
        CxxVector::construct(
            field_ptr!(this, __base),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])))).decay(),
                3,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        );
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<V>) {
        let _a0 = _a0.as_pointer();
        CxxVector::construct(
            field_ptr!(this, __base),
            ((field_ptr!(_a0, __base)).bind_rvalue(),),
        );
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(s, S, |s| {
        temporary!(__tmp_0: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        S::constructor_12_1(
            s.clone(),
            Ptr::<i8>::from_string_literal(b"hello"),
            LvalueRef::bind(temporary!(
                __tmp_0 = Rc::new(RefCell::new(CxxAllocator::zero_init()))
            )),
        )
    });
    (*s.borrow_mut()).__base[0_usize] = 'J' as i8;
    let c: Ptr<S> = s.as_pointer();
    {
        {
            match (
                match (
                    {
                        let mut __tmp_3 = { { (*s.borrow()).__base[0_usize] } };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_3));
                        libcc2rs::cout()
                    },
                    { index!(field!(c, __base), 1_usize).read() },
                ) {
                    (__tmp_2, mut __tmp_4) => {
                        __tmp_2.with_mut(|__v: &mut Stream| __v.put(__tmp_4));
                        (__tmp_2).clone()
                    }
                },
                { (((*s.borrow()).__base).len() - 1) as u64 },
            ) {
                (__tmp_1, mut __tmp_5) => {
                    __tmp_1.with_mut(|__v: &mut Stream| __v.put(__tmp_5));
                }
            };
            {
                libcc2rs::cout()
                    .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&(*s.borrow()).__base)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    object!(v, V::constructor_1());
    ({ ((*v.borrow()).__base).element(1_usize) }).write(7);
    {
        match (
            match (
                {
                    let mut __tmp_8 = { ({ ((*v.borrow()).__base).element(1_usize) }).read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_8));
                    libcc2rs::cout()
                },
                { ({ ((*v.borrow()).__base).back() }).read() },
            ) {
                (__tmp_7, mut __tmp_9) => {
                    __tmp_7.with_mut(|__v: &mut Stream| __v.put(__tmp_9));
                    (__tmp_7).clone()
                }
            },
            { (((*v.borrow()).__base).size()) as u64 },
        ) {
            (__tmp_6, mut __tmp_10) => {
                __tmp_6.with_mut(|__v: &mut Stream| __v.put(__tmp_10));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    {
        let __begin1: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(((*v.borrow()).__base).begin()));
        let __end1: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(((*v.borrow()).__base).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut x: i32 =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read();
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(x));
            };
        }
    }
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
    };
    let t: Value<S> = Rc::new(RefCell::new((*s.borrow()).clone()));
    let _dtor_t = DestroyGuard::new(&t);
    {
        let __s = (Ptr::<i8>::from_string_literal(b"!")).to_c_bytes();
        ((*t.borrow_mut()).__base).append_chars(&__s);
    };
    {
        {
            match (
                {
                    let mut __tmp_12 = { (&(*t.borrow()).__base) == (&(*s.borrow()).__base) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_12));
                    libcc2rs::cout()
                },
                {
                    {
                        let mut __tmp1 = ((*t.borrow()).__base)[(1_usize)
                            ..::std::cmp::min(
                                (1_usize).saturating_add(usize::MAX),
                                ((*t.borrow()).__base).len().saturating_sub(1),
                            )]
                            .to_vec();
                        __tmp1.push(0);
                        __tmp1
                    }
                },
            ) {
                (__tmp_11, mut __tmp_13) => {
                    __tmp_11.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_13)));
                }
            };
            {
                let mut __tmp_14 = { { (*t.borrow()).extra } };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_14));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    let mut p: Ptr<V> = v.as_pointer();
    ({ ((*p.upgrade().deref()).__base).element(0_usize) }).write(9);
    {
        {
            let mut __tmp_15 = { ({ ((*p.upgrade().deref()).__base).element(0_usize) }).read() };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_15));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    0
}
pub fn allocator_allocate_1(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_2(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_construct_3(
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
pub fn allocator_construct_4(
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
pub fn allocator_destroy_5(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_operator_EqualEqual_6(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    _a1: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn __cpp2rust_init_globals() {}
