// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#![allow(private_bounds)]

use std::any::{Any, TypeId};
use std::cell::{RefCell, UnsafeCell};
use std::collections::HashMap;
use std::marker::PhantomData;
use std::mem::ManuallyDrop;
use std::rc::Rc;

use crate::conversion::{
    ConvertibleTo, ConvertibleToUnsafe, copy_initialize, copy_initialize_unsafe,
};
use crate::fn_ptr_arg::{ArgList, ArgRepr, FnPtrArg, FnPtrArgs, record_from_repr};
use crate::initialization::ZeroInitialization;
use crate::invocable::{Invocable, InvocableUnsafe};
use crate::member_ptr::{MemberFunctionPointer, ObjectParameter};
use crate::rc::Ptr;
use crate::reference::{LvalueRef, LvalueRefUnsafe};
use crate::reinterpret::ByteRepr;
use crate::void::{AnyPtr, ErasedPtr};

pub(crate) trait FnSig: Copy + 'static {
    type Args: FnPtrArgs;
    type Ret: FnPtrArg;
    fn call_direct(self, args: Self::Args) -> Self::Ret;
}

macro_rules! impl_fn_sig {
    () => {
        impl_fn_sig!(@gen A B C D E F G H I J K L M N O P Q S T U V W X Y);
    };
    (@gen $($a:ident)*) => {
        impl<R: FnPtrArg $(, $a: FnPtrArg)*> FnSig for fn($($a,)*) -> R {
            type Args = ($($a,)*);
            type Ret = R;
            #[inline]
            #[allow(non_snake_case)]
            fn call_direct(self, args: Self::Args) -> R {
                let ($($a,)*) = args;
                self($($a,)*)
            }
        }
        impl_fn_sig!(@peel $($a)*);
    };
    (@peel) => {};
    (@peel $head:ident $($tail:ident)*) => {
        impl_fn_sig!(@gen $($tail)*);
    };
}
impl_fn_sig!();

// Build a trampoline adaptor for a function pointer of one type to be called
// through a different type.
trait Adapted: Any {
    fn call_adapted(&self, args: ArgList) -> ArgRepr;

    fn copy_from(&self) -> Option<Rc<dyn Adapted>> {
        None
    }

    fn move_from(&self) -> Option<Rc<dyn Adapted>> {
        None
    }

    fn destroy(&self) {}

    // The address of the captures of an object, whose copies have their own.
    fn closure_address(&self) -> Option<usize> {
        None
    }

    fn specializations(&self) -> &[Rc<dyn Any>] {
        panic!("ub: not a generic lambda");
    }
}

impl<T: FnSig> Adapted for T {
    fn call_adapted(&self, args: ArgList) -> ArgRepr {
        let converted_args = T::Args::from_list(args);
        self.call_direct(converted_args).to_repr()
    }
}

trait Lambda<T: FnSig> {
    fn call(&self, args: T::Args) -> T::Ret;
    fn copy_from(&self) -> Rc<dyn Lambda<T>>;
    fn move_from(&self) -> Rc<dyn Lambda<T>>;
    fn destroy(&self);
}

struct LambdaSafe<L, C> {
    captures: L,
    call: C,
    copy_from: fn(&L) -> L,
    move_from: fn(&L) -> L,
    destroy: fn(&L),
}

struct LambdaUnsafe<L, C> {
    captures: UnsafeCell<L>,
    call: C,
    copy_from: fn(&mut L) -> L,
    move_from: fn(&mut L) -> L,
    destroy: fn(&mut L),
}

// A lambda that is called through a pointer of another type.
struct Closure<T: FnSig>(Rc<dyn Lambda<T>>);

fn address_of<T: ?Sized>(object: &Rc<T>) -> usize {
    Rc::as_ptr(object) as *const () as usize
}

impl<T: FnSig> Adapted for Closure<T> {
    fn call_adapted(&self, args: ArgList) -> ArgRepr {
        let converted_args = T::Args::from_list(args);
        self.0.call(converted_args).to_repr()
    }

    fn copy_from(&self) -> Option<Rc<dyn Adapted>> {
        Some(Rc::new(Closure::<T>(self.0.copy_from())))
    }

    fn move_from(&self) -> Option<Rc<dyn Adapted>> {
        Some(Rc::new(Closure::<T>(self.0.move_from())))
    }

    fn destroy(&self) {
        self.0.destroy();
    }

    fn closure_address(&self) -> Option<usize> {
        Some(address_of(&self.0))
    }
}

// What a pointer refers to that isn't a function of its type.
enum Target<T: FnSig> {
    // An address that can only be compared.
    Address,
    Lambda(Rc<dyn Lambda<T>>),
    // The function or the lambda of another type that this pointer was created
    // from, kept type-erased (but still callable, through `Adapted`).
    Adapted(Rc<dyn Adapted>),
}

struct Shared<T: FnSig> {
    // Address of the function this pointer was created from.
    addr: usize,
    target: Target<T>,
}

// A pointer has the size of one of C++, and so does a lambda: programs store
// them in memory for which they compare the sizes with that of C++. It is the
// function itself, which is called without any overhead, or a `Shared` whose
// address has the highest bit set, which no address of a function has.
pub struct FnPtr<T: FnSig> {
    repr: *const (),
    shared: PhantomData<Rc<Shared<T>>>,
}

const SHARED: usize = 1 << (usize::BITS - 1);

impl<T: FnSig> FnPtr<T> {
    #[inline]
    pub fn null() -> Self {
        FnPtr {
            repr: std::ptr::null(),
            shared: PhantomData,
        }
    }

    fn from_shared(addr: usize, target: Target<T>) -> Self {
        let shared = Rc::into_raw(Rc::new(Shared { addr, target }));
        FnPtr {
            repr: shared.cast::<()>().map_addr(|addr| addr | SHARED),
            shared: PhantomData,
        }
    }

    #[inline]
    fn shared_ptr(&self) -> Option<*const Shared<T>> {
        (self.repr.addr() & SHARED != 0).then(|| self.repr.map_addr(|addr| addr & !SHARED).cast())
    }

    #[inline]
    fn shared(&self) -> Option<&Shared<T>> {
        // SAFETY: `repr` owns a reference to it.
        self.shared_ptr().map(|shared| unsafe { &*shared })
    }

    // The function, if it has the type of the pointer.
    #[inline]
    fn function(&self) -> Option<T> {
        if self.repr.is_null() || self.shared_ptr().is_some() {
            return None;
        }
        // SAFETY: `new` stored a T.
        Some(unsafe { std::mem::transmute_copy::<*const (), T>(&self.repr) })
    }

    fn lambda(&self) -> Option<&Rc<dyn Lambda<T>>> {
        match &self.shared()?.target {
            Target::Lambda(lambda) => Some(lambda),
            _ => None,
        }
    }

    #[inline]
    pub(crate) fn address(&self) -> usize {
        self.shared()
            .map_or_else(|| self.repr.addr(), |shared| shared.addr)
    }

    #[inline]
    pub fn is_null(&self) -> bool {
        self.repr.is_null()
    }

    // A pointer that can only be compared, like SIG_IGN of C.
    pub fn from_int(addr: usize) -> Self {
        if addr == 0 {
            return FnPtr::null();
        }
        Self::from_shared(addr, Target::Address)
    }

    pub fn to_int(&self) -> usize {
        self.address()
    }

    #[inline]
    pub fn new(f: T) -> Self {
        const { assert!(size_of::<T>() == size_of::<*const ()>()) };
        // SAFETY: T is a function pointer.
        let repr = unsafe { std::mem::transmute_copy::<T, *const ()>(&f) };
        debug_assert!(repr.addr() & SHARED == 0);
        FnPtr {
            repr,
            shared: PhantomData,
        }
    }

    // Calls this pointer's function with `args`. Used by the per-arity `call`
    // methods below, which are what generated code actually calls.
    fn call_args(&self, args: T::Args) -> T::Ret {
        if let Some(f) = self.function() {
            return f.call_direct(args);
        }
        match self.shared().map(|shared| &shared.target) {
            Some(Target::Lambda(lambda)) => lambda.call(args),
            Some(Target::Adapted(original)) => {
                T::Ret::from_repr(original.call_adapted(args.to_list()))
            }
            Some(Target::Address) => panic!("ub: calling through incompatible fn pointer type"),
            None => panic!("ub: null fn pointer call"),
        }
    }

    // Builds a `FnPtr<U>` for the same function, automatically synthesizing
    // a call-through adaptor when U isn't this pointer's current or original
    // type. Casting the result back to a type it already had recovers that
    // exact function, calling it directly rather than through an adaptor.
    pub fn cast<U: FnSig>(&self) -> FnPtr<U> {
        // Casting to the same type keeps the pointer as is.
        let same: &dyn Any = self;
        if let Some(same) = same.downcast_ref::<FnPtr<U>>() {
            return same.clone();
        }
        if let Some(f) = self.function() {
            return FnPtr::from_shared(self.address(), Target::Adapted(Rc::new(f)));
        }
        let Some(shared) = self.shared() else {
            return FnPtr::null();
        };
        let target = match &shared.target {
            Target::Address => Target::Address,
            Target::Lambda(lambda) => {
                Target::Adapted(Rc::new(Closure::<T>(lambda.clone())) as Rc<dyn Adapted>)
            }
            Target::Adapted(original) => {
                let any: &dyn Any = &**original;
                if let Some(f) = any.downcast_ref::<U>() {
                    return FnPtr::new(*f);
                }
                match any.downcast_ref::<Closure<U>>() {
                    Some(closure) => Target::Lambda(closure.0.clone()),
                    None => Target::Adapted(original.clone()),
                }
            }
        };
        FnPtr::from_shared(shared.addr, target)
    }

    pub fn copy_from(&self) -> Self {
        self.with_captures(|lambda| lambda.copy_from(), |original| original.copy_from())
    }

    pub fn move_from(&self) -> Self {
        self.with_captures(|lambda| lambda.move_from(), |original| original.move_from())
    }

    // A copy of the pointer, but of a lambda the object with other captures.
    fn with_captures(
        &self,
        lambda: impl Fn(&dyn Lambda<T>) -> Rc<dyn Lambda<T>>,
        original: impl Fn(&dyn Adapted) -> Option<Rc<dyn Adapted>>,
    ) -> Self {
        let Some(shared) = self.shared() else {
            return self.clone();
        };
        let target = match &shared.target {
            Target::Address => None,
            Target::Lambda(object) => Some(Target::Lambda(lambda(&**object))),
            Target::Adapted(object) => original(&**object).map(Target::Adapted),
        };
        match target {
            Some(target) => Self::from_shared(shared.addr, target),
            None => self.clone(),
        }
    }

    pub fn destroy(&self) {
        match self.shared().map(|shared| &shared.target) {
            Some(Target::Lambda(lambda)) => lambda.destroy(),
            Some(Target::Adapted(original)) => original.destroy(),
            Some(Target::Address) | None => return,
        }
        self.forget();
    }
}

impl<T: FnSig> Drop for FnPtr<T> {
    #[inline]
    fn drop(&mut self) {
        if let Some(shared) = self.shared_ptr() {
            // SAFETY: `repr` owns a reference to it.
            drop(unsafe { Rc::from_raw(shared) });
        }
    }
}

// Per-arity, positional `call` methods -- what generated code actually
// invokes, e.g. `fn_ptr.call(a0, a1)`.
macro_rules! impl_fn_ptr_call {
    () => {
        impl_fn_ptr_call!(@gen A B C D E F G H I J K L M N O P Q S T U V W X Y);
    };
    (@object $this:ident $($a:ident)*) => {
        impl<R: FnPtrArg, $this: FnPtrArg $(, $a: FnPtrArg)*> FnPtr<fn($this, $($a,)*) -> R> {
            // The function for the objects of another class, which `object`
            // converts. It compares equal to this one.
            #[allow(non_snake_case, clippy::type_complexity)]
            pub(crate) fn with_object<Object: FnPtrArg>(
                &self,
                object: fn(Object) -> $this,
            ) -> FnPtr<fn(Object, $($a,)*) -> R> {
                if self.is_null() {
                    return FnPtr::null();
                }
                let converted = FnPtr::<fn(Object, $($a,)*) -> R>::from_lambda(
                    (self.clone(), object),
                    |(member, object), this $(, $a)*| member.call(object(this) $(, $a)*),
                    |captures| captures.clone(),
                    |captures| captures.clone(),
                    |_| (),
                );
                let lambda = converted.lambda().unwrap().clone();
                FnPtr::from_shared(self.address(), Target::Lambda(lambda))
            }
        }

        impl<R: FnPtrArg, $this: FnPtrArg $(, $a: FnPtrArg)*>
            MemberFunctionPointer<FnPtr<fn($this, $($a,)*) -> R>>
        {
            #[inline]
            #[allow(non_snake_case, clippy::too_many_arguments)]
            pub fn call(&self, object: $this $(, $a: $a)*) -> R {
                if self.is_null() {
                    panic!("ub: null member function pointer call");
                }
                self.function.call(object $(, $a)*)
            }

            // The pointer to the same member in another class, whose objects
            // have those of this one at `offset`, and which `object` converts.
            pub fn with_object<Object: FnPtrArg>(
                &self,
                object: fn(Object) -> $this,
                offset: isize,
            ) -> MemberFunctionPointer<FnPtr<fn(Object, $($a,)*) -> R>> {
                MemberFunctionPointer::at_offset(
                    self.function.with_object(object),
                    self.offset + offset,
                )
            }
        }

        impl<R, $this: ObjectParameter $(, $a)*>
            MemberFunctionPointer<Option<unsafe fn($this, $($a,)*) -> R>>
        {
            /// # Safety
            /// As that of the member function.
            #[inline]
            #[allow(non_snake_case, clippy::too_many_arguments)]
            pub unsafe fn call(&self, object: $this $(, $a: $a)*) -> R {
                let function = self
                    .function
                    .expect("ub: null member function pointer call");
                unsafe { function(object.at_offset(self.offset) $(, $a)*) }
            }
        }
    };
    (@object) => {};
    (@gen $($a:ident)*) => {
        impl_fn_ptr_call!(@object $($a)*);
        impl<R: FnPtrArg $(, $a: FnPtrArg)*> FnPtr<fn($($a,)*) -> R> {
            #[inline]
            #[allow(non_snake_case, clippy::too_many_arguments)]
            pub fn call(&self $(, $a: $a)*) -> R {
                self.call_args(($($a,)*))
            }

            pub fn from_lambda<Captures: 'static>(
                captures: Captures,
                call: fn(&Captures $(, $a)*) -> R,
                copy_from: fn(&Captures) -> Captures,
                move_from: fn(&Captures) -> Captures,
                destroy: fn(&Captures),
            ) -> Self {
                let lambda = LambdaSafe { captures, call, copy_from, move_from, destroy };
                FnPtr::from_shared(call as usize, Target::Lambda(Rc::new(lambda)))
            }

            pub fn from_lambda_unsafe<Captures: 'static>(
                captures: Captures,
                call: fn(&mut Captures $(, $a)*) -> R,
                copy_from: fn(&mut Captures) -> Captures,
                move_from: fn(&mut Captures) -> Captures,
                destroy: fn(&mut Captures),
            ) -> Self {
                let lambda = LambdaUnsafe {
                    captures: UnsafeCell::new(captures),
                    call,
                    copy_from,
                    move_from,
                    destroy,
                };
                FnPtr::from_shared(call as usize, Target::Lambda(Rc::new(lambda)))
            }
        }

        impl<Captures: 'static, R: FnPtrArg $(, $a: FnPtrArg)*> Lambda<fn($($a,)*) -> R>
            for LambdaSafe<Captures, fn(&Captures $(, $a)*) -> R>
        {
            #[allow(non_snake_case)]
            fn call(&self, ($($a,)*): ($($a,)*)) -> R {
                (self.call)(&self.captures $(, $a)*)
            }

            fn copy_from(&self) -> Rc<dyn Lambda<fn($($a,)*) -> R>> {
                Rc::new(LambdaSafe {
                    captures: (self.copy_from)(&self.captures),
                    call: self.call,
                    copy_from: self.copy_from,
                    move_from: self.move_from,
                    destroy: self.destroy,
                })
            }

            fn move_from(&self) -> Rc<dyn Lambda<fn($($a,)*) -> R>> {
                Rc::new(LambdaSafe {
                    captures: (self.move_from)(&self.captures),
                    call: self.call,
                    copy_from: self.copy_from,
                    move_from: self.move_from,
                    destroy: self.destroy,
                })
            }

            fn destroy(&self) {
                (self.destroy)(&self.captures)
            }
        }

        impl<Captures: 'static, R: FnPtrArg $(, $a: FnPtrArg)*> Lambda<fn($($a,)*) -> R>
            for LambdaUnsafe<Captures, fn(&mut Captures $(, $a)*) -> R>
        {
            #[allow(non_snake_case)]
            fn call(&self, ($($a,)*): ($($a,)*)) -> R {
                (self.call)(unsafe { &mut *self.captures.get() } $(, $a)*)
            }

            fn copy_from(&self) -> Rc<dyn Lambda<fn($($a,)*) -> R>> {
                Rc::new(LambdaUnsafe {
                    captures: UnsafeCell::new((self.copy_from)(unsafe {
                        &mut *self.captures.get()
                    })),
                    call: self.call,
                    copy_from: self.copy_from,
                    move_from: self.move_from,
                    destroy: self.destroy,
                })
            }

            fn move_from(&self) -> Rc<dyn Lambda<fn($($a,)*) -> R>> {
                Rc::new(LambdaUnsafe {
                    captures: UnsafeCell::new((self.move_from)(unsafe {
                        &mut *self.captures.get()
                    })),
                    call: self.call,
                    copy_from: self.copy_from,
                    move_from: self.move_from,
                    destroy: self.destroy,
                })
            }

            fn destroy(&self) {
                (self.destroy)(unsafe { &mut *self.captures.get() })
            }
        }
        impl_fn_ptr_call!(@peel $($a)*);
    };
    (@peel) => {};
    (@peel $head:ident $($tail:ident)*) => {
        impl_fn_ptr_call!(@gen $($tail)*);
    };
}
impl_fn_ptr_call!();

// [func.require]: INVOKE of a function pointer calls the function with its
// parameters copy-initialized from the arguments.
macro_rules! impl_fn_ptr_invocable {
    () => {
        impl_fn_ptr_invocable!(@gen
            (A0 P0 a0) (A1 P1 a1) (A2 P2 a2) (A3 P3 a3) (A4 P4 a4) (A5 P5 a5)
            (A6 P6 a6) (A7 P7 a7) (A8 P8 a8) (A9 P9 a9) (A10 P10 a10) (A11 P11 a11)
            (A12 P12 a12) (A13 P13 a13) (A14 P14 a14) (A15 P15 a15) (A16 P16 a16) (A17 P17 a17)
            (A18 P18 a18) (A19 P19 a19) (A20 P20 a20) (A21 P21 a21) (A22 P22 a22) (A23 P23 a23)
        );
    };
    (@gen $(($A:ident $P:ident $a:ident))*) => {
        impl<$($A, $P,)* R> Invocable<($($A,)*)> for FnPtr<fn($($P),*) -> R>
        where
            R: FnPtrArg,
            $($P: FnPtrArg + ByteRepr + ZeroInitialization, $A: ConvertibleTo<$P>,)*
        {
            type InvocableResult = R;

            fn invoke(this: LvalueRef<Self>, ($($a,)*): ($($A,)*)) -> R {
                let function = this.as_pointer().with(FnPtr::clone);
                function.call($(copy_initialize::<$A, $P>($a)),*)
            }
        }

        impl<$($A, $P,)* R> InvocableUnsafe<($($A,)*)> for FnPtr<fn($($P),*) -> R>
        where
            R: FnPtrArg,
            $($P: FnPtrArg, $A: ConvertibleToUnsafe<$P>,)*
        {
            type InvocableResult = R;

            unsafe fn invoke(this: LvalueRefUnsafe<Self>, ($($a,)*): ($($A,)*)) -> R {
                unsafe {
                    let function = (*this.as_ptr()).clone();
                    function.call($(copy_initialize_unsafe::<$A, $P>($a)),*)
                }
            }
        }

        impl<$($A, $P,)* R> InvocableUnsafe<($($A,)*)> for Option<unsafe fn($($P),*) -> R>
        where
            $($A: ConvertibleToUnsafe<$P>,)*
        {
            type InvocableResult = R;

            unsafe fn invoke(this: LvalueRefUnsafe<Self>, ($($a,)*): ($($A,)*)) -> R {
                unsafe {
                    let function = (*this.as_ptr()).expect("ub: null fn pointer call");
                    function($(copy_initialize_unsafe::<$A, $P>($a)),*)
                }
            }
        }

        impl_fn_ptr_invocable!(@peel $(($A $P $a))*);
    };
    (@peel) => {};
    (@peel $head:tt $($tail:tt)*) => {
        impl_fn_ptr_invocable!(@gen $($tail)*);
    };
}
impl_fn_ptr_invocable!();

#[derive(Clone, Copy)]
pub struct Generic;

impl FnSig for Generic {
    type Args = ();
    type Ret = ();
    fn call_direct(self, _args: ()) {
        panic!("ub: calling a generic lambda without a signature");
    }
}

struct GenericLambda<Captures> {
    captures: Captures,
    specializations: Vec<Rc<dyn Any>>,
    make_specializations: fn(&Captures) -> Vec<Rc<dyn Any>>,
    copy_from: fn(&Captures) -> Captures,
    move_from: fn(&Captures) -> Captures,
    destroy: fn(&Captures),
}

impl<Captures: 'static> GenericLambda<Captures> {
    fn with_captures(&self, captures: Captures) -> Rc<dyn Adapted> {
        Rc::new(GenericLambda {
            specializations: (self.make_specializations)(&captures),
            captures,
            make_specializations: self.make_specializations,
            copy_from: self.copy_from,
            move_from: self.move_from,
            destroy: self.destroy,
        })
    }
}

impl<Captures: 'static> Adapted for GenericLambda<Captures> {
    fn call_adapted(&self, _args: ArgList) -> ArgRepr {
        panic!("ub: calling a generic lambda without a signature");
    }

    fn copy_from(&self) -> Option<Rc<dyn Adapted>> {
        Some(self.with_captures((self.copy_from)(&self.captures)))
    }

    fn move_from(&self) -> Option<Rc<dyn Adapted>> {
        Some(self.with_captures((self.move_from)(&self.captures)))
    }

    fn destroy(&self) {
        (self.destroy)(&self.captures)
    }

    fn specializations(&self) -> &[Rc<dyn Any>] {
        &self.specializations
    }
}

impl FnPtr<Generic> {
    pub fn from_generic_lambda<Captures: 'static>(
        captures: Captures,
        make_specializations: fn(&Captures) -> Vec<Rc<dyn Any>>,
        copy_from: fn(&Captures) -> Captures,
        move_from: fn(&Captures) -> Captures,
        destroy: fn(&Captures),
    ) -> Self {
        let lambda: Rc<dyn Adapted> = Rc::new(GenericLambda {
            specializations: make_specializations(&captures),
            captures,
            make_specializations,
            copy_from,
            move_from,
            destroy,
        });
        FnPtr::from_shared(address_of(&lambda), Target::Adapted(lambda))
    }

    pub fn spec<U: FnSig>(&self, index: usize) -> FnPtr<U> {
        let Some(Target::Adapted(lambda)) = self.shared().map(|shared| &shared.target) else {
            panic!("ub: null fn pointer call");
        };
        lambda.specializations()[index]
            .downcast_ref::<FnPtr<U>>()
            .expect("ub: calling through incompatible fn pointer type")
            .clone()
    }
}

impl<T: FnSig> Clone for FnPtr<T> {
    #[inline]
    fn clone(&self) -> Self {
        if let Some(shared) = self.shared_ptr() {
            // SAFETY: `repr` owns a reference to it.
            unsafe { Rc::increment_strong_count(shared) };
        }
        FnPtr {
            repr: self.repr,
            shared: PhantomData,
        }
    }
}

impl<T: FnSig> Default for FnPtr<T> {
    fn default() -> Self {
        Self::null()
    }
}

impl<T: FnSig> PartialEq for FnPtr<T> {
    fn eq(&self, other: &Self) -> bool {
        self.address() == other.address()
    }
}

impl<T: FnSig> Eq for FnPtr<T> {}

crate::operators!(
    <T: FnSig> FnPtr<T>,
    is_less = |a, b| a.with(|a| b.with(|b| a.address() < b.address())),
    is_greater = |a, b| a.with(|a| b.with(|b| a.address() > b.address())),
    is_less_equal = |a, b| a.with(|a| b.with(|b| a.address() <= b.address())),
    is_greater_equal = |a, b| a.with(|a| b.with(|b| a.address() >= b.address())),
    three_way = |a, b| -> crate::StrongOrdering {
        a.with(|a| b.with(|b| crate::StrongOrdering::from(a.address().cmp(&b.address()))))
    },
    logical_not = |a| -> bool { a.with(FnPtr::is_null) },
);

crate::operators_unsafe!(
    <T: FnSig> FnPtr<T>,
    is_less = |a, b| unsafe { (*a).address() < (*b).address() },
    is_greater = |a, b| unsafe { (*a).address() > (*b).address() },
    is_less_equal = |a, b| unsafe { (*a).address() <= (*b).address() },
    is_greater_equal = |a, b| unsafe { (*a).address() >= (*b).address() },
    three_way = |a, b| -> crate::StrongOrdering {
        unsafe { crate::StrongOrdering::from((*a).address().cmp(&(*b).address())) }
    },
    logical_not = |a| -> bool { unsafe { (*a).is_null() } },
);

impl<T: FnSig> crate::Cpp17EqualityComparable for FnPtr<T> {
    type EqualResult = bool;

    fn equal(
        __return: crate::Ptr<bool>,
        a: crate::LvalueRef<crate::Const<Self>>,
        b: crate::LvalueRef<crate::Const<Self>>,
    ) {
        __return.write(<Self as crate::Cpp17EqualityComparable>::is_equal(a, b));
    }

    fn is_equal(
        a: crate::LvalueRef<crate::Const<Self>>,
        b: crate::LvalueRef<crate::Const<Self>>,
    ) -> bool {
        a.as_pointer()
            .with(|a| b.as_pointer().with(|b| a.address() == b.address()))
    }
}

impl<T: FnSig> crate::NotEqualComparable for FnPtr<T> {
    type NotEqualResult = bool;

    fn not_equal(
        __return: crate::Ptr<bool>,
        a: crate::LvalueRef<crate::Const<Self>>,
        b: crate::LvalueRef<crate::Const<Self>>,
    ) {
        __return.write(<Self as crate::NotEqualComparable>::is_not_equal(a, b));
    }

    fn is_not_equal(
        a: crate::LvalueRef<crate::Const<Self>>,
        b: crate::LvalueRef<crate::Const<Self>>,
    ) -> bool {
        a.as_pointer()
            .with(|a| b.as_pointer().with(|b| a.address() != b.address()))
    }
}

impl<T: FnSig> crate::Cpp17EqualityComparableUnsafe for FnPtr<T> {
    type EqualResult = bool;

    unsafe fn equal(
        __return: *mut bool,
        a: crate::LvalueRefUnsafe<crate::Const<Self>>,
        b: crate::LvalueRefUnsafe<crate::Const<Self>>,
    ) {
        unsafe {
            __return.write(<Self as crate::Cpp17EqualityComparableUnsafe>::is_equal(
                a, b,
            ))
        }
    }

    unsafe fn is_equal(
        a: crate::LvalueRefUnsafe<crate::Const<Self>>,
        b: crate::LvalueRefUnsafe<crate::Const<Self>>,
    ) -> bool {
        unsafe { (*a.as_const_ptr()).address() == (*b.as_const_ptr()).address() }
    }
}

impl<T: FnSig> crate::NotEqualComparableUnsafe for FnPtr<T> {
    type NotEqualResult = bool;

    unsafe fn not_equal(
        __return: *mut bool,
        a: crate::LvalueRefUnsafe<crate::Const<Self>>,
        b: crate::LvalueRefUnsafe<crate::Const<Self>>,
    ) {
        unsafe {
            __return.write(<Self as crate::NotEqualComparableUnsafe>::is_not_equal(
                a, b,
            ))
        }
    }

    unsafe fn is_not_equal(
        a: crate::LvalueRefUnsafe<crate::Const<Self>>,
        b: crate::LvalueRefUnsafe<crate::Const<Self>>,
    ) -> bool {
        unsafe { (*a.as_const_ptr()).address() != (*b.as_const_ptr()).address() }
    }
}

// The functions whose pointers were converted to bytes, by their address, the
// offset of a pointer to a member function, and the type of the pointer.
type SavedFunctions = HashMap<(usize, isize, TypeId), Box<dyn Any>>;

crate::thread::runtime_static! {
    static SAVED: RefCell<SavedFunctions> = RefCell::default();
}

impl<T: FnSig> FnPtr<T> {
    // The address of the function, which `from_address` gives the pointer of, or
    // that of the captures of a closure.
    pub(crate) fn save(&self, offset: isize) -> usize {
        let addr = self.closure_address().unwrap_or_else(|| self.address());
        let has_function = match self.shared() {
            Some(shared) => !matches!(shared.target, Target::Address),
            None => !self.is_null(),
        };
        if has_function {
            SAVED.with_borrow_mut(|saved| {
                saved
                    .entry((addr, offset, TypeId::of::<T>()))
                    .or_insert_with(|| Box::new(self.clone()));
            });
        }
        addr
    }

    fn closure_address(&self) -> Option<usize> {
        match &self.shared()?.target {
            Target::Address => None,
            Target::Lambda(lambda) => Some(address_of(lambda)),
            Target::Adapted(original) => original.closure_address(),
        }
    }

    // Forgets a closure that was destroyed.
    fn forget(&self) {
        let Some(addr) = self.closure_address() else {
            return;
        };
        let references = |shared: *const Shared<T>| {
            // SAFETY: `repr` owns a reference to it.
            Rc::strong_count(&*ManuallyDrop::new(unsafe { Rc::from_raw(shared) }))
        };
        if self.shared_ptr().map_or(0, references) > 1 {
            // The closure is dropped once the table isn't borrowed.
            let _closure =
                SAVED.with_borrow_mut(|saved| saved.remove(&(addr, 0, TypeId::of::<T>())));
        }
    }

    // An address of no function, like that of a pointer whose bytes are being
    // written, gives a pointer that holds only the address and can't be called.
    pub(crate) fn from_address(addr: usize, offset: isize) -> Self {
        SAVED
            .with_borrow(|saved| {
                saved
                    .get(&(addr, offset, TypeId::of::<T>()))
                    .and_then(|function| function.downcast_ref::<Self>())
                    .cloned()
            })
            .unwrap_or_else(|| FnPtr::from_int(addr))
    }
}

impl<T: FnSig> ByteRepr for FnPtr<T> {
    #[inline]
    fn byte_size() -> usize {
        std::mem::size_of::<usize>()
    }
    // A lambda without captures, which has a byte without a value, is stored as
    // the pointer that it converts to.
    fn to_bytes(&self, buf: &mut [u8]) {
        if buf.len() >= Self::byte_size() {
            self.save(0).to_bytes(buf);
        }
    }
    fn from_bytes(buf: &[u8]) -> Self {
        Self::from_address(usize::from_bytes(buf), 0)
    }
    fn assign_bytes(&mut self, buf: &[u8]) {
        if buf.len() >= Self::byte_size() {
            *self = Self::from_bytes(buf);
        }
    }
}

impl<T: FnSig> crate::ZeroInitialization for FnPtr<T> {
    #[inline]
    fn zero_init() -> Self {
        FnPtr::null()
    }
}

impl<T: FnSig> crate::ZeroInitializationUnsafe for FnPtr<T> {
    #[inline]
    unsafe fn zero_init() -> Self {
        FnPtr::null()
    }
}

impl<T: FnSig> FnPtrArg for FnPtr<T> {
    #[inline]
    fn to_repr(self) -> ArgRepr {
        ArgRepr::Record(Box::new(self))
    }
    fn from_repr(r: ArgRepr) -> Self {
        record_from_repr(r)
    }
}

impl<T: FnSig> ErasedPtr for FnPtr<T> {
    fn as_bytes(&self) -> Ptr<u8> {
        panic!("byte view not supported on fn pointer");
    }
    fn place(&self) -> crate::rc::Place {
        panic!("byte view not supported on fn pointer");
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn equals(&self, other: &dyn ErasedPtr) -> bool {
        other.as_any().downcast_ref::<FnPtr<T>>() == Some(self)
    }
    fn is_null(&self) -> bool {
        FnPtr::is_null(self)
    }
    fn to_int(&self) -> usize {
        panic!("function pointer to integer cast is not supported");
    }
}

impl<T: FnSig> FnPtr<T> {
    pub fn to_any(&self) -> AnyPtr {
        AnyPtr {
            ptr: Rc::new(self.clone()),
        }
    }
}

impl AnyPtr {
    pub fn cast_fn<T: FnSig>(&self) -> Option<FnPtr<T>> {
        self.ptr.as_any().downcast_ref::<FnPtr<T>>().cloned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn add_one(x: i32) -> i32 {
        x + 1
    }

    fn twice(x: i32) -> i32 {
        x * 2
    }

    #[test]
    fn has_the_size_of_a_pointer() {
        assert_eq!(size_of::<FnPtr<fn(i32) -> i32>>(), 8);
        assert_eq!(size_of::<FnPtr<Generic>>(), 8);
        let count = Rc::new(5);
        let f = FnPtr::<fn(i32) -> i32>::from_lambda(
            count.clone(),
            |count, x| **count + x,
            Rc::clone,
            Rc::clone,
            |_| (),
        );
        let adapted = f.cast::<fn(u32) -> u32>();
        assert_eq!(adapted.call(1), 6);
        let back = adapted.copy_from().cast::<fn(i32) -> i32>();
        assert_eq!(back.call(2), 7);
        assert!(back == f);
        assert_eq!(Rc::strong_count(&count), 3);
        drop((f, adapted, back));
        assert_eq!(Rc::strong_count(&count), 1);
        assert_eq!(FnPtr::<fn()>::from_int(usize::MAX).to_int(), usize::MAX);
    }

    #[test]
    fn call_null_and_equality() {
        let f = FnPtr::<fn(i32) -> i32>::new(add_one);
        assert!(!f.is_null());
        assert_eq!(f.call(1), 2);
        assert!(f == f.clone());
        assert!(f != FnPtr::new(twice as fn(i32) -> i32));
        assert!(FnPtr::<fn(i32) -> i32>::null().is_null());
        assert!(FnPtr::<fn(i32) -> i32>::null() == FnPtr::default());
        assert!(f != FnPtr::null());
    }

    #[test]
    fn bytes_round_trip() {
        let f = FnPtr::<fn(i32) -> i32>::new(add_one);
        let mut bytes = [0u8; 8];
        f.to_bytes(&mut bytes);
        assert!(FnPtr::from_bytes(&bytes) == f);
        assert_eq!(FnPtr::<fn(i32) -> i32>::from_bytes(&bytes).call(1), 2);
        FnPtr::<fn(i32) -> i32>::null().to_bytes(&mut bytes);
        assert!(FnPtr::<fn(i32) -> i32>::from_bytes(&bytes).is_null());
        // Pointers of which only some bytes were written.
        bytes[0] = 1;
        let partial = FnPtr::<fn(i32) -> i32>::from_bytes(&bytes);
        assert!(!partial.is_null() && partial != f);
        partial.to_bytes(&mut bytes);
        assert_eq!(bytes[0], 1);
    }

    #[test]
    #[should_panic(expected = "ub: null fn pointer call")]
    fn call_null_panics() {
        let f = FnPtr::<fn(i32) -> i32>::null();
        f.call(1);
    }

    #[test]
    fn cast_null_is_null() {
        let f = FnPtr::<fn(i32) -> i32>::null().cast::<fn(u32) -> u32>();
        assert!(f.is_null());
        assert!(f.cast::<fn(i32) -> i32>().is_null());
    }

    #[test]
    fn cast_to_same_type_keeps_pointer() {
        let f = FnPtr::<fn(i32) -> i32>::new(add_one);
        let same = f.cast::<fn(i32) -> i32>();
        assert_eq!(same.call(9), 10);
        assert!(same == f);
    }

    #[test]
    fn cast_same_size_primitive_and_back() {
        fn h(b: usize) -> u64 {
            b as u64
        }
        let f = FnPtr::<fn(usize) -> u64>::new(h);
        let g = f.cast::<fn(u64) -> u64>();
        assert_eq!(g.call(3), 3);
        // Equality is by the original function.
        assert!(g == f.cast::<fn(u64) -> u64>());
        let back = g.cast::<fn(usize) -> u64>();
        assert!(back == f);
        assert_eq!(back.call(3), 3);
    }

    #[test]
    fn cast_pointer_argument_via_reinterpret_cast() {
        fn add_offset(base: Ptr<i32>, offset: i32) -> i32 {
            base.read() + offset
        }
        let val: Ptr<i32> = Ptr::alloc(100);
        let f = FnPtr::<fn(Ptr<i32>, i32) -> i32>::new(add_offset);
        let g = f.cast::<fn(AnyPtr, i32) -> i32>();
        assert_eq!(g.call(val.to_any(), 42), 142);
    }

    #[test]
    #[should_panic(expected = "ub: calling through incompatible fn pointer type")]
    fn cast_incompatible_arity_compiles_but_panics_if_called() {
        let f = FnPtr::<fn(i32, i32) -> i32>::new(|a: i32, b: i32| a + b);
        let g = f.cast::<fn() -> i32>();
        g.call();
    }

    #[test]
    fn cast_chain_through_two_non_matching_types() {
        fn h(x: i32) -> i32 {
            x + 1
        }
        let a = FnPtr::<fn(i32) -> i32>::new(h);
        let b = a.cast::<fn()>();
        let c = b.cast::<fn(u32) -> u32>();
        assert_eq!(c.call(4), 5);
    }

    #[test]
    fn any_ptr_roundtrip() {
        let f = FnPtr::<fn(i32) -> i32>::new(twice);
        let any = f.to_any();
        assert!(!any.is_null());
        let back = any.cast_fn::<fn(i32) -> i32>().unwrap();
        assert_eq!(back.call(21), 42);
        assert!(back == f);
        assert!(any.cast_fn::<fn(u8)>().is_none());
    }

    #[test]
    #[should_panic(expected = "ub: calling through incompatible fn pointer type")]
    fn size_mismatch_does_not_silently_pass_smaller_arg() {
        fn f(x: u32) -> u32 {
            x
        }
        let g = FnPtr::<fn(u32) -> u32>::new(f).cast::<fn(u64) -> u64>();
        g.call(1);
    }
}
