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
#[byte_size(4)]
pub struct Two__lambda_at_no_unique_address_lambdas_cpp_22_12____lambda_at_no_unique_address_lambdas_cpp_23_12__
{
    #[offset(0)]
    #[byte_size(1)]
    pub f: FnPtr<fn(i32) -> i32>,
    #[offset(0)]
    #[byte_size(1)]
    pub g: FnPtr<fn(i32) -> i32>,
    #[offset(0)]
    pub n: i32,
}
impl Two__lambda_at_no_unique_address_lambdas_cpp_22_12____lambda_at_no_unique_address_lambdas_cpp_23_12__ { pub fn getf ( this: LvalueRef<Self> , ) -> LvalueRef<FnPtr<fn(i32 ,) -> i32 > > { let this = this.as_pointer(); return LvalueRef ::bind ( overlapped_field_ptr!(this , f) ) ;
} pub fn getg ( this: LvalueRef<Self> , ) -> LvalueRef<FnPtr<fn(i32 ,) -> i32 > > { let this = this.as_pointer(); return LvalueRef ::bind ( overlapped_field_ptr!(this , g) ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Box__lambda_at_no_unique_address_lambdas_cpp_22_12__ {
    #[offset(0)]
    #[byte_size(1)]
    pub f: FnPtr<fn(i32) -> i32>,
}
impl Box__lambda_at_no_unique_address_lambdas_cpp_22_12__ {
    pub fn ptr(this: LvalueRef<Self>) -> Ptr<FnPtr<fn(i32) -> i32>> {
        let this = this.as_pointer();
        return (overlapped_field_ptr!(this, f));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Box__lambda_at_no_unique_address_lambdas_cpp_23_12__ {
    #[offset(0)]
    #[byte_size(1)]
    pub f: FnPtr<fn(i32) -> i32>,
}
impl Box__lambda_at_no_unique_address_lambdas_cpp_23_12__ {
    pub fn ptr(this: LvalueRef<Self>) -> Ptr<FnPtr<fn(i32) -> i32>> {
        let this = this.as_pointer();
        return (overlapped_field_ptr!(this, f));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Boxes__lambda_at_no_unique_address_lambdas_cpp_22_12____lambda_at_no_unique_address_lambdas_cpp_23_12__
{
    #[offset(0)]
    #[byte_size(1)]
    pub f: Box__lambda_at_no_unique_address_lambdas_cpp_22_12__,
    #[offset(0)]
    #[byte_size(1)]
    pub g: Box__lambda_at_no_unique_address_lambdas_cpp_23_12__,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<FnPtr<fn(i32) -> i32>> = Rc::new(RefCell::new(FnPtr::<fn(i32) -> i32>::new(
        |mut x: i32| -> i32 {
            {
                return (x + 1);
            }
        },
    )));
    let b: Value<FnPtr<fn(i32) -> i32>> = Rc::new(RefCell::new(FnPtr::<fn(i32) -> i32>::new(
        |mut x: i32| -> i32 {
            {
                return (x * 10);
            }
        },
    )));
    let t : Value<Two__lambda_at_no_unique_address_lambdas_cpp_22_12____lambda_at_no_unique_address_lambdas_cpp_23_12__ > = Rc::new(RefCell::new(Two__lambda_at_no_unique_address_lambdas_cpp_22_12____lambda_at_no_unique_address_lambdas_cpp_23_12__ { f : (*a.borrow()) .copy_from() , g : (*b.borrow()) .copy_from() , n : 3 , } )) ;
    printf!(
        b"%d %d\n",
        ({
            ({ ((*(( { Two__lambda_at_no_unique_address_lambdas_cpp_22_12____lambda_at_no_unique_address_lambdas_cpp_23_12__ :: getf ( LvalueRef::bind(t .as_pointer() ) , ) } ) ).as_pointer().upgrade().deref()) ).clone() }) .call ( 2 , )
        }),
        ({
            ({ ((*(( { Two__lambda_at_no_unique_address_lambdas_cpp_22_12____lambda_at_no_unique_address_lambdas_cpp_23_12__ :: getg ( LvalueRef::bind(t .as_pointer() ) , ) } ) ).as_pointer().upgrade().deref()) ).clone() }) .call ( 2 , )
        })
    );
    let r: Ptr<FnPtr<fn(i32) -> i32>> = overlapped_field_ptr!(t.as_pointer(), g);
    let mut p: Ptr<FnPtr<fn(i32) -> i32>> = (overlapped_field_ptr!(t.as_pointer(), f));
    printf!(
        b"%d %d %d\n",
        ({ ({ (*r.upgrade().deref()).clone() }).call(5,) }),
        ({ ({ (*p.upgrade().deref()).clone() }).call(5,) }),
        ({ ({ ((*t.borrow()).f).clone() }).call(1,) })
    );
    let v : Value<Box<[ Two__lambda_at_no_unique_address_lambdas_cpp_22_12____lambda_at_no_unique_address_lambdas_cpp_23_12__ ]> > = Rc::new(RefCell::new(Box::<[_]>::from( [ Two__lambda_at_no_unique_address_lambdas_cpp_22_12____lambda_at_no_unique_address_lambdas_cpp_23_12__ { f : (*a.borrow()) .copy_from() , g : (*b.borrow()) .copy_from() , n : 3 , } , Two__lambda_at_no_unique_address_lambdas_cpp_22_12____lambda_at_no_unique_address_lambdas_cpp_23_12__ { f : (*a.borrow()) .copy_from() , g : (*b.borrow()) .copy_from() , n : 4 , } , ] ) )) ;
    printf!(
        b"%d %d\n",
        ({
            ({ ((*(( { Two__lambda_at_no_unique_address_lambdas_cpp_22_12____lambda_at_no_unique_address_lambdas_cpp_23_12__ :: getf ( LvalueRef::bind(v .decay() .offset(1 ) ) , ) } ) ).as_pointer().upgrade().deref()) ).clone() }) .call ( 2 , )
        }),
        ({
            ({ ((*(( { Two__lambda_at_no_unique_address_lambdas_cpp_22_12____lambda_at_no_unique_address_lambdas_cpp_23_12__ :: getg ( LvalueRef::bind(v .decay() .offset(1 ) ) , ) } ) ).as_pointer().upgrade().deref()) ).clone() }) .call ( 2 , )
        })
    );
    let x : Value<Boxes__lambda_at_no_unique_address_lambdas_cpp_22_12____lambda_at_no_unique_address_lambdas_cpp_23_12__ > = Rc::new(RefCell::new(Boxes__lambda_at_no_unique_address_lambdas_cpp_22_12____lambda_at_no_unique_address_lambdas_cpp_23_12__ { f : Box__lambda_at_no_unique_address_lambdas_cpp_22_12__ { f : (*a.borrow()) .copy_from() , } , g : Box__lambda_at_no_unique_address_lambdas_cpp_23_12__ { f : (*b.borrow()) .copy_from() , } , } )) ;
    let mut q: Ptr<FnPtr<fn(i32) -> i32>> = ({
        Box__lambda_at_no_unique_address_lambdas_cpp_23_12__::ptr(LvalueRef::bind(field_ptr!(
            x.as_pointer(),
            g
        )))
    });
    printf!(
        b"%d %d\n",
        ({
            ({
                (*({
                    Box__lambda_at_no_unique_address_lambdas_cpp_22_12__::ptr(LvalueRef::bind(
                        field_ptr!(x.as_pointer(), f),
                    ))
                })
                .upgrade()
                .deref())
                .clone()
            })
            .call(7)
        }),
        ({ ({ (*q.upgrade().deref()).clone() }).call(7,) })
    );
    printf!(
        b"%d\n",
        (({ (q).clone() } == {
            ({
                Box__lambda_at_no_unique_address_lambdas_cpp_23_12__::ptr(LvalueRef::bind(
                    field_ptr!(x.as_pointer(), g),
                ))
            })
        }) as i32)
    );
    0
}
pub fn __cpp2rust_init_globals() {}
