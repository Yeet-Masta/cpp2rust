# I/O and Formatting

The `io`, `format`, and `fd` modules support the stdio stream functions,
`printf`-style formatting, and descriptor-based I/O.

## C Streams

A C `FILE` is more than a file handle: it carries sticky end-of-file and error
flags that `feof` and `ferror` report long after the read that set them.
`std::fs::File` keeps no such state, so the refcount model translates `FILE *`
as a `Ptr<CFile>`, a [libc shim](./libc-shims.md) that holds the file descriptor
together with these two flags. The standard streams are static `CFile` values
over descriptors 0, 1, and 2, returned by `c_stdin`, `c_stdout`, and `c_stderr`.

The streams have the buffers of C: `stderr` has none, one to a terminal is
written at the end of a line, and others when 4096 bytes are there, or as
`setvbuf` says. What was read and not used is in `unread`, where `ungetc` puts
characters too. The output is in `OUTPUTS`, by descriptor, instead of in the
`CFile`, so that an exit handler can write it when the program ends, as C does
with the streams that are still open. `_exit`, `abort` and a signal lose it, and
a child process has a copy. A read, `fseek` and `fclose` write it first, and a
write first moves the file back to where the program has read to.

A stream without a descriptor of its own has a `Memory`: the buffer of
`fmemopen`, the one that `open_memstream` allocates, or the functions of
`fopencookie`. The program has to close or flush a stream of the last kind, as
the functions aren't called when it ends.

In the unsafe model streams stay raw: `c_stdin_unsafe`, `c_stdout_unsafe`, and
`c_stderr_unsafe`, which `unsafe_model` exports as `c_stdin`, `c_stdout`, and
`c_stderr`, return the process's `*mut libc::FILE` handles, whose symbol names
differ per platform (`stdin` on Linux, `__stdinp` on macOS).

`fread` and `fwrite` exist in both models as named functions, because translated
programs take their address:

```rust
pub fn c_fread(
    a0: AnyPtr,
    a1: usize,
    a2: usize,
    a3: Ptr<CFile>,
) -> usize;
pub unsafe fn c_fread_unsafe(
    a0: *mut c_void,
    a1: usize,
    a2: usize,
    a3: *mut libc::FILE,
) -> usize;
```

The refcount variant reinterprets the destination as a byte array and reads
through the `CFile`; the unsafe variant forwards to `libc::fread`.

## C++ Streams

In the refcount model `cin`, `cout`, and `cerr` are translated as
`Ptr<std::fs::File>` values over duplicates of the standard descriptors,
returned by the `cin`, `cout`, and `cerr` functions. `Ptr<T>` implements
`write_fmt` and `write_all` whenever `T: Write`, forwarding to the pointee
through `with_mut`, so `cout << x` becomes `write!(cout(), "{}", x)`, while
characters and strings, which are bytes, are written with
`cout().write_all(..)`. In the unsafe model `cin_unsafe`, `cout_unsafe`, and
`cerr_unsafe` return raw pointers to static `std::fs::File` values. C++ streams
do not map fully onto `std::fs::File`, so this translation may change in the
future.

## Formatting

C strings and formats are bytes, which need not be UTF-8, so the `printf` family
is not translated into `print!` and `println!`, which write a `str`. In the
refcount model, it is formatted by `format_c`, and `printf` and `fprintf` write
the result to the `CFile`, as `fputs` does; the unsafe model calls libc
directly. A call to `printf` or `fprintf` with a literal format becomes the
`printf!` or `fprintf!` macro, which reads like `print!`:

```rust
printf!(b"%d: %s\n", i, name);
fprintf!(libcc2rs::c_stderr(), b"error %d\n", code);
```

Other calls, and the other functions of the family, go through their rules.

`format_c` evaluates a C format string against a slice of
[variadic arguments](./va-args.md) and returns the formatted bytes:

```rust
pub fn format_c(fmt: &[u8], va: &[VaArg]) -> Vec<u8>;
```

`%s` and `%c` are formatted by `format_c` itself, which copies the bytes and
counts widths and precisions in bytes, as C does. The numeric conversions are
rendered by the `sprintf` crate, one conversion at a time. A malformed format
string or an argument of the wrong kind is a panic. Three things are not
supported yet:

1. `%p` renders through the pointer's [integer cast](./rc.md#integer-casts),
   which currently panics.
2. `%n` is not handled.
3. A `*` width or precision (`%*d`, `%.*s`) is a panic.

## File descriptors

Rust tracks descriptor ownership in the type system: an `OwnedFd` closes the
descriptor when dropped, and a `BorrowedFd` grants temporary access to one. C
has no such distinction: a descriptor is a plain `int`, mixed freely with
integer arithmetic, so the translator cannot tell which `int` values are
descriptors. The refcount model therefore leaves descriptors as integers in the
translated program. They are the numbers that the process has, so the functions
of C can use them as well, and a child process inherits them.

`FdRegistry`, in `libcc2rs/src/fd.rs`, converts between the two:

- `register` hands the raw number of an `OwnedFd` to the program, which closes
  it from then on;
- `with_fd` lends a number out as a `BorrowedFd` for the duration of a call;
- `close` closes it.

In the `fstat` rule, the descriptor argument goes through `with_fd`:

```rust
fn f2(a0: i32, a1: Ptr<Stat>) -> i32 {
    match FdRegistry::with_fd(a0, |fd: BorrowedFd<'_>| {
        nix::sys::stat::fstat(fd)
    }) {
        // ...
    }
}
```

POSIX defines what happens if a descriptor isn't open: the function fails with
`EBADF`. So it does here, for a second `close` too.

A function that may block, like `read`, `poll`, or `accept`, is called with
`without_foreign_turn`, `read_blocking`, or `write_blocking`, during which the
[other threads](./threads.md) of the program run. It uses no object of the
program meanwhile, but a buffer of the runtime.
