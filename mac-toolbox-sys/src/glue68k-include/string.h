/* What the clang-retro Mac SDK's C sources ask of <string.h> when build.rs
   compiles them without a C library. Rust's compiler_builtins has the code. */
#ifndef MTB_STRING_H
#define MTB_STRING_H
#include <stddef.h>
void *memcpy(void *to, const void *from, size_t n);
void *memmove(void *to, const void *from, size_t n);
void *memset(void *to, int value, size_t n);
int memcmp(const void *a, const void *b, size_t n);
size_t strlen(const char *s);
#endif
