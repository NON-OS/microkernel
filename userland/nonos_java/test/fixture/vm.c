/* What check-native-test.sh links as libjvm.a: the entry points the
 * launcher and the native libraries find the VM by, over the C library,
 * calling into libffi as the Zero VM does. */
#include <unistd.h>

void ffi_call(void *cif, void (*fn)(void), void *rvalue, void **avalue);

int JNI_CreateJavaVM(void)
{
	long r;
	ffi_call(0, 0, &r, 0);
	return (int)getpid() > 0 ? (int)r : -1;
}
void *JIMAGE_Open(void) { return 0; }
void *ZIP_Open(void) { return 0; }
