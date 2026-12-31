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
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(v, (CxxVector<Vec<i8>>), |v| CxxVector::construct(
        (v.clone()),
        ()
    ));
    CxxVector::reserve((v.as_pointer()).bind_lvalue(), (8_usize));
    {
        temporary!(__tmp_0: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(
            (v.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_0 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            ))
            .bind_rvalue(),
        )
    };
    let r: Ptr<Vec<i8>> = ({ (*v.borrow()).element((0_usize)) });
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((1)));
    };
    CxxVector::push_back(
        (v.as_pointer()).bind_lvalue(),
        ((r).clone()).bind_lvalue_const(),
    );
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((2)));
    };
    CxxVector::emplace_back(
        (v.as_pointer()).bind_lvalue(),
        (<LvalueRef<Vec<i8>>>::bind((r).clone()),),
    );
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((3)));
    };
    let c: Ptr<Vec<i8>> = (r).clone();
    CxxVector::emplace_back(
        (v.as_pointer()).bind_lvalue(),
        (<LvalueRef<Const<Vec<i8>>>>::bind((c).clone()),),
    );
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((4)));
    };
    CxxVector::emplace_back(
        (v.as_pointer()).bind_lvalue(),
        (<RvalueRef<Vec<i8>>>::bind((r).clone()),),
    );
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((5)));
    };
    {
        temporary!(__tmp_1: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::insert(
            (v.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_1,
                Constructor::construct(
                    (__tmp_1.as_pointer()),
                    (
                        (({ Rc::new(RefCell::new((*v.borrow()).begin())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
            ({ (*v.borrow()).element((1_usize)) }).bind_lvalue_const(),
        )
    };
    {
        match (
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((6)));
                libcc2rs::cout()
            },
            { (((*v.borrow()).size()) as u64) },
        ) {
            (__tmp_2, mut __tmp_3) => {
                __tmp_2.with_mut(|__v: &mut Stream| __v.put((__tmp_3)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    0
}
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Vec<i8>>, (LvalueRef<Vec<i8>>,), OrphanRuleMarker>
    for Vec<i8>
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Vec<i8>>>,
        p: Ptr<Vec<i8>>,
        __args: (LvalueRef<Vec<i8>>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Vec<i8>>();
            (__p.clone()).write({ (*args.upgrade().deref()).clone() });
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<CxxAllocator<Vec<i8>>, (LvalueRef<Const<Vec<i8>>>,), OrphanRuleMarker>
    for Vec<i8>
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Vec<i8>>>,
        p: Ptr<Vec<i8>>,
        __args: (LvalueRef<Const<Vec<i8>>>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.const_cast();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Vec<i8>>();
            (__p.clone()).write({ (*args.upgrade().deref()).clone() });
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<Vec<i8>>, (RvalueRef<Vec<i8>>,), OrphanRuleMarker>
    for Vec<i8>
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Vec<i8>>>,
        p: Ptr<Vec<i8>>,
        __args: (RvalueRef<Vec<i8>>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Vec<i8>>();
            (__p.clone()).write(args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
            __p
        });
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
