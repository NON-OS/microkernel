"""The stack fixes of reverts.py: pthread_getattr_np answers the main
thread from the place the kernel maps its stack at, and a detached thread
touches no stack after it unmaps its own, as the exact text each changed."""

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

UNMAPSELF = "src/thread/x86_64/__unmapself.s"
# The wake count found after the unmap, by a call that pushed onto the stack.
UNMAP_LATE = ("\tcall __nonos_map_forget\n\tcall __nonos_thread_ended\n\tadd $8,%rsp\n\tpop %rsi\n\tpop %rdi\n"
              "\tmov $0x504d554d,%eax            /* MUMP (base, size) */\n"
              "\tsyscall\n\txor %edi,%edi\n\tjmp __nonos_exit_thread\n")
UNMAP_FIXED = ("\tcall __nonos_map_forget\n\tcall __nonos_thread_ended\n\tmov __nonos_clear_tid(%rip),%rdi\n\ttest %rdi,%rdi\n"
               "\tjz 1f\n\tcall __nonos_wake_slot\n"
               "\tmov %rax,%r13                   /* kept by the calls below */\n"
               "1:\tadd $8,%rsp\n\tpop %rsi\n\tpop %rdi\n"
               "\tmov $0x504d554d,%eax            /* MUMP (base, size) */\n"
               "\tsyscall\n\txor %r12d,%r12d\n\tjmp __nonos_exit_counted\n")

# name: (test, binary, [(file, fixed text, text before the fix)])
STACK = {
    "main-stack-probe": ("main_stack_bounds", "tests", [(GETATTR, FIXED, PROBE)]),
    # The end of the lower half, where Linux puts a stack, not where NONOS does.
    "main-stack-top": ("main_stack_bounds", "tests", [(HEADER, "((1UL << 47) - (1UL << 16))", "(1UL << 47)")]),
    # The layout given to every thread, not only to the main thread.
    "main-stack-every-thread": ("thread_stack_kept", "tests", [(GETATTR, "\tif (t->stack) {\n", "\tif (0) {\n")]),
    "exit-stack-unmapped": ("exit_stack_unmapped", "exit_tests", [(UNMAPSELF, UNMAP_FIXED, UNMAP_LATE)]),
}
