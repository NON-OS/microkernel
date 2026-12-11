/*
 * pipe.c: a one-way buffer in this process; pipe(2) is one, a Unix
 * socketpair two. reader says which side lets go.
 */
#ifndef NONOS_PIPE_H
#define NONOS_PIPE_H

#include <stddef.h>
#include <stdint.h>

struct nonos_pipe;

struct nonos_pipe *__nonos_pipe_alloc(void);
void __nonos_pipe_drop(struct nonos_pipe *p, int reader);
void __nonos_pipe_unhold(struct nonos_pipe *p);
long __nonos_pipe_get(struct nonos_pipe *p, int nonblock, void *buf, size_t want);
long __nonos_pipe_put(struct nonos_pipe *p, int nonblock, const void *buf, size_t n);
long __nonos_pipe_get_msg(struct nonos_pipe *p, int nonblock, void *buf, size_t want, size_t *whole);
long __nonos_pipe_put_msg(struct nonos_pipe *p, int nonblock, const void *buf, size_t n);
int __nonos_pipe_readable(struct nonos_pipe *p);
int __nonos_pipe_writable(struct nonos_pipe *p);
int __nonos_pipe_hung_up(struct nonos_pipe *p, int reader);
long __nonos_pipe_unread(struct nonos_pipe *p);
long __nonos_pipe_size(struct nonos_pipe *p, long want);
long __nonos_pipe_new(int fds[2], int flags);
void __nonos_pipe_to_child(struct nonos_pipe *p, uint32_t pid);
void __nonos_pipe_from_child(struct nonos_pipe *p, uint32_t pid);
int __nonos_pipe_remote(struct nonos_pipe *p);

#endif
