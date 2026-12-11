# One line for each call of the system CRuby can be asked for from Ruby:
# the name, then ok or the class of the error it raised. A name that ends
# in ? prints what the call returned. Run over the probe C library
# (probe.sh) it shows which calls the NONOS C library leaves unanswered or
# refuses: run.sh holds the lines to calls.expected and the calls to
# calls-unanswered.expected and calls-refused.expected.
require "socket"
require "etc"
require "fcntl"
require "io/wait"
require "io/nonblock"
require "timeout"

D = "/tmp/nonos-ruby-calls-#{Process.pid}"
F = "#{D}/a"
LO = [127, 0, 0, 1].join(".") # the IPv4 loopback address
Dir.mkdir(D)
File.write(F, "hello")
CALLS = {
  "utime" => -> { File.utime(Time.at(1), Time.at(2), F) },
  "lutime" => -> { File.lutime(nil, nil, F) },
  "chmod 0755" => -> { File.chmod(0o755, F) },
  "chmod 0600" => -> { File.chmod(0o600, F) },
  "lchmod" => -> { File.lchmod(0o644, F) },
  "chown" => -> { File.chown(nil, nil, F) },
  "flock" => -> { File.open(F) { |f| f.flock(File::LOCK_EX) } },
  "fsync" => -> { File.open(F, "a") { |f| f.fsync && f.fdatasync } },
  "truncate" => -> { File.truncate(F, 3) },
  "symlink" => -> { File.symlink(F, "#{D}/l") },
  "readlink" => -> { File.readlink(F) },
  "realpath" => -> { File.realpath(F) },
  "link" => -> { File.link(F, "#{D}/h") },
  "rename" => -> { File.write("#{D}/r", "") && File.rename("#{D}/r", "#{D}/r2") },
  "mkfifo" => -> { File.mkfifo("#{D}/fifo") },
  "stat" => -> { File.stat(F).birthtime && File.lstat(F).mode },
  "pread" => -> { File.open(F) { |f| f.pread(2, 1) } },
  "pwrite" => -> { File.open(F, "r+") { |f| f.pwrite("x", 0) } },
  "copy_stream" => -> { IO.copy_stream(F, "#{D}/c") },
  "glob" => -> { Dir.glob("#{D}/*") },
  "chdir" => -> { Dir.chdir(D) { Dir.pwd } },
  "fchdir" => -> { Dir.open(D) { |d| Dir.fchdir(d.fileno) { d.children } } },
  "chroot" => -> { Dir.chroot("#{D}/none") },
  "umask" => -> { File.umask },
  "getpriority" => -> { Process.getpriority(Process::PRIO_PROCESS, 0) },
  "setpriority" => -> { Process.setpriority(Process::PRIO_PROCESS, 0, 19) },
  "times" => -> { Process.times.utime },
  "getrlimit" => -> { Process.getrlimit(:NOFILE) },
  "setrlimit" => -> { Process.setrlimit(:CORE, 0) },
  "ids" => -> { [Process.uid, Process.gid, Process.euid, Process.pid, Process.ppid, Process.groups] },
  "getpgid" => -> { Process.getpgid(0) && Process.getsid },
  "setsid" => -> { Process.setsid },
  "setuid" => -> { Process::Sys.setuid(Process.uid) },
  "kill 0" => -> { Process.kill(0, Process.pid) },
  "clock_getres" => -> { Process.clock_getres(:CLOCK_MONOTONIC) },
  "process cpu clock" => -> { Process.clock_gettime(Process::CLOCK_PROCESS_CPUTIME_ID) },
  "thread cpu clock" => -> { Process.clock_gettime(Process::CLOCK_THREAD_CPUTIME_ID) },
  "select" => -> { r, w = IO.pipe; w.write("a"); IO.select([r], nil, nil, 1) },
  "wait_readable" => -> { IO.pipe[0].wait_readable(0.01) },
  "nonblock" => -> { r, = IO.pipe; r.nonblock = true; r.read_nonblock(1, exception: false) },
  "fcntl" => -> { r, = IO.pipe; r.fcntl(Fcntl::F_GETFD); r.close_on_exec = false },
  "dup" => -> { $stdout.dup.close },
  "socketpair" => -> { a, b = UNIXSocket.pair; a.send("x", 0); b.recv(1) },
  "unix socket" => -> { s = UNIXServer.new("#{D}/s"); UNIXSocket.new("#{D}/s"); s.accept.close },
  "tcp" => -> { s = TCPServer.new(LO, 0); c = TCPSocket.new(LO, s.addr[1]); s.accept.close; c.close },
  "udp" => -> { u = UDPSocket.new; u.bind(LO, 0); u.send("x", 0, LO, u.addr[1]); u.recvfrom(1) },
  "sendmsg" => -> { a, b = UNIXSocket.pair; a.sendmsg("x"); b.recvmsg },
  "send_io" => -> { a, b = UNIXSocket.pair; a.send_io($stdout); b.recv_io.close },
  "sockopt" => -> { s = UDPSocket.new; s.setsockopt(:SOCKET, :REUSEADDR, 1); s.getsockopt(:SOCKET, :REUSEADDR) },
  "shutdown" => -> { UNIXSocket.pair[0].shutdown(:WR) },
  "getpeereid" => -> { UNIXSocket.pair[0].getpeereid },
  "getaddrinfo" => -> { Addrinfo.getaddrinfo(LO, 80) },
  "getifaddrs" => -> { Socket.getifaddrs },
  "hostname" => -> { Socket.gethostname },
  "passwd" => -> { Etc.getpwuid && Etc.getgrgid(0) },
  "nprocessors" => -> { Etc.nprocessors },
  "uname" => -> { Etc.uname },
  "sysconf" => -> { Etc.sysconf(Etc::SC_PAGESIZE) },
  "sleep" => -> { sleep 0.01 },
  "trap" => -> { trap(:USR1) {}; Process.kill(:USR1, Process.pid); sleep 0.01 },
  "condition wait" => -> { m = Mutex.new; m.synchronize { ConditionVariable.new.wait(m, 0.01) } },
  "queue timeout" => -> { Queue.new.pop(timeout: 0.01) },
  "kill a sleeping thread?" => -> { t = Thread.new { sleep }; sleep 0.01; t.kill; !t.join(2).nil? },
  "kill a thread blocked in read?" => lambda {
    r, w = IO.pipe
    t = Thread.new { r.read(1) }
    sleep 0.05
    t.kill
    done = !t.join(1).nil?
    w.write("x")
    t.join
    done
  },
  "timeout of a sleep?" => -> { Timeout.timeout(0.05) { sleep 1 } rescue $!.class },
  "thread name" => -> { Thread.new { Thread.current.name = "n" }.join },
  "waitpid" => -> { Process.wait },
  "urandom" => -> { Random.urandom(8) },
  "map a file" => -> { File.open(F) { |f| IO::Buffer.map(f, nil, 0, IO::Buffer::READONLY) } },
  "map memory" => -> { IO::Buffer.new(1 << 20) && "x" * (64 << 20) },
  "time zone?" => -> { Time.at(0).zone },
  "ractor?" => -> { Ractor.new { 6 * 7 }.value },
  "compact" => -> { GC.compact },
  "fork" => -> { fork },
  "daemon" => -> { Process.daemon },
  "exec" => -> { exec("true") },
  # Built without fork, CRuby runs a command with system() and popen() of
  # the C library; the probe refuses the exec, so no command runs here.
  "system of a command that did not run?" => -> { [system("true"), $?.exitstatus] },
  "spawn?" => -> { spawn("true") },
  "backquote" => -> { `echo a; echo b` },
  "popen" => -> { IO.popen("echo a; echo b", &:read) },
}

Warning[:experimental] = false
CALLS.each do |name, call|
  result = begin
    value = call.call
    name.end_with?("?") ? value.inspect : "ok"
  rescue NotImplementedError, StandardError => e
    e.class.name
  end
  puts "#{name}: #{result}"
end
Dir.each_child(D) { |child| File.unlink("#{D}/#{child}") }
Dir.rmdir(D)
