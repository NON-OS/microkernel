# nonos_perl tests: the files of t/

`records/op.expected`, `records/re.expected` and `records/uni.expected`
name the files of `t/` that `host.sh` runs, one a line, each with the
record both runs must give (`PASS FILE PLAN`; `host.sh` says how a record
is made). They hold the basics of `op/`, `re/` and `uni/` that run in one
perl and pass on the build machine, plain and under the call probe. Left
out of those three directories:

- files that start a second perl (`fresh_perl`, `runperl`) or fork: there
  is no fork on NONOS, so under the probe they fail where they start one;
- files that set a watchdog or call `alarm`: their `SIGALRM` reaches Perl
  only at a call into the NONOS C library, not in a loop that makes none;
- `op/sleep.t`, `op/sselect.t`, `op/time.t`, `op/time_loop.t` and
  `op/waitpid.t`, which measure time or wait for processes;
- `op/grent.t`, `op/groups.t`, `op/pwent.t`, `op/stat.t`, `op/lfs.t`,
  `op/kill0.t` and `op/setpgrpstack.t`, which read the users, groups,
  devices, file system or processes of the build machine;
- files that plan no test on this build (`skip_all`), or fail on the build
  machine itself.
