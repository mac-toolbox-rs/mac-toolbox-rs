/*
 * Minimal C Handle test - exactly matches handle_compare.rs
 */

typedef long Size;
typedef char *Ptr;
typedef Ptr *Handle;

extern Handle NewHandle(Size byteCount);
extern void DisposeHandle(Handle h);
extern void HLock(Handle h);
extern void HUnlock(Handle h);
extern void HLockHi(Handle h);
extern void SysBeep(short duration);
extern void Delay(unsigned long numTicks, unsigned long *finalTicks);
extern void ExitToShell(void);

__attribute__((noinline))
void test_single_handle(void) {
    Handle h;
    unsigned long *data;
    unsigned long ticks;

    h = NewHandle(sizeof(unsigned long));
    if (h == 0) return;

    /* Lock, write initial value 42, unlock */
    HLock(h);
    data = (unsigned long *)*h;
    *data = 42;
    HUnlock(h);

    /* Lock and check value */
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

    DisposeHandle(h);
}

void __start(void) {
    unsigned long ticks;

    test_single_handle();

    SysBeep(30);
    Delay(60, &ticks);

    ExitToShell();
}
