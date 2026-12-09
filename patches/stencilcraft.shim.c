// Used by install.sh only (compiled to an object file and linked into StencilCraft).
//
// The file dialogs of the library rfd 0.18 (open and save with file type filters) use the macOS 11
// class UTType and the NSSavePanel method setAllowedContentTypes:. On macOS 10.15 neither exists:
// the program stops with "class UTType could not be found" as soon as a save dialog opens.
//
// This file adds both, but only if the system does not have them (so on macOS 11 and newer it does
// nothing and the real ones are used):
//  - a class UTType whose factory method typeWithFilenameExtension: simply returns the extension
//    text itself, and
//  - the method setAllowedContentTypes:, which hands that list of extensions to the older
//    setAllowedFileTypes: that Catalina has.
// It only uses the Objective-C runtime (no Apple framework), so it compiles as plain C.

#include <stddef.h>

#include <objc/message.h>
#include <objc/runtime.h>

static id craft_type_with_extension(id self, SEL cmd, id ext) {
  (void)self;
  (void)cmd;
  return ext;
}

static void craft_set_allowed_content_types(id self, SEL cmd, id types) {
  (void)cmd;
  ((void (*)(id, SEL, id))objc_msgSend)(self, sel_registerName("setAllowedFileTypes:"), types);
}

__attribute__((constructor)) static void craft_uttype_shim(void) {
  if (objc_getClass("UTType") == NULL) {
    Class base = objc_getClass("NSObject");
    Class cls = objc_allocateClassPair(base, "UTType", 0);
    if (cls != NULL) {
      class_addMethod(object_getClass((id)cls), sel_registerName("typeWithFilenameExtension:"),
                      (IMP)craft_type_with_extension, "@@:@");
      objc_registerClassPair(cls);
    }
  }
  Class panel = objc_getClass("NSSavePanel");
  if (panel != NULL) {
    SEL sel = sel_registerName("setAllowedContentTypes:");
    if (!class_respondsToSelector(panel, sel)) {
      class_addMethod(panel, sel, (IMP)craft_set_allowed_content_types, "v@:@");
    }
  }
}
