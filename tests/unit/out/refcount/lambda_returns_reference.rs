extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn __invoke_0(f: LvalueRef<Const<FnPtr<fn(i32) -> i32>>>, args: RvalueRef<i32>) -> i32 {
    let f = f.const_cast();
    let args = args.as_pointer();
    {
        return ({ ({ (*f.upgrade().deref()).clone() }).call((args.read())) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(v, (CxxVector<i32>), |v| CxxVector::construct(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2,])))).decay()),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let n: Value<i32> = Rc::new(RefCell::new(5));
    let f: Value<FnPtr<fn(i32) -> LvalueRef<i32>>> = Rc::new(RefCell::new(lambda!(
        {
            let v: Ptr<CxxVector<i32>> = v.as_pointer();
        },
        |mut i: i32| -> LvalueRef<i32> {
            return LvalueRef::bind(({ (*v.upgrade().deref()).element((i as usize)) }));
        }
    )));
    let g: Value<FnPtr<fn() -> LvalueRef<Const<CxxVector<i32>>>>> = Rc::new(RefCell::new(lambda!(
        {
            let v: Ptr<CxxVector<i32>> = v.as_pointer();
        },
        || -> LvalueRef<Const<CxxVector<i32>>> {
            return LvalueRef::bind((v).clone());
        }
    )));
    let a: Ptr<i32> = ({ (*f.borrow()).call(1) }).as_pointer();
    a.write(7);
    let b: Ptr<i32> = ({ (*f.borrow()).call(0) }).as_pointer();
    b.write(9);
    let c: Ptr<i32> = ({
        lambda!(
            {
                let n: Ptr<i32> = n.as_pointer();
            },
            || -> LvalueRef<i32> {
                return LvalueRef::bind((n).clone());
            }
        )
        .call()
    })
    .as_pointer();
    c.with_mut(|__v| __v.postfix_inc());
    ({ (*f.borrow()).call(1) })
        .as_pointer()
        .with_mut(|__v| __v.postfix_inc());
    let mut d: i32 = (({ (*f.borrow()).call(1) }).as_pointer().read());
    printf!(
        b"%d %d %d %d %zu\n",
        (({ (*v.borrow()).element((0_usize)) }).read()),
        (({ (*v.borrow()).element((1_usize)) }).read()),
        { (*n.borrow()) },
        d,
        (*({ (*g.borrow()).call() }).const_cast().upgrade().deref()).size()
    );
    let w: Ptr<CxxVector<i32>> = ({ (*g.borrow()).call() }).const_cast();
    printf!(
        b"%d\n",
        (({ (*w.upgrade().deref()).element((0_usize)) }).read())
    );
    let mut p: Ptr<i32> = (({ (*f.borrow()).call(0) }).as_pointer());
    printf!(b"%d\n", (p.read()));
    ({ (*f.borrow()).call(0) }).as_pointer().write(3);
    printf!(
        b"%d\n",
        (({ (*w.upgrade().deref()).element((0_usize)) }).read())
    );
    {
        let __range1: Ptr<CxxVector<i32>> = ({ (*g.borrow()).call() }).const_cast();
        let __begin1: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new((*__range1.upgrade().deref()).begin()));
        let __end1: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new((*__range1.upgrade().deref()).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut x: i32 =
                ((Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .const_cast()
                    .read());
            printf!(b"%d ", x);
        }
    }
    let h: Value<FnPtr<fn(i32) -> i32>> = Rc::new(RefCell::new(FnPtr::<fn(i32) -> i32>::new(
        |mut x: i32| -> i32 {
            {
                return (x + 1);
            }
        },
    )));
    let r: Value<Ptr<FnPtr<fn(i32) -> i32>>> =
        Rc::new(RefCell::new(({ cref_1(LvalueRef::bind(h.as_pointer())) })));
    {
        temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            ({
                temporary!(__tmp_0 = Rc::new(RefCell::new(3)));
                reference_wrapper_operator_Call_2(
                    LvalueRef::bind(r.as_pointer()),
                    RvalueRef::bind(__tmp_0.as_pointer()),
                )
            })
        )
    };
    let mut k: Ptr<i32> = ({ cref_3(LvalueRef::bind(n.as_pointer())) });
    printf!(b"%d\n", ((k).read()));
    0
}
pub fn cref_1(object: LvalueRef<Const<FnPtr<fn(i32) -> i32>>>) -> Ptr<FnPtr<fn(i32) -> i32>> {
    let object = object.const_cast();
    return ((object).clone()).bind_lvalue_const().const_cast();
}
pub fn cref_3(object: LvalueRef<Const<i32>>) -> Ptr<i32> {
    let object = object.const_cast();
    return ((object).clone()).bind_lvalue_const().const_cast();
}
pub fn reference_wrapper_operator_Call_2(
    wrapper: LvalueRef<Const<Ptr<FnPtr<fn(i32) -> i32>>>>,
    args: RvalueRef<i32>,
) -> i32 {
    let wrapper = wrapper.const_cast();
    let args = args.as_pointer();
    return ({
        __invoke_0(
            LvalueRef::bind(({ (*wrapper.upgrade().deref()).clone() })),
            RvalueRef::bind((args).clone()),
        )
    });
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
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
