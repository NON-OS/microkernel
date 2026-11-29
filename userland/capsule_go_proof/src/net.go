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

package main

import (
	"bytes"
	"errors"
	"fmt"
	"io"
	"net"
	"os"
	"syscall"
	"time"
)

// The network checks talk to servers on the QEMU host, which user-mode
// networking puts at 10.0.2.2: a TCP echo server that closes after
// echoing what it read, a UDP echo server, and a TCP port no one
// listens on. userland/capsule_go_proof/host_echo.py is the host side.
const (
	hostAddr   = "10.0.2.2"
	tcpEcho    = "10.0.2.2:4590"
	udpEcho    = "10.0.2.2:4591"
	tcpRefused = "10.0.2.2:4592"
)

// netTCP sends 100000 bytes through the echo server, reads them back,
// and then reads end of file when the server closes.
func netTCP() (bool, string) {
	c, err := net.DialTimeout("tcp", tcpEcho, 20*time.Second)
	if err != nil {
		return false, "dial: " + err.Error()
	}
	defer c.Close()
	want := bytes.Repeat([]byte("NONOS-net "), 10000)
	werr := make(chan error, 1)
	go func() {
		_, err := c.Write(want)
		werr <- err
	}()
	c.SetReadDeadline(time.Now().Add(30 * time.Second))
	got := make([]byte, len(want))
	if _, err := io.ReadFull(c, got); err != nil {
		return false, "read back: " + err.Error()
	}
	if err := <-werr; err != nil {
		return false, "write: " + err.Error()
	}
	if !bytes.Equal(got, want) {
		return false, "echo differs"
	}
	var one [1]byte
	if n, err := c.Read(one[:]); n != 0 || err != io.EOF {
		return false, fmt.Sprintf("after the server closed: %d %v, want EOF", n, err)
	}
	return true, fmt.Sprintf("%d bytes echoed, then EOF", len(want))
}

// netDeadline reads from a connection that has nothing to send, under a
// read deadline.
func netDeadline() (bool, string) {
	c, err := net.DialTimeout("tcp", tcpEcho, 20*time.Second)
	if err != nil {
		return false, "dial: " + err.Error()
	}
	defer c.Close()
	start := time.Now()
	c.SetReadDeadline(start.Add(200 * time.Millisecond))
	var b [1]byte
	_, err = c.Read(b[:])
	took := time.Since(start)
	if !errors.Is(err, os.ErrDeadlineExceeded) {
		return false, fmt.Sprintf("read: %v, want a deadline error", err)
	}
	if took < 200*time.Millisecond || took > 2*time.Second {
		return false, fmt.Sprintf("deadline of 200ms came after %v", took)
	}
	return true, fmt.Sprintf("deadline of 200ms came after %v", took.Round(time.Millisecond))
}

func netRefused() (bool, string) {
	_, err := net.DialTimeout("tcp", tcpRefused, 20*time.Second)
	if errors.Is(err, syscall.ECONNREFUSED) {
		return true, err.Error()
	}
	return false, fmt.Sprintf("dial a closed port: %v, want ECONNREFUSED", err)
}

func netUDP() (bool, string) {
	c, err := net.Dial("udp", udpEcho)
	if err != nil {
		return false, "dial: " + err.Error()
	}
	defer c.Close()
	msg := []byte("NONOS-udp datagram")
	b := make([]byte, 512)
	// UDP may drop a datagram: ask up to five times.
	for try := 0; try < 5; try++ {
		if _, err := c.Write(msg); err != nil {
			return false, "write: " + err.Error()
		}
		c.SetReadDeadline(time.Now().Add(time.Second))
		n, from, err := c.(*net.UDPConn).ReadFromUDP(b)
		if errors.Is(err, os.ErrDeadlineExceeded) {
			continue
		}
		if err != nil {
			return false, "read: " + err.Error()
		}
		if !bytes.Equal(b[:n], msg) {
			return false, fmt.Sprintf("echo %q", b[:n])
		}
		if from.String() != udpEcho {
			return false, fmt.Sprintf("echo from %v, want %s", from, udpEcho)
		}
		return true, fmt.Sprintf("%d-byte datagram echoed from %v to %v", n, from, c.LocalAddr())
	}
	return false, "no echo in five tries"
}

// netNames resolves names without needing a name server to answer:
// localhost and a literal address are answered here, and a name under
// .invalid (RFC 6761) must fail as a DNS error.
func netNames() (bool, string) {
	addrs, err := net.LookupHost("localhost")
	if err != nil || len(addrs) != 1 || addrs[0] != "127.0.0.1" {
		return false, fmt.Sprintf("localhost: %q %v", addrs, err)
	}
	if _, err := net.ResolveTCPAddr("tcp", hostAddr+":80"); err != nil {
		return false, "literal address: " + err.Error()
	}
	_, err = net.LookupHost("nonos-go-proof.invalid")
	var de *net.DNSError
	if !errors.As(err, &de) {
		return false, fmt.Sprintf("a .invalid name: %v, want a DNS error", err)
	}
	return true, fmt.Sprintf("localhost 127.0.0.1; .invalid: %v (not found %v, temporary %v)", de.Err, de.IsNotFound, de.IsTemporary)
}

// netListen checks that Listen reports the service's answer. net.sockets
// lets only the system's front end listen, so here that is EACCES.
func netListen() (bool, string) {
	l, err := net.Listen("tcp", ":0")
	if err == nil {
		addr := l.Addr().String()
		l.Close()
		return true, "listening on " + addr
	}
	if errors.Is(err, syscall.EACCES) {
		return true, "refused as the service's policy says: " + err.Error()
	}
	return false, "listen: " + err.Error()
}

// netUDPUnconnected sends with WriteTo from a socket with no peer of its
// own, reads the echo with ReadFrom, and then finds that Write, which has
// no destination, fails.
func netUDPUnconnected() (bool, string) {
	c, err := net.ListenUDP("udp", nil)
	if err != nil {
		return false, "listen: " + err.Error()
	}
	defer c.Close()
	to, err := net.ResolveUDPAddr("udp", udpEcho)
	if err != nil {
		return false, "resolve: " + err.Error()
	}
	msg := []byte("NONOS-udp unconnected")
	b := make([]byte, 512)
	for try := 0; try < 5; try++ {
		if _, err := c.WriteTo(msg, to); err != nil {
			return false, "writeto: " + err.Error()
		}
		c.SetReadDeadline(time.Now().Add(time.Second))
		n, from, err := c.ReadFromUDP(b)
		if errors.Is(err, os.ErrDeadlineExceeded) {
			continue
		}
		if err != nil {
			return false, "readfrom: " + err.Error()
		}
		if !bytes.Equal(b[:n], msg) || from.String() != udpEcho {
			return false, fmt.Sprintf("echo %q from %v", b[:n], from)
		}
		if _, err := c.Write(msg); !errors.Is(err, syscall.EDESTADDRREQ) {
			return false, fmt.Sprintf("write with no destination: %v, want EDESTADDRREQ", err)
		}
		return true, fmt.Sprintf("echo from %v; Write without a destination: EDESTADDRREQ", from)
	}
	return false, "no echo in five tries"
}
