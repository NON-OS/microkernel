/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The record the error queue of a Linux socket carries, as Linux lays it
 * out in <linux/errqueue.h>, for the UDP code of libuv, which reads it from
 * a message received with MSG_ERRQUEUE (deps/uv/src/unix/udp.c). The NONOS C
 * library carries no kernel headers of Linux beyond the futex operations.
 * net.sockets keeps no error queue and refuses IP_RECVERR (ENOPROTOOPT), so
 * no message on NONOS has MSG_ERRQUEUE set and none holds this record.
 */
#ifndef _LINUX_ERRQUEUE_H
#define _LINUX_ERRQUEUE_H

#include <stdint.h>
#include <sys/socket.h>

struct sock_extended_err {
	uint32_t ee_errno;
	uint8_t ee_origin;
	uint8_t ee_type;
	uint8_t ee_code;
	uint8_t ee_pad;
	uint32_t ee_info;
	uint32_t ee_data;
};

#define SO_EE_ORIGIN_NONE	0
#define SO_EE_ORIGIN_LOCAL	1
#define SO_EE_ORIGIN_ICMP	2
#define SO_EE_ORIGIN_ICMP6	3

/* The address of the host that reported the error follows the record. */
#define SO_EE_OFFENDER(ee)	((struct sockaddr *)((ee) + 1))

#endif
