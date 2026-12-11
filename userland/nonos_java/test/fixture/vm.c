/* What check-native-test.sh links as libjvm.a: the entry points the
 * launcher and the native libraries find the VM by, over the C library. */
#include <unistd.h>

int JNI_CreateJavaVM(void) { return (int)getpid() > 0 ? 0 : -1; }
void *JIMAGE_Open(void) { return 0; }
void *ZIP_Open(void) { return 0; }
