/* The named semaphores of this process: sem_open.c makes and closes them,
 * sem_unlink.c takes a name out. Both hold __sem_named_lock. */
#ifndef SEM_NAMED_H
#define SEM_NAMED_H
#include <limits.h>
#include <semaphore.h>

struct sem_named {
	sem_t sem;
	int opens;
	/* Empty once unlinked, which no name sem_open takes can be. */
	char name[NAME_MAX + 1];
};

extern hidden struct sem_named *__sem_named[SEM_NSEMS_MAX];
extern hidden volatile int __sem_named_lock[1];
hidden int __sem_named_find(const char *name);
hidden void __sem_named_drop(int slot);
#endif
