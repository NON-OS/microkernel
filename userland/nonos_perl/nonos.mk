# Targets of the NONOS build, read after the makefile Configure -S writes
# (build.sh): perl, miniperl linked from its own objects by the compiler of
# the build (the miniperl of the makefile is the host one, HOST_PERL), the
# Unicode tables and the extensions in pure Perl. No target here runs a
# program of the NONOS build.
.PHONY: nonos
nonos: $(PERL_EXE) nonos-miniperl uni.data $(nonxs_ext)

nonos-miniperl: $(miniperl_objs)
	$(CC) $(CLDFLAGS) -o nonos-miniperl $(miniperl_objs) $(libs)
