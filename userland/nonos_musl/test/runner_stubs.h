/*
 * What a libc-test test calls in place of exit(), _exit(), abort(), fork()
 * and the exec family (build-libc-test.sh renames them), included by
 * runner.c: each returns to the runner instead of ending the process.
 */
static jmp_buf back;

/* What a test exit(), _exit() and abort() call instead (build-libc-test.sh). */
_Noreturn void t_exit(int s) { fflush(0); longjmp(back, 0x100 | (s & 0xff)); }
_Noreturn void t__exit(int s) { longjmp(back, 0x100 | (s & 0xff)); }
_Noreturn void t_abort(void) { longjmp(back, 0x100 | 134); }
pid_t t_fork(void) { errno = ENOSYS; return -1; }
/* NONOS has no exec in place: a program is replaced by nothing. */
int t_execl(const char *p, const char *a, ...) { (void)p; (void)a; errno = ENOSYS; return -1; }
int t_execle(const char *p, const char *a, ...) { (void)p; (void)a; errno = ENOSYS; return -1; }
int t_execv(const char *p, char *const a[]) { (void)p; (void)a; errno = ENOSYS; return -1; }
int t_execve(const char *p, char *const a[], char *const e[]) { (void)p; (void)a; (void)e; errno = ENOSYS; return -1; }
int t_fexecve(int f, char *const a[], char *const e[]) { (void)f; (void)a; (void)e; errno = ENOSYS; return -1; }
