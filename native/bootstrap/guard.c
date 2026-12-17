/* The old update format requires four more product EXEs. Until the verified
 * application arrives none may handle secrets, RPC, imports or exports. */
#include <windows.h>
void WINAPI pending(void) {
    ExitProcess(ERROR_INSTALL_ALREADY_RUNNING);
}
