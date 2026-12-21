/*
 * The exit check of sys.c for the tests binary, which links sig.c and
 * itimer.c without sys.c: none of its tests ends the process while a
 * thread waits, so there is nothing to end.
 */
void __nonos_end_if_exiting(void);
void __nonos_end_if_exiting(void) {}
