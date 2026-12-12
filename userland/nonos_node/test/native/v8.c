/* What check-native-test.sh puts in a static library of V8: code over the
 * C library, which traps only inside it. */
#include <unistd.h>

int fixture_v8(void) { return getpid() > 0 ? 0 : 1; }
