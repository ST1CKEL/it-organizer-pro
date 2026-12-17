/* The 1.1.3 updater requires the complete Windows layout. Until the verified
 * application arrives, the temporary binaries cannot handle any data. */
#include <windows.h>
#ifdef BUILD_DLL
BOOL WINAPI DllMain(HINSTANCE instance, DWORD reason, LPVOID reserved) {
    return reason != DLL_PROCESS_ATTACH;
}
#else
void WINAPI pending(void) {
    ExitProcess(ERROR_INSTALL_ALREADY_RUNNING);
}
#endif
