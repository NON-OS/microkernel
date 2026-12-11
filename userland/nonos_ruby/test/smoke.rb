# Checks of CRuby over the C library: one PASS or FAIL line each, then
# ruby-smoke: N/M. Every check gives the same answer on any machine, so the
# output is smoke.expected wherever the interpreter is whole.
CHECKS = {}
def check(name, &body) = CHECKS[name] = body

check("core") do
  (2**100).to_s == "1267650600228229401496703205376" && [3, 1, 2].sort == [1, 2, 3] &&
    format("%.3f", Math.sqrt(2)) == "1.414" && "a1b22c"[/\d+(?=c)/] == "22" &&
    [1, 2].pack("nN").unpack("nN") == [1, 2] && Marshal.load(Marshal.dump({ a: [1.5, nil] })) == { a: [1.5, nil] }
end
check("encoding") do
  "héllo".encode("UTF-16LE").bytesize == 10 && "\xE9".force_encoding("ISO-8859-1").encode("UTF-8") == "é"
end
check("file") do
  path = "/tmp/nonos-ruby-smoke-#{Process.pid}.txt"
  File.write(path, "line one\nline two\n")
  ok = File.read(path).lines.size == 2 && File.size(path) == 18 && File.file?(path)
  File.unlink(path)
  ok && !File.exist?(path)
end
check("dir") do
  dir = "/tmp/nonos-ruby-smoke-#{Process.pid}.d"
  Dir.mkdir(dir)
  File.write("#{dir}/a", "")
  ok = Dir.children(dir) == ["a"]
  File.unlink("#{dir}/a")
  Dir.rmdir(dir)
  ok && !Dir.exist?(dir)
end
check("thread") do
  q = Queue.new
  lock = Mutex.new
  sum = 0
  workers = 4.times.map { |i| Thread.new { lock.synchronize { sum += i }; q << i; i * 2 } }
  workers.map(&:value) == [0, 2, 4, 6] && sum == 6 && q.size == 4
end
check("fiber") do
  f = Fiber.new { Fiber.yield 1; 2 }
  e = [10, 20].each
  [f.resume, f.resume] == [1, 2] && [e.next, e.next] == [10, 20]
end
check("clock") do
  a = Process.clock_gettime(Process::CLOCK_MONOTONIC)
  sleep 0.01
  Process.clock_gettime(Process::CLOCK_MONOTONIC) - a >= 0.01 && Time.now.year >= 2026
end
check("pipe") do
  r, w = IO.pipe
  w.write("through")
  w.close
  r.read == "through"
end
check("random") { Random.urandom(16).bytesize == 16 && (0...10).cover?(rand(10)) }
check("signal") do
  got = false
  old = Signal.trap("USR1") { got = true }
  Process.kill("USR1", Process.pid)
  50.times { break if got; sleep 0.01 }
  Signal.trap("USR1", old)
  got
end
check("gc") { GC.start; GC.count > 0 && ObjectSpace.count_objects[:TOTAL] > 0 }
check("stringio") do
  require "stringio"
  io = StringIO.new
  io.puts "x"
  io.string == "x\n"
end
check("json") do
  require "json"
  JSON.parse(JSON.generate({ "a" => [1, 2.5, nil, "s"] })) == { "a" => [1, 2.5, nil, "s"] }
end
check("digest") do
  require "digest"
  Digest::SHA256.hexdigest("abc") == "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
end
check("date") do
  require "date"
  Date.new(2026, 1, 1).wday == 4 && (Date.new(2026, 3, 1) - Date.new(2026, 2, 1)).to_i == 28
end
check("ripper") do
  require "ripper"
  Ripper.sexp("1 + 1").first == :program
end
check("socket") do
  require "socket"
  lo = [127, 0, 0, 1].join(".") # the IPv4 loopback address
  Addrinfo.ip(lo).ip_address == lo && Socket::AF_INET == 2
end

passed = 0
CHECKS.each do |name, body|
  ok = begin
    body.call
  rescue Exception => e # a check that raises is a failed check, named
    $stderr.puts "#{name}: #{e.class}: #{e.message}"
    false
  end
  passed += 1 if ok
  puts "#{ok ? 'PASS' : 'FAIL'} #{name}"
end
puts "ruby-smoke: #{passed}/#{CHECKS.size}"
exit(passed == CHECKS.size ? 0 : 1)
