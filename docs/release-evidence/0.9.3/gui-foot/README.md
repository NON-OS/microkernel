# foot, a Wayland terminal, in the NØNOS frame

- **Run:** one TCG boot of a development image with pseudo-terminals and the window wait, and a foot listing with WAYLAND, TTY, FILES_HOME and EXEC (a terminal starts a shell). Every package of the foot closure was fetched through the mirror relay and installed.
- **Result:** `linux foot` opens the foot window in the NØNOS frame with the prompt of its shell, and `echo hello from foot; uname -a` typed into foot is answered by its shell over `/dev/pts`. foot reports four features it lacks, none of which stops it: fractional scaling (`wp_fractional_scale_v1`), text input (IME), an xkb Compose file and memfd seals (`F_ADD_SEALS`). foot is not listed until pseudo-terminals are released.
- **Screenshots:** `foot-window.png`.
