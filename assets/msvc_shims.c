/* WebView2LoaderStatic.lib is made for Microsoft's C++ runtime. These are the few pieces of it the loader uses, on top
 * of the C runtime this program is linked with, so that no WebView2Loader.dll has to lie next to the .exe. */
#include <stdint.h>
#include <stdlib.h>
#include <windows.h>

void *op_new_nothrow(size_t n, const void *t) __asm__("??2@YAPEAX_KAEBUnothrow_t@std@@@Z");
void *op_new_nothrow(size_t n, const void *t) { (void)t; return malloc(n ? n : 1); }
void *op_new_array(size_t n) __asm__("??_U@YAPEAX_K@Z");
void *op_new_array(size_t n) { void *p = malloc(n ? n : 1); if (!p) abort(); return p; }
void op_delete(void *p, size_t n) __asm__("??3@YAXPEAX_K@Z");
void op_delete(void *p, size_t n) { (void)n; free(p); }
void op_delete_array(void *p) __asm__("??_V@YAXPEAX@Z");
void op_delete_array(void *p) { free(p); }
const char std_nothrow __asm__("?nothrow@std@@3Unothrow_t@1@B") = 0;

/* one-time initialisation of function statics, as in the runtime's thread_safe_statics.cpp */
static SRWLOCK lock = SRWLOCK_INIT;
static CONDITION_VARIABLE changed = CONDITION_VARIABLE_INIT;
static int epoch = INT32_MIN;
__declspec(thread) int _Init_thread_epoch = INT32_MIN;

void _Init_thread_header(int *once) {
    AcquireSRWLockExclusive(&lock);
    while (*once == -1) SleepConditionVariableSRW(&changed, &lock, INFINITE, 0);
    if (*once == 0) *once = -1; else _Init_thread_epoch = epoch;
    ReleaseSRWLockExclusive(&lock);
}
void _Init_thread_footer(int *once) {
    AcquireSRWLockExclusive(&lock);
    *once = ++epoch;
    _Init_thread_epoch = epoch;
    ReleaseSRWLockExclusive(&lock);
    WakeAllConditionVariable(&changed);
}

/* the guard value on the stack, new in every run. The check runs just before a function returns, so it must leave its
 * results alone: hence the assembly. */
uintptr_t __security_cookie = 0x00002B992DDFA232ULL;
__attribute__((constructor)) static void new_cookie(void) {
    LARGE_INTEGER t;
    FILETIME f;
    QueryPerformanceCounter(&t);
    GetSystemTimeAsFileTime(&f);
    uint64_t x = (uint64_t)t.QuadPart ^ ((uint64_t)f.dwLowDateTime << 24) ^ ((uint64_t)GetCurrentProcessId() << 11) ^ (uintptr_t)&t;
    x = (x ^ (x >> 31)) * 0x9E3779B97F4A7C15ULL;
    __security_cookie = (x ^ (x >> 29)) & 0x0000FFFFFFFFFFFFULL;
}
__asm__(".globl __security_check_cookie\n"
        "__security_check_cookie:\n"
        "  cmpq __security_cookie(%rip), %rcx\n"
        "  jne 1f\n"
        "  ret\n"
        "1: movl $2, %ecx\n" /* FAST_FAIL_STACK_COOKIE_CHECK_FAILURE */
        "  int $0x29\n");
