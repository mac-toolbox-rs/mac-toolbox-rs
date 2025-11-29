/*
 * handle_c_compare.c - C equivalent of handle_test.rs for zero-cost comparison
 *
 * This program does the same Handle operations as handle_test.rs
 * to verify the Rust version generates equivalent code.
 *
 * Build with:
 *   ../llvm-project/build/bin/clang --target=powerpc-apple-macos9 \
 *       -ffreestanding -nostdlib -O2 -c handle_c_compare.c -o handle_c_compare.o
 */

/* Mac OS types */
typedef long Size;
typedef char *Ptr;
typedef Ptr *Handle;
typedef short OSErr;

/* Mac OS Memory Manager functions */
extern Handle NewHandle(Size byteCount);
extern void DisposeHandle(Handle h);
extern void HLock(Handle h);
extern void HUnlock(Handle h);
extern void HLockHi(Handle h);
extern Size GetHandleSize(Handle h);
extern void SetHandleSize(Handle h, Size newSize);
extern OSErr MemError(void);

/* Mac OS Toolbox functions */
extern void SysBeep(short duration);
extern void Delay(unsigned long numTicks, unsigned long *finalTicks);
extern void ExitToShell(void);

/* Simple Handle test - single value */
void test_single_handle(void) {
    Handle h;
    unsigned long *data;
    unsigned long ticks;

    /* Allocate handle for a u32 */
    h = NewHandle(sizeof(unsigned long));
    if (h == 0) return;

    /* Lock, write value, unlock */
    HLock(h);
    data = (unsigned long *)*h;
    *data = 42;
    HUnlock(h);

    /* Lock and read */
    HLock(h);
    data = (unsigned long *)*h;
    if (*data == 42) {
        SysBeep(5);
        Delay(15, &ticks);
    }
    HUnlock(h);

    /* Lock and modify */
    HLock(h);
    data = (unsigned long *)*h;
    *data = 100;
    HUnlock(h);

    /* Lock high and verify */
    HLockHi(h);
    data = (unsigned long *)*h;
    if (*data == 100) {
        SysBeep(5);
        Delay(15, &ticks);
    }
    HUnlock(h);

    /* Dispose */
    DisposeHandle(h);
}

/* Simple Handle vector test */
void test_handle_vec(void) {
    Handle h;
    long *data;
    unsigned long ticks;
    int len = 0;
    int cap = 4;
    long sum;
    long val;
    int i;

    /* Allocate handle for array */
    h = NewHandle(cap * sizeof(long));
    if (h == 0) return;

    /* Push 3 values */
    HLock(h);
    data = (long *)*h;
    data[0] = 1; len++;
    data[1] = 2; len++;
    data[2] = 3; len++;
    HUnlock(h);

    /* Lock and sum */
    HLock(h);
    data = (long *)*h;
    sum = 0;
    for (i = 0; i < len; i++) {
        sum += data[i];
    }
    HUnlock(h);

    if (sum == 6) {
        SysBeep(5);
        Delay(15, &ticks);
    }

    /* Pop */
    len--;
    HLock(h);
    data = (long *)*h;
    val = data[len];
    HUnlock(h);

    if (val == 3) {
        SysBeep(5);
        Delay(15, &ticks);
    }

    DisposeHandle(h);
}

/* Entry point */
void __start(void) {
    unsigned long ticks;

    test_single_handle();
    test_handle_vec();

    /* Final beep */
    SysBeep(30);
    Delay(60, &ticks);

    ExitToShell();
}
