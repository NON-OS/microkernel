/* What check-native-test.sh links as the launcher object. */
int JNI_CreateJavaVM(void);
int JNI_OnLoad_java(void);

int main(void) { return JNI_CreateJavaVM() + (JNI_OnLoad_java() != 0x10008); }
