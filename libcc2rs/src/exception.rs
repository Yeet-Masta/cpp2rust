// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// C++ exceptions.
//
// A throw first looks for a handler of the exception in the try blocks that are
// being executed. If there is none, or a noexcept function is found before one,
// the program is terminated and the objects of the stack aren't destroyed.
// Otherwise the stack is unwound up to the try block as by a panic, whose
// payload is the exception, and the guards of the objects destroy them.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::rc::Rc;

use crate::capture::{Destructible, DestructibleUnsafe};
use crate::constructor::{MoveAssignable, MoveAssignableUnsafe, Swappable, SwappableUnsafe};
use crate::conversion::{Constructor, ConstructorUnsafe};
use crate::fn_ptr::FnPtr;
use crate::initialization::{ZeroInitialization, ZeroInitializationUnsafe};
use crate::rc::Ptr;
use crate::reference::{LvalueRef, LvalueRefUnsafe, RvalueRef, RvalueRefUnsafe};
use crate::reinterpret::ByteRepr;

// How the body of a try block is left.
pub enum Flow<R> {
    Next,
    Return(R),
    Break,
    Continue,
    // To one of the labels that the body has a goto to.
    Goto(u32),
}

// The type of handler that matches any exception.
const ANY: &str = "...";

// The conversions of an object of a type to the types that catch it, which are
// identified by their names, starting with its own.
type Conversions<P> = Box<[Conversion<P>]>;
pub type Conversion<P> = (&'static str, fn(P) -> Box<dyn Any>);

trait ExceptionObject {
    // The mangled name of its type.
    fn type_name(&self) -> Option<&'static str>;

    fn convert(&self, handler: &str) -> Option<Box<dyn Any>>;
}

struct Object<T: Destructible + ByteRepr> {
    object: Ptr<T>,
    conversions: Conversions<Ptr<T>>,
}

impl<T: Destructible + ByteRepr> ExceptionObject for Object<T> {
    fn type_name(&self) -> Option<&'static str> {
        self.conversions.first().map(|(name, _)| *name)
    }

    fn convert(&self, handler: &str) -> Option<Box<dyn Any>> {
        self.conversions
            .iter()
            .find(|(name, _)| *name == handler)
            .map(|(_, convert)| convert(self.object.clone()))
    }
}

impl<T: Destructible + ByteRepr> Drop for Object<T> {
    fn drop(&mut self) {
        T::destroy(LvalueRef::bind(self.object.clone()));
        self.object.delete();
    }
}

struct ObjectUnsafe<T: DestructibleUnsafe> {
    object: *mut T,
    conversions: Conversions<*mut T>,
}

impl<T: DestructibleUnsafe> ExceptionObject for ObjectUnsafe<T> {
    fn type_name(&self) -> Option<&'static str> {
        self.conversions.first().map(|(name, _)| *name)
    }

    fn convert(&self, handler: &str) -> Option<Box<dyn Any>> {
        self.conversions
            .iter()
            .find(|(name, _)| *name == handler)
            .map(|(_, convert)| convert(self.object))
    }
}

impl<T: DestructibleUnsafe> Drop for ObjectUnsafe<T> {
    fn drop(&mut self) {
        unsafe {
            T::destroy(LvalueRefUnsafe::bind(self.object));
            drop(Box::from_raw(self.object));
        }
    }
}

#[derive(Clone)]
struct Exception {
    object: Rc<dyn ExceptionObject>,
    type_name: &'static str,
}

impl Exception {
    fn matches(&self, handler: &str) -> bool {
        handler == ANY || self.object.convert(handler).is_some()
    }
}

struct Payload(Exception);

// SAFETY: a panic is only caught by the thread that it unwinds.
unsafe impl Send for Payload {}

enum Frame {
    Try(&'static [&'static str]),
    NoExcept,
}

thread_local! {
    static FRAMES: RefCell<Vec<Frame>> = const { RefCell::new(Vec::new()) };
    // The exceptions whose handlers are being executed.
    static HANDLED: RefCell<Vec<Exception>> = const { RefCell::new(Vec::new()) };
    // The frames of the handlers of those that aren't caught yet.
    static UNCAUGHT: RefCell<Vec<usize>> = const { RefCell::new(Vec::new()) };
}

crate::thread::runtime_static! {
    static TERMINATE: RefCell<Option<ErrorHandler>> = RefCell::new(None);
    static UNEXPECTED: RefCell<Option<ErrorHandler>> = RefCell::new(None);
}

// A pointer to a function in either model.
pub trait TerminateFunction: Clone + Default + 'static {
    fn execute(&self);

    fn is_null(&self) -> bool;

    // The one that is called if the program doesn't replace it.
    fn default_handler() -> Self;
}

// Says which exception was thrown.
fn default_terminate() {
    // The exception of the current handler, if any.
    match HANDLED.with_borrow(|handled| handled.last().map(|e| e.type_name)) {
        Some(name) => {
            eprintln!("terminate called after throwing an instance of '{name}'")
        }
        None => eprintln!("terminate called without an active exception"),
    }
    std::process::abort()
}

impl TerminateFunction for FnPtr<fn()> {
    fn execute(&self) {
        if !self.is_null() {
            self.call();
        }
    }

    fn is_null(&self) -> bool {
        self.is_null()
    }

    fn default_handler() -> Self {
        thread_local! {
            static DEFAULT: FnPtr<fn()> = FnPtr::new(default_terminate as fn());
        }
        DEFAULT.with(Clone::clone)
    }
}

impl TerminateFunction for Option<unsafe fn()> {
    fn execute(&self) {
        if let Some(function) = self {
            unsafe { function() }
        }
    }

    fn is_null(&self) -> bool {
        self.is_none()
    }

    fn default_handler() -> Self {
        Some(default_terminate as unsafe fn())
    }
}

// The function that std::set_terminate or std::set_unexpected was called with,
// and how to call it.
#[derive(Clone)]
struct ErrorHandler {
    handler: Rc<dyn Any>,
    execute: fn(&dyn Any),
}

impl ErrorHandler {
    fn new<F: TerminateFunction>(handler: F) -> Self {
        ErrorHandler {
            handler: Rc::new(handler),
            execute: |handler| {
                handler
                    .downcast_ref::<F>()
                    .expect("the type of the handler")
                    .execute()
            },
        }
    }

    fn get<F: TerminateFunction>(current: &Option<Self>) -> F {
        current
            .as_ref()
            .and_then(|current| current.handler.downcast_ref::<F>())
            .filter(|handler| !handler.is_null())
            .cloned()
            .unwrap_or_else(F::default_handler)
    }

    fn execute(&self) {
        (self.execute)(&*self.handler);
    }
}

// Returns the handler that this one replaces.
pub fn set_terminate<F: TerminateFunction>(handler: F) -> F {
    let previous = get_terminate();
    TERMINATE.with_borrow_mut(|current| *current = Some(ErrorHandler::new(handler)));
    previous
}

pub fn get_terminate<F: TerminateFunction>() -> F {
    TERMINATE.with_borrow(ErrorHandler::get)
}

// Returns the handler that this one replaces.
pub fn set_unexpected<F: TerminateFunction>(handler: F) -> F {
    let previous = get_unexpected();
    UNEXPECTED.with_borrow_mut(|current| *current = Some(ErrorHandler::new(handler)));
    previous
}

pub fn get_unexpected<F: TerminateFunction>() -> F {
    UNEXPECTED.with_borrow(ErrorHandler::get)
}

// Called for an exception that the specification of a function doesn't list.
pub fn unexpected() -> ! {
    if let Some(current) = UNEXPECTED.with_borrow(Clone::clone) {
        current.execute();
    }
    terminate()
}

pub fn terminate() -> ! {
    if let Some(current) = TERMINATE.take() {
        current.execute();
    }
    default_terminate();
    std::process::abort()
}

fn uncaught() -> usize {
    UNCAUGHT.with_borrow(Vec::len)
}

// The frame whose handler gets the exception, if any.
fn find_handler(exception: &Exception) -> Option<usize> {
    FRAMES.with_borrow(|frames| {
        for (i, frame) in frames.iter().enumerate().rev() {
            match frame {
                Frame::Try(handlers) => {
                    if handlers.iter().any(|handler| exception.matches(handler)) {
                        return Some(i);
                    }
                }
                Frame::NoExcept => return None,
            }
        }
        None
    })
}

fn raise(exception: Exception) -> ! {
    // One that leaves a destructor that another exception calls isn't caught.
    let handler = find_handler(&exception)
        .filter(|handler| UNCAUGHT.with_borrow(|uncaught| uncaught.last() < Some(handler)));
    let Some(handler) = handler else {
        HANDLED.with_borrow_mut(|handled| handled.push(exception));
        terminate();
    };
    UNCAUGHT.with_borrow_mut(|uncaught| uncaught.push(handler));
    resume_unwind(Box::new(Payload(exception)))
}

// Throws the object, which is deleted after its last handler.
pub fn throw<T: Destructible + ByteRepr, const N: usize>(
    object: Ptr<T>,
    type_name: &'static str,
    conversions: [Conversion<Ptr<T>>; N],
) -> ! {
    raise(Exception {
        object: Rc::new(Object {
            object,
            conversions: Box::new(conversions),
        }),
        type_name,
    })
}

/// # Safety
/// The object was allocated by a Box.
pub unsafe fn throw_unsafe<T: DestructibleUnsafe + 'static, const N: usize>(
    object: *mut T,
    type_name: &'static str,
    conversions: [Conversion<*mut T>; N],
) -> ! {
    raise(Exception {
        object: Rc::new(ObjectUnsafe {
            object,
            conversions: Box::new(conversions),
        }),
        type_name,
    })
}

// Throws the exception of the current handler again.
pub fn rethrow() -> ! {
    rethrow_exception(current_exception())
}

// std::exception_ptr.
#[derive(Clone, Default)]
pub struct ExceptionPtr(Option<Exception>);

impl ExceptionPtr {
    pub fn is_null(&self) -> bool {
        self.0.is_none()
    }
}

impl PartialEq for ExceptionPtr {
    fn eq(&self, other: &Self) -> bool {
        match (&self.0, &other.0) {
            (Some(a), Some(b)) => Rc::ptr_eq(&a.object, &b.object),
            (a, b) => a.is_none() && b.is_none(),
        }
    }
}

impl ByteRepr for ExceptionPtr {
    const IS_OBJECT: bool = true;

    fn zero_object(_size: usize) -> Self {
        ZeroInitialization::zero_init()
    }
}

impl ZeroInitialization for ExceptionPtr {
    fn zero_init() -> Self {
        Self::default()
    }
}

impl ZeroInitializationUnsafe for ExceptionPtr {
    unsafe fn zero_init() -> Self {
        Self::default()
    }
}

crate::constructor::impl_copy_construct_by_clone!(<> ExceptionPtr);
crate::constructor::impl_copy_by_clone!(<> ExceptionPtr);
crate::constructor::impl_trivially_copyable_by_clone!(<> ExceptionPtr);

// A pointer that is moved from is null.
impl Constructor<(RvalueRef<Self>,)> for ExceptionPtr {
    fn construct(this: Ptr<Self>, (src,): (RvalueRef<Self>,)) {
        this.write(src.as_pointer().with_mut(std::mem::take));
    }
}

impl ConstructorUnsafe<(RvalueRefUnsafe<Self>,)> for ExceptionPtr {
    unsafe fn construct(this: *mut Self, (src,): (RvalueRefUnsafe<Self>,)) {
        unsafe { std::ptr::write(this, std::mem::take(&mut *src.as_ptr())) }
    }
}

impl MoveAssignable for ExceptionPtr {
    fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        let value = src.as_pointer().with_mut(std::mem::take);
        this.as_pointer().write(value);
        this
    }
}

impl MoveAssignableUnsafe for ExceptionPtr {
    unsafe fn move_assign(
        this: LvalueRefUnsafe<Self>,
        src: RvalueRefUnsafe<Self>,
    ) -> LvalueRefUnsafe<Self> {
        unsafe {
            let value = std::mem::take(&mut *src.as_ptr());
            *this.as_ptr() = value;
        }
        this
    }
}

impl Swappable for ExceptionPtr {
    fn swap(this: LvalueRef<Self>, other: LvalueRef<Self>) {
        this.as_pointer()
            .swap_with(&other.as_pointer(), |p| p.with(Self::clone));
    }
}

impl SwappableUnsafe for ExceptionPtr {
    unsafe fn swap(this: LvalueRefUnsafe<Self>, other: LvalueRefUnsafe<Self>) {
        unsafe { std::ptr::swap(this.as_ptr(), other.as_ptr()) }
    }
}

pub fn current_exception() -> ExceptionPtr {
    ExceptionPtr(HANDLED.with_borrow(|handled| handled.last().cloned()))
}

// The mangled name of the type of the exception that is handled.
pub fn current_exception_type() -> Option<&'static str> {
    HANDLED.with_borrow(|handled| handled.last()?.object.type_name())
}

pub fn rethrow_exception(exception: ExceptionPtr) -> ! {
    let Some(exception) = exception.0 else {
        terminate();
    };
    raise(exception)
}

pub fn uncaught_exceptions() -> i32 {
    uncaught() as i32
}

struct FrameGuard(usize);

impl FrameGuard {
    fn new(frame: Frame) -> Self {
        FRAMES.with_borrow_mut(|frames| {
            frames.push(frame);
            FrameGuard(frames.len() - 1)
        })
    }
}

impl Drop for FrameGuard {
    fn drop(&mut self) {
        FRAMES.with_borrow_mut(|frames| frames.truncate(self.0));
    }
}

// Exceptions don't leave the scope of a variable of this type.
pub struct NoExcept(#[allow(dead_code)] FrameGuard, bool);

impl NoExcept {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        NoExcept(FrameGuard::new(Frame::NoExcept), false)
    }

    // While a handler copies the object of an exception, it isn't caught yet.
    pub fn copying() -> Self {
        let guard = FrameGuard::new(Frame::NoExcept);
        UNCAUGHT.with_borrow_mut(|uncaught| uncaught.push(guard.0));
        NoExcept(guard, true)
    }
}

impl Drop for NoExcept {
    fn drop(&mut self) {
        if self.1 {
            UNCAUGHT.with_borrow_mut(Vec::pop);
        }
    }
}

// An exception that a try block caught, for as long as its handler runs.
pub struct Caught(Exception);

impl Caught {
    // The object of the exception as one of the type of a handler.
    pub fn get<P: 'static>(&self, handler: &str) -> Option<P> {
        self.0
            .object
            .convert(handler)
            .map(|object| *object.downcast::<P>().expect("the type of the handler"))
    }
}

impl Drop for Caught {
    fn drop(&mut self) {
        let handled = HANDLED.with_borrow_mut(|handled| handled.pop());
        drop(handled);
    }
}

// Executes the body of a try block, whose handlers are of the types given.
pub fn catch<R>(
    handlers: &'static [&'static str],
    body: impl FnOnce() -> Flow<R>,
) -> Result<Flow<R>, Caught> {
    poll_try(handlers, body)
}

// Executes the body of a try block, or polls that of one of a coroutine.
pub(crate) fn poll_try<T>(
    handlers: &'static [&'static str],
    poll: impl FnOnce() -> T,
) -> Result<T, Caught> {
    let result = {
        let _frame = FrameGuard::new(Frame::Try(handlers));
        catch_unwind(AssertUnwindSafe(poll))
    };
    result.map_err(|payload| begin_handler(handlers, payload))
}

// Catches what a coroutine throws later. It has a handler for every exception.
pub(crate) fn catch_payload<T>(body: impl FnOnce() -> T) -> Result<T, Box<dyn Any + Send>> {
    let _frame = FrameGuard::new(Frame::Try(&["..."]));
    catch_unwind(AssertUnwindSafe(body))
}

fn begin_handler(handlers: &'static [&'static str], payload: Box<dyn Any + Send>) -> Caught {
    // Other panics aren't exceptions, but report undefined behavior.
    let Payload(exception) = *payload
        .downcast::<Payload>()
        .unwrap_or_else(|payload| resume_unwind(payload));
    if !handlers.iter().any(|handler| exception.matches(handler)) {
        resume_unwind(Box::new(Payload(exception)));
    }
    UNCAUGHT.with_borrow_mut(Vec::pop);
    HANDLED.with_borrow_mut(|handled| handled.push(exception.clone()));
    Caught(exception)
}

// Destroys an object if its scope is left by an exception, like the members of
// one whose constructor throws.
pub struct UnwindGuard<F: FnMut()> {
    destroy: F,
    uncaught: usize,
}

impl<F: FnMut()> UnwindGuard<F> {
    pub fn new(destroy: F) -> Self {
        UnwindGuard {
            destroy,
            uncaught: uncaught(),
        }
    }
}

impl<F: FnMut()> Drop for UnwindGuard<F> {
    fn drop(&mut self) {
        if uncaught() > self.uncaught {
            (self.destroy)();
        }
    }
}

// Destroys the object that a function constructs in the storage of its result,
// if its scope ends otherwise than by returning it.
pub struct ReturnGuard<F: FnMut()> {
    destroy: F,
    returned: Cell<bool>,
}

impl<F: FnMut()> ReturnGuard<F> {
    pub fn new(destroy: F) -> Self {
        ReturnGuard {
            destroy,
            returned: Cell::new(false),
        }
    }

    pub fn release(&self) {
        self.returned.set(true);
    }
}

impl<F: FnMut()> Drop for ReturnGuard<F> {
    fn drop(&mut self) {
        if !self.returned.get() {
            (self.destroy)();
        }
    }
}

// Destroys the elements of an array that are constructed, from the last to the
// first, if the construction of another one throws.
pub struct ElementsGuard<F: FnMut(usize)> {
    destroy: F,
    constructed: usize,
    uncaught: usize,
}

impl<F: FnMut(usize)> ElementsGuard<F> {
    pub fn new(destroy: F) -> Self {
        ElementsGuard {
            destroy,
            constructed: 0,
            uncaught: uncaught(),
        }
    }

    pub fn constructed(&mut self) {
        self.constructed += 1;
    }
}

impl<F: FnMut(usize)> Drop for ElementsGuard<F> {
    fn drop(&mut self) {
        if uncaught() > self.uncaught {
            for index in (0..self.constructed).rev() {
                (self.destroy)(index);
            }
        }
    }
}

// Destroys a member at the end of the destructor of its class, which may throw.
pub struct ScopeGuard<F: FnMut()>(F);

impl<F: FnMut()> ScopeGuard<F> {
    pub fn new(destroy: F) -> Self {
        ScopeGuard(destroy)
    }
}

impl<F: FnMut()> Drop for ScopeGuard<F> {
    fn drop(&mut self) {
        (self.0)();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn throw_int(value: i32) -> ! {
        throw(Ptr::alloc(value), "int", [("i", |p| Box::new(p))])
    }

    fn caught_int(body: impl FnOnce() -> Flow<()>) -> Option<i32> {
        match catch(&["i"], body) {
            Ok(_) => None,
            Err(caught) => caught.get::<Ptr<i32>>("i").map(|p| p.read()),
        }
    }

    #[test]
    fn catches_by_type() {
        assert_eq!(caught_int(|| throw_int(3)), Some(3));
        assert_eq!(caught_int(|| Flow::Next), None);
        assert_eq!(uncaught_exceptions(), 0);
    }

    #[test]
    fn skips_other_handlers() {
        let caught = caught_int(|| {
            let _ = catch::<()>(&["d"], || throw_int(4));
            unreachable!()
        });
        assert_eq!(caught, Some(4));
    }

    #[test]
    fn rethrows() {
        let caught = caught_int(|| match catch::<()>(&["..."], || throw_int(5)) {
            Ok(_) => unreachable!(),
            Err(_caught) => rethrow(),
        });
        assert_eq!(caught, Some(5));
        assert!(HANDLED.with_borrow(Vec::is_empty));
        assert!(FRAMES.with_borrow(Vec::is_empty));
    }

    #[test]
    #[should_panic(expected = "ub")]
    fn does_not_catch_undefined_behavior() {
        let _ = catch::<()>(&["..."], || panic!("ub"));
    }

    #[test]
    fn elements_are_destroyed_from_the_last() {
        let destroyed = std::cell::RefCell::new(Vec::new());
        let thrown = caught_int(|| {
            let mut elements = ElementsGuard::new(|i| destroyed.borrow_mut().push(i));
            elements.constructed();
            elements.constructed();
            throw_int(3)
        });
        assert_eq!(thrown, Some(3));
        assert_eq!(*destroyed.borrow(), [1, 0]);
    }

    #[test]
    fn guards_only_destroy_when_unwinding() {
        let destroyed = Cell::new(0);
        caught_int(|| {
            let _guard = UnwindGuard::new(|| destroyed.set(destroyed.get() + 1));
            Flow::Next
        });
        assert_eq!(destroyed.get(), 0);
        caught_int(|| {
            let _guard = UnwindGuard::new(|| destroyed.set(destroyed.get() + 1));
            throw_int(1)
        });
        assert_eq!(destroyed.get(), 1);
    }
}
