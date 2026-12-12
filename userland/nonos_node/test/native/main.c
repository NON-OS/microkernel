/* What check-native-test.sh links as node. With FIXTURE_HANDLER it also
 * holds the SIGSEGV handler of node for WebAssembly, which a jitless build
 * leaves out. */
int fixture_v8(void);
int fixture_uv(int);

#ifdef FIXTURE_HANDLER
void TrapWebAssemblyOrContinue(void) {}
#endif

int main(void) { return fixture_v8() + (fixture_uv(1) != 2); }
