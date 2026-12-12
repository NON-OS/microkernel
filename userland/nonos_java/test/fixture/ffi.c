/* What check-native-test.sh archives as libffi.a: the call the Zero VM
 * makes native methods with, over the C library. */
#include <string.h>

void ffi_call(void *cif, void (*fn)(void), void *rvalue, void **avalue)
{
	(void)cif;
	(void)avalue;
	if (rvalue) memset(rvalue, 0, sizeof(long));
	if (fn) fn();
}
