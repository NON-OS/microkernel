/* What the tests of map_fixed_tests.c, map_refused_tests.c and
 * map_race_tests.c share. */
#ifndef MAP_UTIL_H
#define MAP_UTIL_H

#include <stdint.h>
#include <sys/mman.h>

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)
#define PG 4096L
#define ANON (MAP_PRIVATE | MAP_ANONYMOUS)
#define RW (PROT_READ | PROT_WRITE)

long __nonos_syscall(long, long, long, long, long, long, long);

/* mmap of n pages, munmap and mprotect, as a program reaches them. */
long mm(long addr, long n, int prot, int flags);
long unmap_pages(long addr, long n);
long protect_pages(long addr, long n, int prot);
/* Whether the n pages from addr all hold byte. */
int pages_hold(long addr, long n, unsigned char byte);
/* The arena page index of addr. */
long page_of(long addr);

#endif
