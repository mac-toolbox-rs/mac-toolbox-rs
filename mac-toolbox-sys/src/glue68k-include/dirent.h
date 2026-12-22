/* What the SDK's macos.h needs from the C library's <dirent.h>, for
   glue68k.c and the SDK's otnative.c (see build.rs). */
#ifndef MTB_GLUE68K_DIRENT_H
#define MTB_GLUE68K_DIRENT_H
typedef struct __dirstream DIR;
#endif
