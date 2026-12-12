/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The check of a program cc-test linked: what the loader of the kernel
 * takes (tools/nonos-native-check program holds the same on the build
 * machine). The file is read whole, as NONOS maps no file.
 */
#include <elf.h>
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

#include "cc.h"

#ifndef R_X86_64_IRELATIVE
#define R_X86_64_IRELATIVE 37
#endif

static unsigned char *slurp(const char *path, size_t *size)
{
	struct stat st;
	int fd = open(path, O_RDONLY);
	if (fd < 0) return 0;
	unsigned char *b = 0;
	if (!fstat(fd, &st) && st.st_size > 0 && (b = malloc((size_t)st.st_size))) {
		size_t at = 0;
		while (at < (size_t)st.st_size) {
			ssize_t r = read(fd, b + at, (size_t)st.st_size - at);
			if (r < 0 && errno == EINTR) continue;
			if (r <= 0) break;
			at += (size_t)r;
		}
		if (at != (size_t)st.st_size) { free(b); b = 0; }
		*size = at;
	}
	close(fd);
	return b;
}

static int refuse(char *why, size_t len, const char *what)
{
	snprintf(why, len, "%s", what);
	return CC_FAIL;
}

int cc_test_elf(const char *path, int ifunc, long *relocs, char *why, size_t len)
{
	size_t size = 0;
	unsigned char *b = slurp(path, &size);
	if (!b) return refuse(why, len, strerror(errno ? errno : EIO));
	const Elf64_Ehdr *eh = (const Elf64_Ehdr *)b;
	int rc = CC_PASS;
	*relocs = 0;
	if (size < sizeof *eh || memcmp(eh->e_ident, ELFMAG, SELFMAG) || eh->e_ident[EI_CLASS] != ELFCLASS64
	    || eh->e_machine != EM_X86_64) { rc = refuse(why, len, "not an x86_64 ELF file"); goto out; }
	if (eh->e_type != ET_DYN) { rc = refuse(why, len, "not position independent (not ET_DYN)"); goto out; }
	if (eh->e_phoff > size || eh->e_phnum > (size - eh->e_phoff) / sizeof(Elf64_Phdr)
	    || eh->e_shoff > size || eh->e_shnum > (size - eh->e_shoff) / sizeof(Elf64_Shdr)) {
		rc = refuse(why, len, "headers past the end of the file");
		goto out;
	}
	const Elf64_Phdr *ph = (const Elf64_Phdr *)(b + eh->e_phoff);
	for (int i = 0; i < eh->e_phnum; i++)
		if (ph[i].p_type == PT_INTERP) { rc = refuse(why, len, "names a loader (PT_INTERP)"); goto out; }
	const Elf64_Shdr *sh = (const Elf64_Shdr *)(b + eh->e_shoff);
	for (int i = 0; i < eh->e_shnum; i++) {
		if (sh[i].sh_type == SHT_REL) { rc = refuse(why, len, "carries REL relocations"); goto out; }
		if (sh[i].sh_type != SHT_RELA || !(sh[i].sh_flags & SHF_ALLOC)) continue;
		if (sh[i].sh_offset > size || sh[i].sh_size > size - sh[i].sh_offset) {
			rc = refuse(why, len, "relocations past the end of the file");
			goto out;
		}
		const Elf64_Rela *r = (const Elf64_Rela *)(b + sh[i].sh_offset);
		for (size_t k = 0; k < sh[i].sh_size / sizeof *r; k++) {
			unsigned long type = ELF64_R_TYPE(r[k].r_info);
			if (type != R_X86_64_RELATIVE && !(ifunc && type == R_X86_64_IRELATIVE)) {
				snprintf(why, len, "a relocation of type %lu, not relative", type);
				rc = CC_FAIL;
				goto out;
			}
			++*relocs;
		}
	}
	if (!*relocs) rc = refuse(why, len, "no relative relocations: not a static PIE");
out:
	free(b);
	return rc;
}
