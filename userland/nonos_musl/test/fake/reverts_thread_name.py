"""The thread name fixes of reverts.py: prctl routed to thread_name.c
(sys.c), the name each thread keeps in its struct pthread, and another
thread named there, as the exact text each changed."""

SYS = "src/nonos/sys.c"
NAME = "src/nonos/thread_name.c"
KEPT = ("thread_name_kept", "sys_tests")

# name: (test, binary, [(file, fixed text, text before the fix)])
THREAD_NAME = {
    "name-dispatch": (*KEPT, [
        (SYS, "\tcase SYS_prctl:       return __nonos_prctl(a, b);\n",
              "\tcase SYS_prctl:       return -EINVAL;\n"),
    ]),
    "name-per-thread": (*KEPT, [
        (NAME, "hidden long __nonos_prctl(int option, unsigned long arg)\n",
               "static struct pthread one;\nhidden long __nonos_prctl(int option, unsigned long arg)\n"),
        (NAME, "\t\t__nonos_name_set(__pthread_self(), (const char *)arg);\n",
               "\t\t__nonos_name_set(&one, (const char *)arg);\n"),
        (NAME, "\t\t__nonos_name_get(__pthread_self(), (char *)arg);\n",
               "\t\t__nonos_name_get(&one, (char *)arg);\n"),
    ]),
    "name-set": (*KEPT, [(NAME, "\tstrncpy(t->name, from, sizeof t->name - 1);\n", "")]),
    "name-named": (*KEPT, [(NAME, "\tt->named = 1;\n", "")]),
    "name-cut": (*KEPT, [(NAME, "\tto[sizeof t->name - 1] = 0;\n", "")]),
    "name-program": (*KEPT, [
        (NAME, "t->named ? t->name : program_invocation_short_name;", "t->name;"),
    ]),
    "name-other": (*KEPT, [
        (NAME, "hidden void __nonos_name_set(struct pthread *t, const char *from)\n{\n",
               "hidden void __nonos_name_set(struct pthread *other, const char *from)\n{\n"
               "\tstruct pthread *t = __pthread_self();\n\t(void)other;\n"),
    ]),
}
