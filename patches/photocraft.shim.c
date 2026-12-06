/* Compiled by install.sh and linked into VectorCraft on macOS 10.15.
 *
 * The screen color picker (craft-libs, crate platform, used by PhotoCraft) calls CGPreflightScreenCaptureAccess and, if that says
 * "no", CGRequestScreenCaptureAccess. Both exist only from macOS 11. On newer systems the real
 * functions are called. On 10.15 the first answers "allowed" (so the second is never needed): the
 * screen capture itself then works as usual and macOS asks for the Screen Recording permission on its
 * own. */
#include <dlfcn.h>
#include <stdbool.h>

bool CGPreflightScreenCaptureAccess(void) {
  bool (*real)(void) = (bool (*)(void))dlsym(RTLD_NEXT, "CGPreflightScreenCaptureAccess");
  return real ? real() : true;
}

bool CGRequestScreenCaptureAccess(void) {
  bool (*real)(void) = (bool (*)(void))dlsym(RTLD_NEXT, "CGRequestScreenCaptureAccess");
  return real ? real() : true;
}
