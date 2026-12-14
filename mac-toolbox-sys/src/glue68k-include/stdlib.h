/* What the clang-retro Mac SDK's C sources ask of <stdlib.h> when build.rs
   compiles them without a C library. atexit is in glue68k_support.c. */
#ifndef MTB_STDLIB_H
#define MTB_STDLIB_H
#include <stddef.h>
int atexit(void (*function)(void));
#endif
