// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

// The Linux side of the kernel latency rows: one system call, a pipe round
// trip and a scheduler switch, each timed once per call with the same rules
// as nonos-bench (fenced counter, floor of empty pairs subtracted, nearest
// rank percentiles), so the two columns of a published table differ only in
// the kernel under them. It prints one line per probe and keeps no samples.

#define _GNU_SOURCE
#include <pthread.h>
#include <linux/futex.h>
#include <sched.h>
#include <stdatomic.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/syscall.h>
#include <sys/wait.h>
#include <unistd.h>
#include <x86intrin.h>

static inline uint64_t tsc(void) {
    _mm_lfence();
    uint64_t t = __rdtsc();
    _mm_lfence();
    return t;
}

static uint64_t overhead(void) {
    uint64_t floor = UINT64_MAX;
    for (int i = 0; i < 512; i++) {
        uint64_t a = tsc(), b = tsc();
        if (b - a < floor) floor = b - a;
    }
    return floor;
}

static int cmp(const void *a, const void *b) {
    uint64_t x = *(const uint64_t *)a, y = *(const uint64_t *)b;
    return (x > y) - (x < y);
}

static uint64_t rank(const uint64_t *s, uint64_t n, uint64_t pct) {
    uint64_t r = (pct * n + 99) / 100;
    if (r < 1) r = 1;
    return s[(r - 1 < n - 1) ? r - 1 : n - 1];
}

static void report(const char *name, uint64_t *s, uint64_t n, uint64_t ovh) {
    qsort(s, n, sizeof *s, cmp);
    printf("linux %-8s n=%llu p50=%llu p95=%llu p99=%llu max=%llu overhead=%llu cycles\n",
           name, (unsigned long long)n, (unsigned long long)rank(s, n, 50),
           (unsigned long long)rank(s, n, 95), (unsigned long long)rank(s, n, 99),
           (unsigned long long)s[n - 1], (unsigned long long)ovh);
}

static void pin(int cpu) {
    cpu_set_t set;
    CPU_ZERO(&set);
    CPU_SET(cpu, &set);
    if (sched_setaffinity(0, sizeof set, &set) != 0) { perror("pin"); exit(1); }
}

// getppid through syscall(2): no vDSO and no libc cache stands in for entry.
static void probe_syscall(uint64_t *s, uint64_t n, uint64_t ovh) {
    for (uint64_t i = 0; i < n; i++) {
        uint64_t a = tsc();
        syscall(SYS_getppid);
        uint64_t b = tsc();
        s[i] = (b - a > ovh) ? b - a - ovh : 0;
    }
}

// One byte out and one back through two pipes to a child pinned to `peer`.
static void probe_pipe(uint64_t *s, uint64_t n, uint64_t ovh, int peer) {
    int up[2], down[2];
    char c = 0;
    if (pipe(up) || pipe(down)) { perror("pipe"); exit(1); }
    pid_t pid = fork();
    if (pid == 0) {
        pin(peer);
        close(down[1]);
        close(up[0]);
        while (read(down[0], &c, 1) == 1 && write(up[1], &c, 1) == 1) {}
        _exit(0);
    }
    close(down[0]);
    close(up[1]);
    for (uint64_t i = 0; i < n; i++) {
        uint64_t a = tsc();
        if (write(down[1], &c, 1) != 1 || read(up[0], &c, 1) != 1) { perror("rt"); exit(1); }
        uint64_t b = tsc();
        s[i] = (b - a > ovh) ? b - a - ovh : 0;
    }
    close(down[1]);
    waitpid(pid, NULL, 0);
}

// Two threads on one CPU hand a turn back and forth through a futex word:
// each wakes the other and sleeps until woken. One sample is a full round,
// two switches, so the line reports the sample halved. A futex is the
// cheapest wake Linux has, so the figure is the switch and little else.
static atomic_int turn;
static int pong_cpu;

static void wait_for(int want) {
    int seen;
    while ((seen = atomic_load(&turn)) != want)
        syscall(SYS_futex, &turn, FUTEX_WAIT_PRIVATE, seen, NULL, NULL, 0);
}

static void hand_to(int who) {
    atomic_store(&turn, who);
    syscall(SYS_futex, &turn, FUTEX_WAKE_PRIVATE, 1, NULL, NULL, 0);
}

static void *pong(void *arg) {
    uint64_t rounds = *(uint64_t *)arg;
    pin(pong_cpu);
    for (uint64_t i = 0; i < rounds; i++) {
        wait_for(1);
        hand_to(0);
    }
    return NULL;
}

static void probe_switch(uint64_t *s, uint64_t n, uint64_t ovh, int cpu) {
    uint64_t warm = 1000, rounds = warm + n;
    pthread_t t;
    pong_cpu = cpu;
    atomic_store(&turn, 0);
    pthread_create(&t, NULL, pong, &rounds);
    for (uint64_t i = 0; i < rounds; i++) {
        uint64_t a = tsc();
        hand_to(1);
        wait_for(0);
        uint64_t b = tsc();
        if (i >= warm) s[i - warm] = ((b - a > ovh) ? b - a - ovh : 0) / 2;
    }
    pthread_join(t, NULL);
}

int main(int argc, char **argv) {
    if (argc != 5) {
        fprintf(stderr, "usage: %s syscall|pipe|switch <samples> <cpu> <peer-cpu>\n", argv[0]);
        return 2;
    }
    uint64_t n = strtoull(argv[2], NULL, 10);
    int cpu = atoi(argv[3]), peer = atoi(argv[4]);
    uint64_t *s = calloc(n ? n : 1, sizeof *s);
    if (!n || !s) { fprintf(stderr, "bad sample count\n"); return 2; }
    pin(cpu);
    uint64_t ovh = overhead();
    for (int i = 0; i < 1000; i++) syscall(SYS_getppid);
    if (!strcmp(argv[1], "syscall")) probe_syscall(s, n, ovh);
    else if (!strcmp(argv[1], "pipe")) probe_pipe(s, n, ovh, peer);
    else if (!strcmp(argv[1], "switch")) probe_switch(s, n, ovh, cpu);
    else { fprintf(stderr, "unknown probe %s\n", argv[1]); return 2; }
    report(argv[1], s, n, ovh);
    return 0;
}
