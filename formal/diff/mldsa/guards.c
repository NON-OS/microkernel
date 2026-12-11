/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 *
 * This program is free software: you can redistribute it and/or modify it under
 * the terms of the GNU Affero General Public License as published by the Free
 * Software Foundation, either version 3 of the License, or (at your option) any
 * later version. See <https://www.gnu.org/licenses/>.
 *
 * Host harness over the vendored PQClean ml-dsa-65/clean decoders the kernel
 * verify runs. Mode "hint": each input line is the 61 hint bytes in hex; the
 * output is 0 when unpack_sig refuses, else 1 and the rows of the decoded
 * hint. Mode "z": each line is one 5-byte z group in hex, the rest of the
 * polynomial zero (u = GAMMA1); the output is 1 when poly_chknorm with
 * GAMMA1 - BETA accepts. formal/diff/mldsa/Run.lean prints the same from the
 * Lean definitions.
 */
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "packing.h"
#include "params.h"
#include "poly.h"

static int hint(void) {
    static uint8_t sig[PQCLEAN_MLDSA65_CLEAN_CRYPTO_BYTES];
    uint8_t c[CTILDEBYTES];
    polyvecl z;
    polyveck h;
    char line[512];
    while (fgets(line, sizeof line, stdin)) {
        memset(sig, 0, sizeof sig);
        uint8_t *hb = sig + CTILDEBYTES + L * POLYZ_PACKEDBYTES;
        for (int i = 0; i < OMEGA + K; i++) {
            unsigned v;
            if (sscanf(line + 2 * i, "%2x", &v) != 1) return 2;
            hb[i] = (uint8_t)v;
        }
        int r = PQCLEAN_MLDSA65_CLEAN_unpack_sig(c, &z, &h, sig);
        printf("%d", r ? 0 : 1);
        if (!r) {
            for (int i = 0; i < K; i++) {
                printf(" ");
                for (int j = 0; j < N; j++)
                    if (h.vec[i].coeffs[j]) printf("%d,", j);
                printf("|");
            }
        }
        printf("\n");
    }
    return 0;
}

static int zgroup(void) {
    uint8_t a[POLYZ_PACKEDBYTES];
    poly p;
    unsigned v[5];
    while (scanf("%2x%2x%2x%2x%2x", &v[0], &v[1], &v[2], &v[3], &v[4]) == 5) {
        memset(a, 0, sizeof a);
        for (int i = 0; i < 5; i++) a[i] = (uint8_t)v[i];
        for (int i = 5; i < POLYZ_PACKEDBYTES; i += 5) {
            a[i + 2] = 8;
            a[i + 4] = 128;
        }
        PQCLEAN_MLDSA65_CLEAN_polyz_unpack(&p, a);
        printf("%d\n", PQCLEAN_MLDSA65_CLEAN_poly_chknorm(&p, GAMMA1 - BETA) ? 0 : 1);
    }
    return 0;
}

int main(int argc, char **argv) {
    if (argc == 2 && strcmp(argv[1], "hint") == 0) return hint();
    if (argc == 2 && strcmp(argv[1], "z") == 0) return zgroup();
    fprintf(stderr, "usage: guards hint|z < input\n");
    return 2;
}
