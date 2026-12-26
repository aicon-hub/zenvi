// A probe that pulls in the C++ runtime and nothing else.
//
// Built instead of the llama.cpp shim when ZENVI_PROBE_CXX=1. It uses std::string
// so the app library depends on libc++_shared.so exactly as an engine build does,
// and it does no work of its own. If an APK with this in it dies at startup, the
// C++ runtime or the linker is the fault and llama.cpp is innocent. If it opens,
// the fault is inside llama.cpp or its initialisers.

#include <string>

extern "C" const char *zenvi_probe(void) {
    static std::string greeting = "zenvi probe";
    return greeting.c_str();
}
