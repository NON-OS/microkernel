# C guests built against musl, each checking what Linux does in one area
# and failing loudly when the personality does otherwise. Included by
# Guests.mk.

# A C guest that faults in a worker thread while main joins: it proves the
# whole process ends, as on Linux, and that musl threads run. Static, so no
# loader is needed. musl carries pthreads in libc, so no -lpthread.
$(LINUX_GUESTS_C)/threadfault: $(LINUX_GUESTS_DIR)/c/threadfault.c
	@mkdir -p $(@D) && $(MUSL_CC) -O2 -static -o $@ $<
$(eval $(call LINUX_GUEST,threadfault,4972,4973,$(LINUX_GUESTS_C)/threadfault))

# musl pthreads end to end: stacks reserved and committed by mprotect, a mutex,
# and joins that wait on the clear-tid word each exit zeroes and wakes.
$(LINUX_GUESTS_C)/cthreads: $(LINUX_GUESTS_DIR)/c/cthreads.c
	@mkdir -p $(@D) && $(MUSL_CC) -O2 -static -o $@ $<
$(eval $(call LINUX_GUEST,cthreads,4974,4975,$(LINUX_GUESTS_C)/cthreads))

# Waiting as Linux waits: futex timeouts and requeue, eventfd, epoll_wait
# timeout and wake, a non-blocking pipe, a full pipe, and edge-triggered epoll.
$(LINUX_GUESTS_C)/cwait: $(wildcard $(LINUX_GUESTS_DIR)/c/cwait/*.c) $(LINUX_GUESTS_DIR)/c/cwait/cwait.h
	@mkdir -p $(@D) && $(MUSL_CC) -O2 -static -o $@ $(filter %.c,$^)
$(eval $(call LINUX_GUEST,cwait,4978,4979,$(LINUX_GUESTS_C)/cwait))

# A caught signal for a thread spinning with no call: it arrives only if the
# kernel stops the running thread for its supervisor.
$(LINUX_GUESTS_C)/cpreempt: $(LINUX_GUESTS_DIR)/c/cpreempt.c
	@mkdir -p $(@D) && $(MUSL_CC) -O2 -static -o $@ $<
$(eval $(call LINUX_GUEST,cpreempt,4986,4987,$(LINUX_GUESTS_C)/cpreempt))

# Bytes through a pipe between two processes: writev and one long write
# finish whole on a blocking pipe, readv reads them back, and a non-blocking
# writer stops short with EAGAIN.
$(LINUX_GUESTS_C)/cpipe: $(LINUX_GUESTS_DIR)/c/cpipe.c
	@mkdir -p $(@D) && $(MUSL_CC) -O2 -static -o $@ $<
$(eval $(call LINUX_GUEST,cpipe,4982,4983,$(LINUX_GUESTS_C)/cpipe))

# madvise as Linux keeps it: MADV_DONTNEED leaves private anonymous pages
# reading zero, a hint changes nothing, and what cannot be done is refused.
$(LINUX_GUESTS_C)/cmadv: $(LINUX_GUESTS_DIR)/c/cmadv.c
	@mkdir -p $(@D) && $(MUSL_CC) -O2 -static -o $@ $<
$(eval $(call LINUX_GUEST,cmadv,5036,5037,$(LINUX_GUESTS_C)/cmadv))

# A caught signal for a thread that was parked, not running: woken from a
# futex, at the end of a sleep, or just after a handler returns, and then
# spinning with no call, it must still be delivered.
$(LINUX_GUESTS_C)/csig: $(LINUX_GUESTS_DIR)/c/csig.c
	@mkdir -p $(@D) && $(MUSL_CC) -O2 -static -o $@ $<
$(eval $(call LINUX_GUEST,csig,4984,4985,$(LINUX_GUESTS_C)/csig))
