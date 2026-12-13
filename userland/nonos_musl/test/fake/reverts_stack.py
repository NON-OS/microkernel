"""The main stack fixes of reverts.py: pthread_getattr_np answers the main
thread from the place the kernel maps its stack at, as the exact text each
changed."""

GETATTR = "src/thread/pthread_getattr_np.c"
HEADER = "src/nonos/main_stack.h"
FIXED = ("\t\ta->_a_stackaddr = NONOS_MAIN_STACK_TOP;\n"
         "\t\ta->_a_stacksize = NONOS_MAIN_STACK_SIZE;\n")
# musl 1.2.6 src/thread/pthread_getattr_np.c: one page above the auxiliary
# vector, grown while mremap says ENOMEM.
PROBE = ("\t\tchar *p = (void *)libc.auxv;\n"
         "\t\tsize_t l = PAGE_SIZE;\n"
         "\t\tp += -(uintptr_t)p & PAGE_SIZE-1;\n"
         "\t\ta->_a_stackaddr = (uintptr_t)p;\n"
         "\t\twhile (mremap(p-l-PAGE_SIZE, PAGE_SIZE, 2*PAGE_SIZE, 0)==MAP_FAILED && errno==ENOMEM)\n"
         "\t\t\tl += PAGE_SIZE;\n"
         "\t\ta->_a_stacksize = l;\n")

# name: (test, binary, [(file, fixed text, text before the fix)])
STACK = {
    "main-stack-probe": ("main_stack_bounds", "tests", [(GETATTR, FIXED, PROBE)]),
    # The end of the lower half, where Linux puts a stack, not where NONOS does.
    "main-stack-top": ("main_stack_bounds", "tests", [(HEADER, "((1UL << 47) - (1UL << 16))", "(1UL << 47)")]),
    # The layout given to every thread, not only to the main thread.
    "main-stack-every-thread": ("thread_stack_kept", "tests", [(GETATTR, "\tif (t->stack) {\n", "\tif (0) {\n")]),
}
