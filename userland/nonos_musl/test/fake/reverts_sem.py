"""The named semaphore fixes of reverts.py: a semaphore sem_open keeps
within the process (src/thread/sem_open.c), a name made elsewhere
refused, and a name sem_unlink takes out, as the exact text each changed."""

OPEN = "src/thread/sem_open.c"
UNLINK = "src/thread/sem_unlink.c"

# name: (test, binary, [(file, fixed text, text before the fix)])
SEM_REVERTS = {
    "sem-excl": ("sem_named_open", "sys_tests", [
        (OPEN, "\telse if ((flags & (O_CREAT | O_EXCL)) == (O_CREAT | O_EXCL)) slot = -EEXIST;\n", ""),
    ]),
    "sem-same": ("sem_named_open", "sys_tests", [
        (OPEN, "!strcmp(__sem_named[i]->name, name)) return i;", "0) return i;"),
    ]),
    "sem-value-kept": ("sem_named_kept", "sys_tests", [
        (OPEN, "\tif (s->opens || s->name[0]) return;\n", "\tif (s->opens) return;\n"),
    ]),
    "sem-open-kept": ("sem_named_kept", "sys_tests", [
        (OPEN, "\tif (s->opens || s->name[0]) return;\n", "\tif (s->name[0]) return;\n"),
    ]),
    "sem-name-free": ("sem_named_kept", "sys_tests", [
        (UNLINK, "\t\t__sem_named[slot]->name[0] = 0;\n", ""),
    ]),
    "sem-other-create": ("sem_named_other", "sys_tests", [
        (OPEN, "errno == EEXIST && !(flags & O_EXCL) ? EACCES : errno;", "errno;"),
    ]),
    "sem-other-open": ("sem_named_other", "sys_tests", [
        (OPEN, "\t\tclose(fd);\n\t\treturn -EACCES;\n", "\t\tclose(fd);\n\t\treturn -ENOENT;\n"),
    ]),
    "sem-close-once": ("sem_named_open", "sys_tests", [
        (OPEN, "\tif (slot < SEM_NSEMS_MAX && __sem_named[slot]->opens) {\n",
               "\tif (slot < SEM_NSEMS_MAX) {\n"),
    ]),
    "sem-value-max": ("sem_named_refused", "sys_tests", [
        (OPEN, "\t\tif (value > SEM_VALUE_MAX) {\n", "\t\tif (0) {\n"),
    ]),
}
