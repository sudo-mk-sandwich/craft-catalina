// Used by install.sh only (compiled to an object file and linked into AlbumCraft).
//
// AlbumCraft's audio library (cpal, through rodio) also knows the system-audio capture of macOS 14.2
// and newer. It calls two CoreAudio functions that macOS 10.15 does not have, and the linker stops
// with "Undefined symbols". AlbumCraft never uses that capture, so these two stand-ins are enough:
// they only answer "not supported" (the CoreAudio error 'unop', kAudioHardwareUnsupportedOperationError).
//
// Plain C without Apple headers, so the types are written out: an OSStatus is a 32-bit integer, an
// AudioObjectID is a 32-bit unsigned integer, the description is passed on as a pointer.

#include <stdint.h>

int32_t AudioHardwareCreateProcessTap(void *description, uint32_t *tap_id) {
  (void)description;
  if (tap_id != 0) *tap_id = 0;
  return 0x756E6F70;
}

int32_t AudioHardwareDestroyProcessTap(uint32_t tap_id) {
  (void)tap_id;
  return 0x756E6F70;
}
