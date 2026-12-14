/* 68k only: what the clang-retro Mac SDK's C sources need around them when
 * build.rs compiles them into this crate's glue library without the SDK's C
 * library (aslm.c and otnative.c from runtime/libc, unchanged).
 *
 * 1. atexit. aslm.c registers CleanupLibraryManager, which must run before
 *    the program ends. __mtb_run_atexit runs what was registered; the
 *    crate's run_exit_functions calls it, and the framework calls that
 *    before ExitToShell.
 *
 * 2. The second form of each Open Transport call. In the SDK a call goes to
 *    Apple's 68k Open Transport libraries when they are installed, and
 *    otherwise to an imitation of Open Transport on MacTCP that is built on
 *    the SDK's sockets (ot68k.c), which need its C library. This crate has
 *    only the first form: here the second fails with kOTNotFoundErr, as when
 *    Open Transport is not installed. A program for a Mac with MacTCP alone
 *    uses the MacTCP calls themselves (mac_toolbox_core::net::mactcp).
 */
#include <stdlib.h>
#include "ot68k-names.h"

enum { MAX_EXIT = 8 };
static void (*exit_functions[MAX_EXIT])(void);
static int exit_count;

int atexit(void (*function)(void)) {
  if (exit_count == MAX_EXIT)
    return -1;
  exit_functions[exit_count++] = function;
  return 0;
}

void __mtb_run_atexit(void) {
  while (exit_count > 0)
    exit_functions[--exit_count]();
}

/* Each gives kOTNotFoundErr (-3201) as an integer result and NULL as a
   pointer result (D0 and A0), and writes nothing. InitOpenTransport is the
   first of them a program meets, so it goes no further. */
#define STUB(name)                                                             \
  __asm__(".section .text.__otsock_" #name ",\"ax\",@progbits\n"               \
          "\t.globl __otsock_" #name "\n\t.p2align 1\n__otsock_" #name ":\n"   \
          "\tmove.l #-3201, %d0\n\tsuba.l %a0, %a0\n\trts\n\t.text\n");
OT68K_CALLS(STUB)
